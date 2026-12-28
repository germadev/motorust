# Roadmap

Where Motorust is going next, in order. Each step is worked on in a branch of its own and recorded in `RECORD/` as it goes; this file says what is planned and why, and is updated as steps are done or change.

## On the Mac: what still fails

Reported by the author on 2026-12-27, playing on macOS. To be worked on **with Claude Code's CLI on the M4 Pro**, where the game can be seen and the controller felt: none of it could be tried where the changes so far were written (Linux, no graphics card, no controller). Work on both repositories side by side, with `tools/with_engine.sh ../motorust-engine cargo run --release`, and write down in `RECORD/` what each try showed. In this order:

### 1. The DualSense's adaptive triggers

"They still do not work well; they used to work very well: see how they were before Puerto Neón was added."

What is wanted, as settled on 2026-10-12 (`RECORD/2026-10-12.dualsense-*`): both triggers alike, free for the first 35 % of their travel and then a gentle slope up to 0.16 at the end; no step, no vibration but in a crash; free in the air.

- **What is known.** From the engine's v0.0.25 (the last before Puerto Neón) to v0.0.34, `src/gamepads/apple.rs`, `src/gamepads.rs`, the effects themselves, and the versions of Bevy, gilrs and objc2 are the same. What did change with Puerto Neón (engine v0.0.26): A and X stopped being throttle and brake too, so the triggers are the only ones. Later came motocross and circuits with far more jumps, where `grounded` changes often, and the effect with it.
- **v0.0.35** sends an effect when it changes, as before, and again only to a trigger that had said it had it and no longer does. (Sent again to a trigger held down, an effect is felt as a step.)
- **First, find when it broke.** Same Mac, same controller, same macOS, on Bahía GP: the game at `43e62ee` (engine v0.0.25, the last before Puerto Neón), at `e579330` (Puerto Neón, engine v0.0.26), at v0.0.25 (engine v0.0.34), then this one. If the old one fails too, it is not the code: look at the controller's firmware, at macOS, at USB against Bluetooth, and at Steam or another program holding the controller. If the old one is good, the first of them that is not says where to look; `git bisect` the engine between its two tags.
- **Read the log:** "DualSense detectado con gatillos adaptativos", or "Without adaptive triggers: macOS calls it …"; and whether it says a trigger had lost its effect. Add for the test a line at each effect sent, with the mode the trigger says it is in a moment later: nobody has seen yet whether macOS says `SlopeFeedback` for a slope.
- **What to suspect,** likeliest first: the effect going off and on as `grounded` flickers over crests and bumps (hold it for some 0.15 s off the ground before freeing it); the crash rumble, which goes to the same controller through gilrs while GameController has it, and may wipe the triggers' effect (send it through GameController's haptics, or not at all on a DualSense); `ActiveController` going to the keyboard, which frees the triggers.
- **Done when** the author says they feel as they did, on a road circuit, on a motocross one and with two controllers.

- **Found on the M4 Pro (2026-12-27, macOS 27.3.1):** GameController takes the effects and does not deliver them; neither the game's effects nor its code were at fault. The engine now sends them in the controller's own reports (`src/gamepads/hid.rs`), and the controller confirms them. Left: how it feels, two DualSenses at once, and USB.

### 2. The shadows

"The shadows still give trouble." It has been reported as a flicker in several circuits, and as a strip of shade ahead of the bike on Space Station's Moon.

- **What was done, not seen on a Mac:** the maps keep their width as the view opens (`steady_shadows.rs`), medium and low reach further and fade in over half their reach (`shadow_fade.rs`, `detail.rs`), and the automatic level does not go up in the middle of a race. See the engine's `RECORD/2026-12-25.steady-shadows` and `2026-12-27.shadows-that-stay`.
- **First, see it:** ask the author for a circuit and a place (`MOTORUST_FROM` starts the lap at that metre), record the screen, and go through it frame by frame. Tell apart: edges that crawl; whole shadows that come and go; a front that goes along with the bike; specks on lit ground (acne).
- **Then change one thing at a time,** in that same place: Options > shadows at high instead of automatic (if it goes away, it is the changes of level: the log's "Shadows: …" lines say when); one player against two (split, they end at 90 m, in maps of 1024); the render scale fixed at 100 % with automatic performance off; antialiasing at FXAA, SMAA and MSAA; the shader's patch out (`ShadowFadePlugin`); `SteadyShadowsPlugin` out; and with Bevy's `ShadowFilteringMethod` at each of its values.
- **If it is only on Metal,** take a frame with Xcode's GPU capture and look at the cascades' maps in two frames that differ.
- **Not to do** again without having seen it: another change by reasoning alone.
- **Done when** a lap of Space Station, one of Ghost Island and one of Siete Colinas are recorded with no shadow that comes, goes or crawls, with one player and with two.

- **Found on the M4 Pro (2026-12-27):** the strip ahead of the bike on Space Station came from the second race on, and each time the race came back to the Earth or the Moon: Bevy left a sun's old shadow views alive when no camera saw it. Fixed in the engine (`src/world/lost_suns.rs`). Left: whether flicker is still seen on other circuits, and the uneven spacing of the frames in fullscreen (p95 of 16 ms at 120 fps; 8.7 ms in a window).

### 3. Two players: laps and tricks

"With two players the laps are not counted well, and the tricks' bonuses are not given well."

- **Found and fixed in v0.0.35:** the second player's half of the screen could show a rival's lap, place, times and tricks: any bike with no player was taken for player 2's (the engine's `RECORD/2026-12-27.second-player-not-a-rival`). Underneath, laps and boosts were counted right for each bike.
- **To be tried on the Mac:** a race of three laps on Bahía GP and one on Supercross with two players: each half's lap goes up as its own bike crosses the line, its tricks are told in its own half, and the boost is felt by who did them; an elimination too. If a count is still wrong, note circuit, lap and metre (Options shows the coordinates): then it is the counting itself (`Progress::pass`, `src/race/mod.rs`), its gates at a third and two thirds of the lap above all, which a fall that puts the bike back further on could jump.

### 4. And, once there

Not measured on a graphics card since they were changed, and asked about more than once: how smoothly Ghost Island (its woods), Juguetería, Bahía GP (its long new stretch) and Atlántida's whirlpool run. `make bench` goes round every circuit with each setting; `make bench.push` leaves the results in the branch.

## The difficulties: what is left (2026-12-29)

Hard is approved by riding it. `RECORD/2026-12-28.rivals-by-the-falls.WIP.md`, here and in the engine's repository.

- **Very hard:** a race of five laps in Bahía GP, to tighten it on road bikes: by the times ridden on hard it would still forgive about two falls, and it is to forgive none.
- **The circuits not fitted yet**, for want of a good lap to fit their `rivals` to: Valle MX, La Gran Muralla, Lomo del Dragón, Selva del Jaguar, Loop Island and Tokio de Noche. To be ridden on hard.
- **Rivals meeting each other:** in Juguetería where its split ends, and two changing sides in the air in Selva del Jaguar.
- **The frames drop to 60 a second** once the player crosses the line, from about 120: why is not known.

## 1. Measure first

The benchmark has not been run since 2026-10-16, before the relief of the textures, Fellowship Road, Base Lunar, Juguetería and the new web, and before the M4 mini's world was drawn at its panel's own pixels.

- `make bench` on the M4 mini, and on the M1 Pro, the M4 Pro and the BC-250, at the commit that adds the scenarios below (then `make bench.push`).
- **The ground in the shadows:** `1p` against `1p-no-ground-shadows`, and `2p` against `2p-no-ground-shadows`. The difference is the most cutting the ground into pieces could save in the shadow maps (step 2).
- **The edges:** `1p-msaa-2x` and `1p-smaa` against `1p` (MSAA 4×) and `1p-fxaa`: what each costs, and whether the game should start with another one (it starts with FXAA).
- **Costa Bits**, the first track drawn as voxels: its ground is a mesh of blocks (1 m by the road, up to 8 m far off) beside the smooth ground, and its trees and palms are cards. Measured against a smooth track of its size, to see what the blocks cost in triangles, in the shadow cascades and on the web.
- **Juguetería**, the first track indoors: its ceiling's lamps glow but cast no shadow, and the room, the furniture, the toy tracks and the toys are batched into a few meshes. Measured as it is, and again once Meshy's toys fill it (see [Alongside](#alongside-jugueterías-toys)).
- The render world's CPU time apart from the simulation's, with Tracy (`--features bevy/trace_tracy`), where a machine is not bound by its GPU (the M4 Pro).

### The M4 mini at 40 fps (2026-11-19)

Reported on the M4 mini at v0.0.23 (engine v0.0.26): 40 fps with the CPU at 60 %. The questions it raised, and what was found, are in `RECORD/2026-11-19.m4-mini-performance-questions.WIP.md`. In short:

- **Which 60 %:** in Activity Monitor (100 % a core) it says GPU-bound, as the mini always was; in the game's log or benchmark (a share of all ten cores) it would be a CPU regression, about six cores busy against 9 % on 2026-10-16, to look for in what came since (the hover bikes, the neon grid, Puerto Neón).
- **First,** `motorust --bench` on the mini (from a folder of its own: `mkdir -p ~/motorust-bench && cd ~/motorust-bench && caffeinate -dis motorust --bench`), compared with 2026-10-16's.
- **If CPU-bound:** Tracy, and the system fixed in the engine.
- **If GPU-bound, cheapest first:** the ground's anisotropic filter at 4× instead of 16×; levels of detail for the Meshy props (Costa Bits, Puerto Neón), the structures and the rivals' bikes, with the trees' simplifier (`motorust-engine/src/world/lod.rs`); the render scale below 100 % with contrast-adaptive sharpening on Macs; the ground in pieces (step 2); Bevy's TAA towards a temporal upscale; MetalFX beside wgpu last (its spatial scaler is an option, off at first, and what the performance forced scales up with: 0.73 ms on the M4 Pro, sharper than what there is; to be measured on the M4 mini, that is bound by its pixels).
- **Costa Bits first** (the drop shows most there): its voxel ground is one mesh of unshared quads over the whole circuit, millions of triangles by a rough estimate, casting shadows, drawn in the main pass and every cascade. Count it, then: indexed quads, merged tops (greedy meshing), the ground in pieces (step 2), the far blocks out of the shadows; and the tree cards turned in the shader rather than on the CPU every frame. See the record's section 2.
- **Triangles and draw calls a frame** in the performance log, so a run says at once whether geometry is the cause.
- **Not to do:** Apex Neural Rendering (Windows and Linux only, a DLL put into finished D3D12 or Vulkan games, no source nor licence; frame generation would not make the game answer faster); another engine or language (no gain while the frame is bound by its pixels; reconsidered only if the time is shown to be inside Bevy, with a one-circuit prototype first).
- **Measured on 2026-11-23:** not CPU-bound (no regression; the 60 % was Activity Monitor's); the 40 fps were Costa Bits', its voxel ground drawn whole into every shadow cascade. That ground cut into squares of 128 m, its quads indexed and its tops merged, in engine v0.0.27: Costa Bits from 45.5 to 157 fps with one player, 23 to 83 with two at full detail. The smooth ground in squares too (step 2, for the ground), in engine v0.0.28: +24–45 % with one player on Mina Dorada, Ghost Island, Base Lunar, Fellowship Road and Puerto Neón.
- **What wgpu does not use on Apple Silicon** (not reachable from the game): tile memory for the MSAA and depth targets (why MSAA 4× costs so much there: FXAA or SMAA instead), MetalFX, native multi-draw indirect (more CPU an object on a Mac).

What the measurements said so far, machine by machine, is in `RECORD/2026-10-16.performance-plan-and-measuring-guide.completed.md`: the Macs are bound by the pixels they draw (the render scale and the antialiasing count most, the shadows less), and the simulation takes under a millisecond a frame since the nearest road is found through a grid.

## 2. The ground in pieces (if step 1 says it is worth it)

Each mesh of the ground (one for each kind of ground, or field of flowers) covers the whole circuit, so neither the cameras' culling nor the shadow cascades' leave any of it out: all of it is drawn in the main pass and in each cascade (four at high shadows), and again for each view with two players. Cut into squares of about 100–200 m, each sharing its kind's material, the cascades would draw only the squares they reach. The editor (section 3, step 5) needs it too: a change rebuilds only the squares near it.

Judged of little worth for now: compressed textures (KTX2: the textures that fill the screen are painted at startup; the bikes' would save about 300 MB of memory, not frames), GPU occlusion culling (Apple's GPUs already drop hidden opaque fragments; it needs a depth prepass, which costs pixels), and another engine or language (the simulation is cheap; the limit is the pixels, not Bevy; weighed again on 2026-11-19, see step 1).

## 3. The engine apart from the game

Two aims:

- **A map editor**, to lay out and dress circuits without writing code or compiling.
- **An open-source engine**, with the game's characters, models, music and circuits kept private.

Both ask for the same thing: an engine that knows nothing of the content it runs. Circuits written in RON are the first step, not the whole of it.

The whole plan, in full and kept up to date: `RECORD/2026-10-31.engine-split-plan.WIP.md`.

### What stands in the way today

- **The engine knew each circuit and each bike.** `CIRCUITS` and `ROSTER` were `const` arrays, used in 37 files and in 6: they are files now, read into the `Circuits` and `Roster` resources (step 1).
- **Themed code inside the engine.** `Scenery` has fields for each theme (`japan`, `middle_earth`, `space`, `desert`, `mine`, `pit`, `loops`, `rings`, `totems`, `toys`, …), served by about 13,100 lines of world code made for one circuit or another (`world/japan.rs`, `middle_earth.rs`, `space.rs`, `desert.rs`, `mine.rs`, `cavern.rs`, `landmarks.rs`, `toys.rs`).
- **Functions, not data.** Only the gullies of Ghost Island's volcano are left, a function the circuit's file names, the way out for what the game adds of its own. (The mountains, the coasts, the lakes and the rivers were functions too: they are shapes now, step 2.)
- **Values worked out from others.** `span(TUNNEL.from + 60.0, …)`, `const fn` helpers (`knoll`, `fence`, `curve_sign`); and the circuits' many comments. A file the editor writes keeps neither.
- **Every asset built into the engine's own code** with `include_bytes!`: the bikes, the scenery's model packs, the textures, the circuits, the music. Now none: they are the content pack, read by their paths in `assets/` (step 3); but the code still names them (the bikes' folders, the model packs' and textures' files).

### What is open and what is private

- **Open (the engine's own demo content, so it runs on its own):** the four bikes built in code with their painted liveries (`Design::Afilada`, `Escudo`, `Alerones`, `Rombo`; `bike/model/livery.rs`), the Poly Haven textures (CC0) and the NASA maps (public domain), and a plain circuit (Bahía GP).
- **Private (the game):** the Meshy bikes and riders, the music, the modelled trees, props and toys (feudal Japan, Middle-earth, the toy store), and the circuits after other works (Fellowship Road, Ghost Island).

### Steps

1. **Circuits as data.** The layout and scenery types made serialisable and owned (`Vec`s rather than `&'static` slices, or parsed once and leaked to `&'static` so the code using them stays as it is); a `Circuits` resource filled at startup instead of `CIRCUITS`; Bahía GP first in RON, then the rest one by one, the Rust ones working meanwhile; a test that loads every circuit, so a mistake fails `cargo test` and not the game. The bikes' roster the same way. RON rather than JSON: it is Rust's own (the settings are in it already) and keeps comments in what is written by hand.
   - **Circuits as data, done** (`RECORD/2026-10-30.circuits-in-ron.completed.md`): all eight are files in `assets/circuits/` (`bahia.ron`, `turbo_bay.ron`, `loop_island.ron`, `moon_base.ron`, `gold_mine.ron`, `ghost_island.ron`, `fellowship_road.ron`, `toy_store.ron`), read by `motorust-engine/src/circuits/data.rs` (lists and texts leaked to `&'static`; the terrain's functions and the songs named and kept in Rust), from the disk in a desktop development build; `every_circuit_file_reads` in `cargo test`; `tools/circuit_layout.py` reads them, `tools/toy_store_layout.py` writes Juguetería's.
   - **The `Circuits` resource, done** (`RECORD/2026-10-31.circuits-resource.WIP.md`): the files read as the game starts into a resource the systems take (`Res<Circuits>`), instead of a global; only the tests keep one (`CIRCUITS`). 
   - **The bikes' roster, done** (`RECORD/2026-10-31.circuits-resource.WIP.md`): `assets/bikes/roster.ron`, read as the game starts into the `Roster` resource (one bike for each place on the grid, `RIDERS`, checked), its liveries named and kept in Rust. Step 1 is done; next, step 2.
2. **The terrain's functions as shapes with parameters**, circuit by circuit: ranges of `fbm` hills (a middle, an inner and an outer radius, a height, a scale), a cone with its crater and gullies, a coast as an outline with a ragged edge. Half of it is there already (`massif`, `climbed_massif`, the outlines as polygons). Named Rust functions only as a way out for what the game adds of its own, not edited. Notes as fields where a comment matters; values written out, or as anchors (a stretch from another's end), where they now come from sums.
   - **The mountains, done** (`RECORD/2026-10-31.terrain-shapes.WIP.md`): `Scenery::mountains` is a list of shapes in each circuit's file (`motorust-engine/src/world/mountains.rs`): `Range` (rolling peaks rising round a centre or past a line, ragged, facing one way, clear of a point, or cut into mesas) and `Cone` (a lone peak with its crater, its flanks' relief a function by name if any: Ghost Island's gullies).
   - **The water, done** (`RECORD/2026-10-31.terrain-shapes.WIP.md`): `Coast`'s functions are shapes in the files (`motorust-engine/src/world/waters.rs`): shores bent by waves (Bahía's coast), lakes and rivers whose shores wander (Gold Mine's, Ghost Island's, Fellowship Road's), islets. Step 2 is done; next, step 3.
3. **A content pack**: circuits, models, music and textures through a Bevy asset source; built into the release of the private game, so it stays a single executable (the web too); read from disk, and reloaded when it changes, in development and by the editor.
   - **The music, done** (`RECORD/2026-10-31.content-pack.completed.md`): `motorust-engine/src/content.rs` registers the asset source `content://`, read from `assets/` on the disk in a desktop development build and, in a release build and on the web, from the files `assets/pack.txt` lists, built in by `build.rs`; a song is named by its file and loaded through the asset server as it plays (`SongLoader`).
   - **Every file, done** (`RECORD/2026-10-31.content-pack.completed.md`): the circuits (their order in `assets/circuits/circuits.ron`), the roster, the bikes' and the scenery's models, the textures, the font, the art and the icon are read from the pack by their paths (`content::file`, `content::text`), at once as the game starts; no `include_bytes!` is left in `src/`.
   - **The circuits reloaded, done** (`RECORD/2026-10-31.content-pack.completed.md`): in a desktop development build a circuit's file saved on the disk is read again and the circuit built again a moment later, with no restart (`motorust-engine/src/circuits/reload.rs`); a mistake is told in the log and the game goes on. Left for step 3: the circuits as assets of their own, loaded in the background, which asks for a loading screen before the world is built; it can wait for the editor.
4. **A workspace** in this repository (how it is cut: `RECORD/2026-10-31.engine-split-plan.WIP.md`, section 10): the engine in its own folder, `motorust-engine/` (a crate of its own, with the open content), and the game here, depending on it. The themed code goes to `game`, as generic features where it can (a corridor of torii is a corridor of gates with a model) and otherwise through points the engine offers to hook into (as plugins adding their own scenery). A CI job runs the engine with the open content alone.
   - **4a, what the code named as data, done** (`RECORD/2026-11-01.engine-split-step-4.completed.md`): the Meshy bikes' measures in each folder's `model.ron`, the roster naming a model by its folder (`Model("shogun")`); the menus' and chill songs in `assets/music/music.ron`, a circuit's song optional and nothing played where there is none; the game's title, folder, logo and icon in `assets/game.ron`. Next, 4b: the themes as plugins, the desert first.
   - **4b, the themes as plugins, done** (`RECORD/2026-11-01.engine-split-step-4.completed.md`): the engine's `Theme` trait and registry (`motorust-engine/src/world/themes.rs`), a circuit's `themes: { "name": (...) }`; the six themed sceneries in `src/game/` (desert, mine, lunar base, feudal Japan, Middle-earth, toy store), registered by the game; what they shared made the engine's own (the excavations' halls, the portals between realms, prop packs, flowers, petals, turf, tinted rock).
   - **4c, the engine's tests on its own content, done** (`RECORD/2026-11-01.engine-split-step-4.completed.md`): the engine's demo content in `motorust-engine/assets/` (Bahía GP with no song, a roster of the bikes built in code), read by `motorust-engine/src/testing.rs`; the game's `CIRCUITS` and `ROSTER` in `src/game/`; each engine test that read them a check taking the circuits or bikes it checks, run by the engine on its demo and by the game on its own (`src/game/checks.rs`); the circuits' own tests in `src/game/circuits/`. Nothing outside `src/game/` names the game but `main`.
   - **4d, two packs, done** (`RECORD/2026-11-01.engine-split-step-4.completed.md`): the engine's content pack, `motorust-engine/assets/` (its identity, demo circuit and roster, the textures, the font, the gamepads' art, their credits), and the game's, `assets/`, laid over it (`content::register_pack`; a file read from the first pack that lists it), each built in by `build.rs` in a release; the modelled trees and the menu's helmet the game's, the engine going on without them. CI runs the engine's tests on its pack alone (`MOTORUST_ENGINE_ONLY=1 cargo test -- --skip game::`).
   - **4e, the move, done** (`RECORD/2026-11-01.engine-split-step-4.completed.md`): a Cargo workspace, the engine the `motorust_engine` library in `motorust-engine/` (its sources, its pack, its `build.rs`, its README), the game the root package (`src/main.rs`, `src/game/`, `assets/`) depending on it; `motorust_engine::app` builds the app, the game registers its pack and themes and adds its plugin; the engine's checks visible to the game's tests through its `testing` feature. Step 4 is done; next, step 6 (the engine published): the repository is there, `jgermade/motorust-engine`.
5. **The editor**, in the engine, inside the game's own world, so that what is edited is seen as it will be raced: the plan and the height profile; control points, heights, banking and stretches; what stands along the road. The limits `motorust-engine/tools/circuit_layout.py` and the tests check (`curves_are_drivable`, `slopes_and_banking_stay_rideable`, the crests the bike takes off over) shown as it edits, ported to Rust and shared with the tests. Only the road and the ground near a change rebuilt (step 2's pieces).
   - **The lap's control points, begun** (the engine's `RECORD/2026-11-02.map-editor.WIP.md`, from its branch `ccr-703edef7-3dm1sq`, merged as its PR #1 and released in v0.0.19): `--edit [circuit]` in a desktop development build opens the circuit from above in its own world, its control points and the lap through them, red where a bend is too tight or a grade too steep (`motorust_engine::editor::limits`, shared with the tests); points dragged, added and taken out, undone and done again, and saved into the circuit's file in place of its own, its comments kept; the circuit read again and built anew. Next: the height profile, banking and stretches, what stands along the road, the crests, entering it from the menus, and only what changed rebuilt.
   - **The height profile and the banking, and the tracks menu, begun** (same record, section 2): a panel along the bottom with the lap's height and its marks, and under it the stretches of banking and the bank, edited with the mouse and keys and saved with the rest; the bank and the bumps off the middle of the road shown as the tests check them; E in the tracks menu opens it in a development build (`make up`), Esc goes back. Next: what stands along the road and the scenery's stretches, the branches, the crests, and only what changed rebuilt.
   - **A terrain mode, begun** (same record, section 3): M in the editor, brushes as a theme park game's terrain editor (raise, lower, smooth, flatten, restore; size and strength), the ground's meshes shaped in place as it goes, the roads keeping the ground beside them; saved into the circuit's companion (`circuits/NAME.terrain`, a grid of heights over the land the scenery makes), the circuit built anew with it. Next: painting the ground's kinds, what stands along the road.
   - **Painting, the live rebuild and the roadside mode** (same record, section 4): the ground painted grass, sand or rock; a moment after each change the circuit built anew with it, not saved, the world before it kept in sight till the new one is whole (its trees and grass where the ground now is); arches, billboards, chevrons, brake markers and grandstands placed, dragged along the road, turned and taken out, and written into the circuit's file as they were but for where they stand. Next: the scenery's stretches (walls, tunnels, bridges, rows), the branches, the crests, and only what changed rebuilt.
6. **The engine published**: `motorust-engine/` becomes a public repository of its own, starting a new history, with its licence (MIT or Apache-2.0, as Bevy) and its credits; and this project moves to a private repository, with `motorust-engine` as a dependency. Never by making this repository public: its history holds every model, song and circuit (a 99 MiB pack).
   - **The engine's repository, done** (`RECORD/2026-11-01.engine-published.completed.md`): [jgermade/motorust-engine](https://github.com/jgermade/motorust-engine), its first commit the files of `motorust-engine/` (a new history), with nothing of the game's in its code, comments or tests (the checks a game runs on its own content take the circuits' names; a renamed circuit keeps its records through its file's `formerly`), dual-licensed MIT or Apache-2.0, its own `AGENTS.md`, `RECORD/`, CI and the tool drawing a circuit's layout (`tools/circuit_layout.py`, moved there). It builds and passes its tests on its own.
   - **Its builds and releases, done** (the engine's `RECORD/2026-11-02.build-and-release.completed.md`): its demo executable built for Linux, Windows, macOS and the web (`build.yml`), and `release.yml` (major, minor or patch) tagging it and attaching the builds; the first, [v0.0.18](https://github.com/jgermade/motorust-engine/releases/tag/v0.0.18).
   - **The game over it, done** (`RECORD/2026-11-01.engine-published.completed.md`, section 4): `motorust-engine = { git = "https://github.com/jgermade/motorust-engine", tag = "v0.0.18" }`, the folder gone from this repository, a local `[patch]` to the engine's clone for working on both (`docs/building.md`, "The engine").
   - **Left to the user**: this repository's visibility (private, as planned).

Steps 1 and 2 are worth it before anything is split: circuits tuned without compiling.

## Alongside: Costa Bits and the voxel look

Content and engine together, in the branches `ccr-5ceb056d-y3evh6` of both repositories (the engine's PR #2, the game's PR #35).

Done (`RECORD/2026-11-03.costa-del-sol-track.completed.md`, and the engine's `RECORD/2026-11-03.voxel-ground.completed.md`):

- **The track:** Costa Bits, the ninth, a homage to the 8- and 16-bit arcade racers with no trademarked element. It is a 4.39 km lap round a bay: a coast road, a mountain road, a coast highway with crests, a fork and a long bridge. Its song is the user's "Victory in the Rearview" (the first one, "Sunset Victory Lap", is kept, loose).
- **The look, in the engine, for any circuit:** `look: Voxel(size, shades)`. It brings:
  - the ground in blocks;
  - the trees and palms as flat pixel art;
  - an arcade road with bands, striped curbs, banded walls and flat verges in bands of green;
  - `sky: Synthwave`, the retro sunset.
- **A music player** in Options > Sound (the engine's `RECORD/2026-11-04.music-player.WIP.md`): every song, with the track it is played for, or the menus, chill, or "Loose" for the four that no track uses (`music.ron`'s `loose`), kept rather than removed.
- **A pixel filter**, tried first, was dropped (the engine's `RECORD/2026-11-03.pixel-art-look.completed.md`). Its pixels stood still on the screen, where they should move with the ground.

Next:

1. **The release:** the engine's PR #2 (the voxel look, the sky, the updater) and #3 (the music player) are merged and released in v0.0.20. This repository's `Cargo.toml` names v0.0.20 in both `motorust-engine` lines. Left: merge PR #35 and release the game.
2. **Meshy's props** (`docs/costa-bits-props.md`): the first are in (`RECORD/2026-11-10.costa-bits-meshy-props.WIP.md`): the town's houses, the beach bar, the fishing boat, the lifeguard's tower, the sports car, the marshal, the watchtowers, the boulders, the viewpoint, the bend signs, and the old bridge over a new gorge on the mountain road, the road under its arch; packed by `tools/import_costa.py` and placed by the theme `costa` (`src/game/costa.rs`). Next: the rest as the author makes them, and those marked as cards drawn as flat sprites.
3. **The stairs left in the blocks:** past the verges (13 m from the road's middle), where there is no wall, the blocks still rise or fall in steps as the road climbs, further off.

## Alongside: the website and updating from the game

Done (`RECORD/2026-11-04.new-website-and-updates.completed.md`, and the engine's `RECORD/2026-11-04.game-updater.completed.md`):

- **A new landing page** (`web/index.html`) with the game's screenshots, one per track.
- **The game updating itself:** U on the start screen, in a desktop release. It updates from the game's site:
  - its `version.txt`;
  - the archives in `downloads/`;
  - their sums, `motorust-<version>-SHA256SUMS.txt`, uploaded beside them by `release.yml` before the site is deployed.

  The engine has the mechanism; the game says where in `assets/game.ron`.

Next:

- **The first update taken end to end.** The release that brings this is the first with `version.txt` and the sums on the site, so the check is made from it to the release after it, on Linux, Windows and macOS (the `.app`). Until then, the updater has been tried only by its tests.

## Alongside: the motocross circuits

Content over what the engine has for them (`RECORD/2026-12-10.motocross-circuits.WIP.md`): roads of beaten earth, jumps, tape, and motocross bikes.

- **Valle MX**, the first: made, to be ridden and corrected by what the ride logs and their marks say (see [docs/gameplay.md](docs/gameplay.md#options), "Performance log").
- **La Gran Muralla**, the second: made, along the top of an ancient wall over steep ridges, to be ridden and corrected as Valle MX. Not made: the second list of its props (lanterns, cannons, a pagoda, a temple; see [docs/motocross-props.md](docs/motocross-props.md)).
- **Arenas de Giza**, the third: made, over the dunes by the pyramids, to be ridden and corrected as Valle MX. The great sphinx, the temple's gate, the colonnades, the small sphinxes, the colossi, the obelisks, the blocks of stone, the feluccas, the Bedouin's tents, the two small pyramids, the village's houses, stalls, well and jars, the camels, the fallen columns, the statue's head, the shadufs, the trucks, the palms and the acacias are Meshy's; the great pyramids and the tombs are built in code. Of the models listed in [docs/egypt-props.md](docs/egypt-props.md) twenty-two are made and in place; only the ruined wall is still to make. Its track was narrowed from 15 m to 12, and six of its jumps land in bends.

Arenas de Giza and Valle MX have people of their own, built in code (`src/game/people.rs`): the pixel art ones are Costa Bits' alone. The other circuits could have them too, by their stands: the grandstands' are still a picture.

## Alongside: the frozen canyon

The second circuit for the hover bikes, Cañón Helado ([docs/tracks.md](docs/tracks.md#cañón-helado)), is made, all twenty-six of its Meshy models in it. Left: to ride it and tune it (its bends on the lake, its jumps, how the leap lands), and how it runs on a Mac, which nobody has measured.

## Alongside: the stadium supercross

The fourth circuit for the motocross bikes, Supercross ([docs/tracks.md](docs/tracks.md#supercross)), is made, its stadium built in code and all nineteen of its Meshy models in it. Left: to ride it and tune it, its rhythm sections and its bends above all; to listen to its crowd, now heard from all round the bowl; and how it runs on a Mac, with some forty thousand people in the stands.

## Alongside: the Caldera

The third circuit for the hover bikes, La Caldera ([docs/tracks.md](docs/tracks.md#la-caldera)), is made, all twenty-eight of its Meshy models in it. Left: to ride it and tune it, as Cañón Helado; a song of its own (it has one that no other track used); and how it runs on a Mac.

## Alongside: the city in the clouds

The fourth circuit for the hover bikes, Ciudad de las Nubes ([docs/tracks.md](docs/tracks.md#ciudad-de-las-nubes)), is made, all twenty-eight of its Meshy models in it. Left: to ride it and tune it, as Cañón Helado; a song of its own (it has La Caldera's); and how it runs on a Mac, its sea of clouds and its storm above all.

## Alongside: Siete Colinas, a hilly city by a bay

A road circuit asked for by its author, in the spirit of the arcade taxi games of the nineties: a ring through a sunny city whose stepped streets throw the bikes into the air ([docs/tracks.md](docs/tracks.md#siete-colinas)). It is made and can be ridden, its song "Orange Asphalt", twenty-seven of its twenty-nine models in. Left: to ride it and tune it, and the other two ([docs/seven-hills-props.md](docs/seven-hills-props.md)).

## Alongside: Lomo del Dragón, drawn as a cartoon

A motocross circuit asked for by its author, in the spirit of Dragon Ball with nothing copied from it ([docs/tracks.md](docs/tracks.md#lomo-del-dragón)). It is made and can be ridden, drawn in ink as a cartoon, twenty-three of its twenty-eight models in. Left: to ride it and tune it; the city of domes across the water, its five models still to come ([docs/dragons-back-props.md](docs/dragons-back-props.md)); a name that stays; and how much the ink costs on a Mac.

## Alongside: Atlántida, a city under the sea

The fifth circuit for the hover bikes ([docs/tracks.md](docs/tracks.md#atlántida)), its author's idea: down a whirlpool to Atlantis and back out of the sea. It is made and can be ridden, what stands round it built in code. Left: its twenty-eight models ([docs/atlantis-props.md](docs/atlantis-props.md)); to ride it and tune it; its own song; and how much the water costs on a Mac.

## Alongside: circuits to come

Nine ideas, three for each kind of bike, and two of the author's. The Caldera, the stadium supercross, the city in the clouds, Lomo del Dragón, Atlantis, the Alpine pass, Tokyo at night and the Maya jungle are made.

**Motocross**

- **Maya jungle:** made and can be ridden, as Selva del Jaguar ([docs/tracks.md](docs/tracks.md#selva-del-jaguar)): a ball court, a causeway, roots over the track, a great pyramid ridden through and leapt off over a sacred well, a river, a market and a swamp. Left: to ride it and tune it; its own song; and how much its forest costs on a Mac.
- **Quarry:** terraces of rock, giant trucks, and conveyor belts for ramps.

**Road bikes**

- **Alpine pass:** made and can be ridden, as Puerto Alpino ([docs/tracks.md](docs/tracks.md#puerto-alpino)): a village with its church and its red trains, a staircase of six hairpins up a steep mountain's face, a tunnel through its top, a lake and snow, and a very fast way down its other side, by a gallery and a viaduct. Left: its own song.
- **Mediterranean city:** an invented one, of narrow streets, a tunnel, a harbour with yachts, and stairs.
- **Tokyo at night** (the author's idea): made and can be ridden, as Tokio de Noche ([docs/tracks.md](docs/tracks.md#tokio-de-noche)): an avenue and its great crossing, the elevated motorway between the towers, a loop over itself, a bridge over the bay, a tunnel of lights and the narrow streets of the old quarter. Left: to ride it and tune it, and its own song.
- **American desert road:** huge straights, red mesas, a neon filling station and a freight train running alongside.

## Alongside: Juguetería's toys

Content, not engine: it runs beside the steps above, in a branch of its own.

Juguetería, the toy store (`RECORD/2026-10-28.toy-store-track.completed.md`), came in [germadev/motorust#28](https://github.com/germadev/motorust/pull/28): a compact lap of 2.92 km on a narrow road (`Layout::wall`, 7.5 m), a way through a castle and a way round a loop, its checkpoints at three quarters of the usual pace (`Circuit::pace`). Meshy's models are to replace the toys built in code and fill the floor, as the author makes them; the list (36 pieces, with their sizes, where each stands, how close it comes to the road and its triangle budget) was given to the author. Thirty-three are in (`RECORD/2026-10-28.toy-store-meshy-toys-and-banking.completed.md`), standing by the road: in the first pack both castles, the pirate ship, the trains' locomotive, coach and freight wagon, the teddy bear, the tin robot, the rubber duck, the spinning top, the biplane, the helicopter, the plush giraffe, the doll's house, the fire engine, a mechanical pegasus, a crocodile monster truck, the garage playset, the railway station, the tunnel mountain the floor train runs through, the rocking horse and the nutcracker; in the second the dump truck, the teepee, the T-rex whose head reaches over the home straight, the rocket, the toy chest, the jack-in-the-box, the xylophone, the giant robot at the shop's doors, and by them the checkout counter, shopping trolleys and potted plants. The shelves round the walls are in bays of departments, and the south wall has the shop's front of glass, a car park outside it in the daylight (`src/game/shopfront.rs`). The way round the loop goes straight on into it while the lap swings away, a Hot Wheels booster on each (`motorust-engine/src/world/boosters.rs`), as quick either way. Still to come from Meshy, if wanted: a stack of baskets and a ball pit (in `SIZES` already), in a third atlas row. Built in code there are still the beach balls, the lettered blocks and the tyres, and the plastic building bricks (`src/game/bricks.rs`).

- **One at a time**, with `tools/import_toys.py --keep`: each into the pack at its size (`SIZES`), placed by `spawn_models` (the castles no road runs through, and the toys whose kind has a model, `model_of`), the code-built toy it replaces dropped. The test of the pack checks every piece in it: on the ground, centred, under 8,000 triangles; and that every toy the store places is in it.
- **The atlases:** the first pack's (`assets/models/toys/`) is 4096 pixels square and full; the second's (`toys2/`) is 4096 × 2048 and full (seven big cells and four small): the next toy grows it to 4096 × 3072 (and to sixteen at 4096 square). A full one takes about 85 MB of the graphics card's memory with its mipmaps, loaded at startup for every circuit: if that tells on the web or on small cards, load the toys' packs only for the toy store, or compress their textures for the card (KTX2, BC7 or ASTC).
- **`CELLS`** (the 1024-pixel cells) follow the pieces the riders pass closest: the castles, the ship, the giraffe, the doll's house, the bear, the robot, the fire engine, the pegasus, the garage, the station, the nutcracker, the planes, and to come the checkout counter; the small ones (the duck, the top, the trains, the croc car, the tunnel mountain, the rocking horse) do with 512.
- **Measured** (step 1) once most of them are in: about 200,000 triangles more in all, drawn whole (no levels of detail), one material.
