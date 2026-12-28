//! The scenery of Middle-earth ([`MiddleEarth`]), as at Fellowship Road:
//! props made with Meshy standing about (prepared by
//! `tools/import_fellowship.py`): hobbit holes set into grassy banks with
//! their chimneys rising out of them, Bag End under its oak, the Green
//! Dragon and the mill of Bywater, its wheel turning, Bree's gate over the
//! road and its inn, the ruins on Weathertop, the stone trolls, the halls of
//! Rivendell, the Doors of Durin open over the road into Moria, the drawing
//! of ithildin glowing on them, outside and on their leaves within, a
//! mallorn, boats on the river and the kings of the Argonath standing in
//! it; the hamlets the hobbit holes make, their turf, gardens, lanes and
//! what stands about them (`hobbiton.rs`), and the courts, steps and falls of
//! Rivendell (`rivendell.rs`), both mirrored in the water before them
//! (`reflection.rs`);
//! and, as in feudal Japan (see [`super::japan`], whose props are placed
//! alike), fields of flowers and leaves drifting down.
//!
//! Every prop's colours are in one texture, so they all share one material,
//! and every kind of prop is one mesh (but the ithildin on the Doors of
//! Durin and its glow, each in a material of its own).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a circuit's file
//! writes it in its `themes` as `"middle_earth": (...)`. Its props are a
//! pack of the engine's (`models/fellowship/`); its flowers, petals, turf,
//! tinted rock and Moria's halls are the scenery's (the engine's).

mod bree;
mod hobbiton;
mod reflection;
mod rivendell;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
    render::render_resource::PrimitiveTopology,
};

use crate::game::alpine;
use hobbiton::{Bank, Hamlets, Village, path_footprints, path_mesh};
use motorust_engine::geometry::{fbm, smoothstep};
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::detail::fading_out;
use motorust_engine::world::flowers::spawn_flowers;
use motorust_engine::world::mirror::MirrorPoint;
use motorust_engine::world::prop_pack::{PropPack, Turning, in_view, spot};
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Prop, Scenery, Spot};
use motorust_engine::world::sky::Palette;
use motorust_engine::world::terrain::{Ground, SEA_LEVEL, Terrain, ground_look, shaded};
use motorust_engine::world::themes::Theme;
use reflection::Mirrored;

/// The pack of its props, in `assets/models/`.
const PACK: &str = "fellowship";

/// The scenery of Middle-earth, as at Fellowship Road (see
/// [`crate::game::middle_earth`]): props made with Meshy standing about,
/// hobbit holes in their grassy banks, fields of flowers and leaves
/// drifting down.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MiddleEarth {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<MiddleEarthModel>],
    /// Rows of timbered houses along the road, as Bree's (see [`bree`]).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub houses: &'static [bree::Row],
    /// Footpaths of bare earth, as between the hobbit holes: each a line of
    /// points (x, z) over the ground.
    #[serde(deserialize_with = "motorust_engine::circuits::data::paths", default)]
    pub paths: &'static [&'static [Vec2]],
    /// What stands about the hamlets: wells, haystacks, lamps, fields.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub things: &'static [hobbiton::Thing],
    /// The courts, steps and falls about Rivendell's halls.
    #[serde(default)]
    pub rivendell: Option<rivendell::Rivendell>,
    /// Lights that fill a stretch of land the low sun lights only from
    /// behind, as Rivendell's halls are, seen by the riders coming at them.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub glows: &'static [Glow],
    /// Arches of layered rock over the road, out of the rock beside it, as
    /// the sea's arches on a beach of cliffs.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub arches: &'static [RockArch],
}

/// An arch of rock over the road (see [`MiddleEarth::arches`]): its middle
/// `along` the lap, turned `turn` radians from square across it, its
/// opening `width` wide across the road at its foot and `height` high over
/// its middle, and `depth` thick along the road.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RockArch {
    pub along: f32,
    pub turn: f32,
    pub width: f32,
    pub height: f32,
    pub depth: f32,
}

/// A light that fills what the low sun lights only from behind (see
/// [`MiddleEarth::glows`]): shining from `from` at `to`, `illuminance` lux
/// there, in `color`, in a cone `angle` radians round its axis, casting no
/// shadow, as the evening sky's light does. With a `shaft`, it comes down
/// from the sky onto one building, a sunbeam through the clouds, and its
/// shaft shows in the air.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glow {
    pub from: Vec3,
    pub to: Vec3,
    pub illuminance: f32,
    #[serde(deserialize_with = "motorust_engine::circuits::data::color")]
    pub color: Color,
    pub angle: f32,
    #[serde(default)]
    pub shaft: Option<Shaft>,
}

/// How a sunbeam's shaft shows in the air (see [`Glow::shaft`]): how many
/// times wider than at its foot it spreads at its top, and how bright it is
/// down its middle at its foot (linear, added over what is behind it, as
/// light is); the more it spreads and the fainter, the more diffused.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shaft {
    pub spread: f32,
    pub light: f32,
}

/// One of the props of Middle-earth, made with Meshy (see
/// [`crate::game::middle_earth`]), in the order of the film.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum MiddleEarthModel {
    /// The front of a hobbit hole, with its round door (green, yellow, red
    /// or blue), set into a grassy bank, a chimney rising out of it.
    HobbitDoorGreen,
    HobbitDoorYellow,
    HobbitDoorRed,
    HobbitDoorBlue,
    /// Bag End: the grandest hobbit hole, its picket fence before its
    /// garden, set into its hill.
    BagEnd,
    /// The great pine of the party field.
    PartyTree,
    /// The gnarled oak on the hill over Bag End.
    BagEndOak,
    /// The mill of Bywater, its wheel turning.
    Mill,
    /// The Green Dragon of Bywater: a long, low inn under rounded thatch.
    GreenDragon,
    /// Its sign on its post.
    GreenDragonSign,
    /// Gandalf's cart, loaded with fireworks.
    GandalfCart,
    LogPile,
    Scarecrow,
    /// The old tree the hobbits hid under, its roots arched over a hollow.
    RootTree,
    /// The ferry raft over the Brandywine.
    Ferry,
    /// Bree's gate, over the road.
    BreeGate,
    /// The Prancing Pony: three storeys over an archway into its yard.
    PrancingPony,
    /// Houses of Bree: a wide one under thatch, a tall, narrow one.
    BreeHouseA,
    BreeHouseB,
    /// The ring of ruins of Amon Sûl on Weathertop, and a broken arch.
    WeathertopRuin,
    RuinArch,
    /// The three trolls turned to stone.
    StoneTrolls,
    /// The Last Homely House of Rivendell, an elven tower, the domed
    /// pavilion and the lamps of its paths.
    LastHomelyHouse,
    ElvenTower,
    Gazebo,
    ElvenLamp,
    /// The Doors of Durin, closed, in the Walls of Moria.
    DurinDoors,
    /// A mallorn of Lothlórien with its flet and its stair round its trunk.
    MallornFlet,
    /// Galadriel's swan ship, the sailing ship of the elves and an elven
    /// rowing boat.
    SwanShip,
    ElvenShip,
    ElvenBoat,
    /// The kings of the Argonath: the first crowned, the second helmed.
    ArgonathA,
    ArgonathB,
    /// The seat of seeing on Amon Hen.
    AmonHenSeat,
}

/// The mill's wheel and the chimney over a hobbit hole, by their names in
/// `props.bin`; the props are by [`name`].
const WHEEL: &str = "mill_wheel";
const CHIMNEY: &str = "chimney";
/// The drawing of ithildin on the Doors of Durin (a design of our own, see
/// `tools/import_fellowship.py`), and the glow round its lines: pieces of
/// `props.bin` going with the doors.
const ITHILDIN: &str = "durin_ithildin";
const GLOW: &str = "durin_glow";
/// How far in front of the rock at the mouth of the tunnel into Moria the
/// back of the Doors of Durin stands (m): a little, so the stars drawn on
/// the rock over them show.
const DOORS_OFF_ROCK: f32 = 0.05;
/// The ithildin, silver with a touch of blue, as it shines in the film,
/// brighter than anything the sun lights (linear); and its glow, added over
/// the stone round its lines.
const ITHILDIN_LIGHT: LinearRgba = LinearRgba::rgb(2.2, 2.6, 3.6);
const GLOW_COLOR: Color = Color::srgb(0.16, 0.22, 0.42);
/// How far under the water a boat's keel floats (m), and how far the foot
/// of a king of the Argonath stands under the river (m).
const DRAUGHT: f32 = 0.6;
const WADE: f32 = 1.2;
/// How far either side of the middle of the road the towers of Bree's gate
/// stand (m), past the walls: the ground under them sets its foot.
const GATE_TOWERS: f32 = 14.5;
/// How far past what it lights the light of a [`Glow`] reaches, as many
/// times as far as it is from it: so far that it is as bright there as it
/// says (its light fades out only towards the end of its reach), and dark
/// well past it.
const GLOW_REACH: f32 = 2.5;
/// How much of a [`Glow`]'s cone it lights fully, the rest fading out to
/// its edge.
const GLOW_CORE: f32 = 0.6;
/// The shaft of a [`Glow`] coming down from the sky, seen in the air (see
/// [`Shaft`]): how many planes crossed round its axis make it, how far up
/// from what it lights it shows (m), and over how much of its foot it fades
/// in (m), dark where it reaches what it lights, so as not to veil it.
const SHAFT_PLANES: usize = 6;
const SHAFT_LENGTH: f32 = 110.0;
const SHAFT_CLEAR: f32 = 30.0;
/// How far from the cameras the shafts show (m, to their middle, some 55 m
/// up over what they light), fading out over so many more: seen coming up
/// to what they light, not from afar.
const SHAFT_REACH: f32 = 150.0;
const SHAFT_FADE: f32 = 60.0;

/// An arch of rock (see [`RockArch`]): how far its foot on the right sinks
/// under the road (m), and how far past its opening it reaches into the rock
/// on the left (m across); how thick it is across its curve at its foot,
/// over the road and where it goes into the rock (m); in how many pieces it
/// goes along its curve and round it; how rough it is, as rock broken
/// rather than cut, at two sizes (m either way); and how big each repetition
/// of the rock's texture is over it (m).
const ARCH_SINK: f32 = 6.0;
const ARCH_INTO: f32 = 26.0;
const ARCH_THICK: [f32; 3] = [5.5, 4.0, 8.0];
const ARCH_ALONG: usize = 48;
const ARCH_ROUND: usize = 18;
const ARCH_ROUGH: (f32, f32) = (1.7, 0.45);
const ARCH_TILE: f32 = 14.0;

/// Every prop's name in `props.bin`.
fn name(model: MiddleEarthModel) -> &'static str {
    match model {
        MiddleEarthModel::HobbitDoorGreen => "hobbit_door_green",
        MiddleEarthModel::HobbitDoorYellow => "hobbit_door_yellow",
        MiddleEarthModel::HobbitDoorRed => "hobbit_door_red",
        MiddleEarthModel::HobbitDoorBlue => "hobbit_door_blue",
        MiddleEarthModel::BagEnd => "bag_end",
        MiddleEarthModel::PartyTree => "party_tree",
        MiddleEarthModel::BagEndOak => "bag_end_oak",
        MiddleEarthModel::Mill => "mill",
        MiddleEarthModel::GreenDragon => "green_dragon",
        MiddleEarthModel::GreenDragonSign => "green_dragon_sign",
        MiddleEarthModel::GandalfCart => "gandalf_cart",
        MiddleEarthModel::LogPile => "log_pile",
        MiddleEarthModel::Scarecrow => "scarecrow",
        MiddleEarthModel::RootTree => "root_tree",
        MiddleEarthModel::Ferry => "ferry",
        MiddleEarthModel::BreeGate => "bree_gate",
        MiddleEarthModel::PrancingPony => "prancing_pony",
        MiddleEarthModel::BreeHouseA => "bree_house_a",
        MiddleEarthModel::BreeHouseB => "bree_house_b",
        MiddleEarthModel::WeathertopRuin => "weathertop_ruin",
        MiddleEarthModel::RuinArch => "ruin_arch",
        MiddleEarthModel::StoneTrolls => "stone_trolls",
        MiddleEarthModel::LastHomelyHouse => "last_homely_house",
        MiddleEarthModel::ElvenTower => "elven_tower",
        MiddleEarthModel::Gazebo => "gazebo",
        MiddleEarthModel::ElvenLamp => "elven_lamp",
        MiddleEarthModel::DurinDoors => "durin_doors",
        MiddleEarthModel::MallornFlet => "mallorn_flet",
        MiddleEarthModel::SwanShip => "swan_ship",
        MiddleEarthModel::ElvenShip => "elven_ship",
        MiddleEarthModel::ElvenBoat => "elven_boat",
        MiddleEarthModel::ArgonathA => "argonath_a",
        MiddleEarthModel::ArgonathB => "argonath_b",
        MiddleEarthModel::AmonHenSeat => "amon_hen_seat",
    }
}

/// Every model, for the tests.
#[cfg(test)]
const MODELS: [MiddleEarthModel; 34] = [
    MiddleEarthModel::HobbitDoorGreen,
    MiddleEarthModel::HobbitDoorYellow,
    MiddleEarthModel::HobbitDoorRed,
    MiddleEarthModel::HobbitDoorBlue,
    MiddleEarthModel::BagEnd,
    MiddleEarthModel::PartyTree,
    MiddleEarthModel::BagEndOak,
    MiddleEarthModel::Mill,
    MiddleEarthModel::GreenDragon,
    MiddleEarthModel::GreenDragonSign,
    MiddleEarthModel::GandalfCart,
    MiddleEarthModel::LogPile,
    MiddleEarthModel::Scarecrow,
    MiddleEarthModel::RootTree,
    MiddleEarthModel::Ferry,
    MiddleEarthModel::BreeGate,
    MiddleEarthModel::PrancingPony,
    MiddleEarthModel::BreeHouseA,
    MiddleEarthModel::BreeHouseB,
    MiddleEarthModel::WeathertopRuin,
    MiddleEarthModel::RuinArch,
    MiddleEarthModel::StoneTrolls,
    MiddleEarthModel::LastHomelyHouse,
    MiddleEarthModel::ElvenTower,
    MiddleEarthModel::Gazebo,
    MiddleEarthModel::ElvenLamp,
    MiddleEarthModel::DurinDoors,
    MiddleEarthModel::MallornFlet,
    MiddleEarthModel::SwanShip,
    MiddleEarthModel::ElvenShip,
    MiddleEarthModel::ElvenBoat,
    MiddleEarthModel::ArgonathA,
    MiddleEarthModel::ArgonathB,
    MiddleEarthModel::AmonHenSeat,
];

/// Where a prop stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Footing {
    /// On the ground: on the lowest of it under the prop, so that it never
    /// floats.
    Ground,
    /// Set into a grassy bank that rises over it (a hobbit hole).
    Bank,
    /// Afloat on the water.
    Afloat,
    /// Drawn up on a shore: on the ground or, where it is under the water,
    /// afloat.
    Shore,
    /// Standing on a rock in the river, its foot a little under the water
    /// where the rock is under it.
    Wading,
    /// Over the road, on the lower of the ground under its two sides.
    OverRoad,
}

fn footing(model: MiddleEarthModel) -> Footing {
    match model {
        MiddleEarthModel::HobbitDoorGreen
        | MiddleEarthModel::HobbitDoorYellow
        | MiddleEarthModel::HobbitDoorRed
        | MiddleEarthModel::HobbitDoorBlue
        | MiddleEarthModel::BagEnd => Footing::Bank,
        MiddleEarthModel::SwanShip | MiddleEarthModel::ElvenShip | MiddleEarthModel::Ferry => {
            Footing::Afloat
        }
        MiddleEarthModel::ElvenBoat => Footing::Shore,
        MiddleEarthModel::ArgonathA | MiddleEarthModel::ArgonathB => Footing::Wading,
        MiddleEarthModel::BreeGate | MiddleEarthModel::DurinDoors => Footing::OverRoad,
        _ => Footing::Ground,
    }
}

/// Whether a prop is one of the landmarks, to be seen from afar: no tree
/// stands between it and the road coming at it. The hobbit holes too, high
/// across the water from the road.
fn landmark(model: MiddleEarthModel) -> bool {
    matches!(
        model,
        MiddleEarthModel::HobbitDoorGreen
            | MiddleEarthModel::HobbitDoorYellow
            | MiddleEarthModel::HobbitDoorRed
            | MiddleEarthModel::HobbitDoorBlue
            | MiddleEarthModel::BagEnd
            | MiddleEarthModel::BagEndOak
            | MiddleEarthModel::PartyTree
            | MiddleEarthModel::Mill
            | MiddleEarthModel::GreenDragon
            | MiddleEarthModel::RootTree
            | MiddleEarthModel::PrancingPony
            | MiddleEarthModel::WeathertopRuin
            | MiddleEarthModel::StoneTrolls
            | MiddleEarthModel::LastHomelyHouse
            | MiddleEarthModel::ElvenTower
            | MiddleEarthModel::Gazebo
            | MiddleEarthModel::DurinDoors
            | MiddleEarthModel::MallornFlet
            | MiddleEarthModel::SwanShip
            | MiddleEarthModel::ElvenShip
            | MiddleEarthModel::ArgonathA
            | MiddleEarthModel::ArgonathB
            | MiddleEarthModel::AmonHenSeat
    )
}

/// Whether a prop is one of Rivendell's halls.
fn rivendells(model: MiddleEarthModel) -> bool {
    matches!(
        model,
        MiddleEarthModel::LastHomelyHouse | MiddleEarthModel::ElvenTower | MiddleEarthModel::Gazebo
    )
}

impl MiddleEarth {
    /// Where no tree stands, for the landmarks to be seen from where the road
    /// comes at them (what is low grows there as anywhere: see
    /// [`crate::game::woods`]).
    pub fn views(&self, track: &Track) -> Vec<Footprint> {
        (self.props.iter())
            .filter(|prop| landmark(prop.model))
            .flat_map(|prop| in_view(track, spot(track, prop).0))
            .collect()
    }
}

pub struct MiddleEarthPlugin;

impl Plugin for MiddleEarthPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((reflection::plugin, rivendell::plugin));
    }
}

impl Theme for MiddleEarth {
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        spawn_middle_earth(world, track, terrain, self, scenery, assets)
    }

    fn packs() -> &'static [&'static str] {
        &[PACK]
    }
}

/// The scenery of Middle-earth of a circuit, and the circuit's flowers
/// among it, clear of its props. Returns the ground the props take.
fn spawn_middle_earth(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    middle_earth: &MiddleEarth,
    scenery: &Scenery,
    assets: &mut Assets3d,
) -> Vec<Footprint> {
    let props = assets.packs.get(PACK);
    // Shining of themselves: the ithildin, and its glow, added over the
    // stone.
    let gate = GateMaterials {
        ithildin: assets.materials.add(StandardMaterial {
            base_color: Color::BLACK,
            emissive: ITHILDIN_LIGHT,
            ..default()
        }),
        glow: assets.materials.add(StandardMaterial {
            base_color: GLOW_COLOR,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            ..default()
        }),
    };
    let bounds = |model| {
        let piece = props.piece(name(model));
        (piece.low, piece.high)
    };
    let village = village(track, terrain, middle_earth.props, bounds);
    let mut hamlets = Hamlets::default();
    for (count, bank) in village.banks.iter().enumerate() {
        hamlets.hole(&village, bank, count);
    }
    let mut taken: Vec<Footprint> = middle_earth
        .props
        .iter()
        .flat_map(|prop| {
            spawn_prop(
                world,
                track,
                terrain,
                prop,
                props,
                &gate,
                &village,
                &mut assets.mirrored,
            )
        })
        .collect();
    for (thing, seed) in middle_earth.things.iter().zip(0..) {
        hamlets.thing(&village, thing, seed);
        taken.push((thing.at, thing.kind.reach()));
    }
    for row in middle_earth.houses {
        // (Its own neighbours stand wall to wall: what they take counts for
        // the rows after it.)
        let plots = bree::plots(row, track, terrain, &taken);
        for plot in &plots {
            alpine::kit::put(world, assets, bree::house(plot), plot.at);
        }
        taken.extend(plots.iter().map(bree::Plot::takes));
        let paving = bree::paving(row, track, terrain);
        alpine::kit::put(world, assets, paving, Transform::default());
    }
    if !middle_earth.arches.is_empty() {
        // The rock of the cliffs they come out of.
        let (texture, roughness, reflectance) =
            ground_look(Ground::Rock, terrain.soil(), assets.textures);
        let material = assets.materials.add(StandardMaterial {
            base_color_texture: texture.cloned(),
            perceptual_roughness: roughness,
            reflectance,
            ..default()
        });
        for arch in middle_earth.arches {
            world.spawn((
                Mesh3d(assets.meshes.add(rock_arch(track, arch))),
                MeshMaterial3d(material.clone()),
            ));
            taken.extend(arch_feet(track, arch));
        }
    }
    // Low bushes along the lanes, out of the way of what stands there.
    hamlets.along_lanes(&village, middle_earth.paths, &taken);
    // What is built there and what grows in the gardens, and the fronts of the
    // holes, mirrored whole in the Water.
    let mirrored = |colors: Option<Handle<Image>>| Mirrored {
        colors,
        sun: Palette::of(scenery.sky).sun_direction(),
        level: SEA_LEVEL,
        lake: None,
    };
    if !hamlets.works.is_empty() {
        let works = (assets.meshes).add(std::mem::take(&mut hamlets.works).build());
        world.spawn((Mesh3d(works.clone()), mirrored(None)));
        world.spawn((Mesh3d(works), alpine::kit::Alpine));
    }
    let atlas = (assets.materials.get(&props.material))
        .and_then(|material| material.base_color_texture.clone());
    // Rivendell's courts, and its halls mirrored in its lake.
    if let Some(rivendell) = &middle_earth.rivendell {
        let mut works = MeshBuilder::default();
        for court in rivendell.courts {
            rivendell::court(&mut works, terrain, court, rivendell.stairs);
            taken.push((court.center, court.radius + 1.0));
        }
        let up = |at: Vec2| {
            (rivendell.courts.iter())
                .filter(|court| court.center.distance(at) < court.radius + 0.5)
                .map(|court| rivendell::floor(terrain, court))
                .fold(terrain.height(at), f32::max)
        };
        for stair in rivendell.stairs {
            rivendell::stair(&mut works, stair, [up(stair.from), up(stair.to)]);
            taken.push((
                (stair.from + stair.to) / 2.0,
                stair.from.distance(stair.to) / 2.0,
            ));
        }
        let lake = Some(rivendell.lake);
        let level = terrain.water_level(rivendell.lake.center);
        let mut water = MeshBuilder::default();
        for fall in rivendell.falls {
            rivendell::fall(&mut water, terrain, fall, level);
        }
        world.spawn((Mesh3d(assets.meshes.add(water.build())), rivendell::Falling));
        let works = assets.meshes.add(works.build());
        let in_lake = |colors| Mirrored {
            lake,
            level,
            ..mirrored(colors)
        };
        world.spawn((Mesh3d(works.clone()), in_lake(None)));
        world.spawn((Mesh3d(works), alpine::kit::Alpine));
        for prop in middle_earth.props {
            if rivendells(prop.model) {
                let (position, rotation) = spot(track, prop);
                let piece = props.piece(name(prop.model));
                let size = (piece.high - piece.low) * prop.scale;
                let foot = foot(track, terrain, prop, size.x.max(size.z) / 2.0);
                world.spawn((
                    Mesh3d(piece.mesh.clone()),
                    in_lake(atlas.clone()),
                    Transform::from_xyz(position.x, foot, position.y)
                        .with_rotation(rotation)
                        .with_scale(Vec3::splat(prop.scale)),
                ));
            }
        }
    }
    for prop in middle_earth.props {
        if footing(prop.model) == Footing::Bank {
            let (position, rotation) = spot(track, prop);
            let bank = (village.banks.iter())
                .find(|bank| bank.base.xz().distance(position) < 0.1)
                .expect("every hole has its bank");
            world.spawn((
                Mesh3d(props.piece(name(prop.model)).mesh.clone()),
                mirrored(atlas.clone()),
                Transform::from_translation(bank.base)
                    .with_rotation(rotation)
                    .with_scale(Vec3::splat(prop.scale)),
            ));
        }
    }
    if !hamlets.leaves.is_empty() {
        // Leaves, as a hedge's: the grass's photo, as dark as the grass.
        let [red, green, blue, _] = shaded(Color::WHITE, scenery.grass_shade);
        let material = assets.materials.add(StandardMaterial {
            base_color: Color::linear_rgb(red, green, blue),
            base_color_texture: Some(assets.textures.grass.clone()),
            perceptual_roughness: 0.95,
            reflectance: 0.15,
            ..default()
        });
        let bushes = std::mem::take(&mut hamlets.leaves).build();
        world.spawn((Mesh3d(assets.meshes.add(bushes)), MeshMaterial3d(material)));
    }
    if !hamlets.dressing.is_empty() {
        // Cloth, flags and flowers, seen from either side.
        let material = assets.materials.add(StandardMaterial {
            perceptual_roughness: 0.9,
            cull_mode: None,
            double_sided: true,
            ..default()
        });
        let dressing = (assets.meshes).add(std::mem::take(&mut hamlets.dressing).build());
        world.spawn((Mesh3d(dressing.clone()), mirrored(None)));
        world.spawn((Mesh3d(dressing), MeshMaterial3d(material)));
    }
    if !hamlets.turf.is_empty() {
        // The banks are grass, as the ground they rise from.
        let material = assets.materials.add(StandardMaterial {
            base_color_texture: Some(assets.textures.grass.clone()),
            perceptual_roughness: 0.9,
            reflectance: 0.18,
            ..default()
        });
        world.spawn((
            Mesh3d(assets.meshes.add(hamlets.turf.build())),
            MeshMaterial3d(material),
        ));
    }
    if let Some(paths) = path_mesh(middle_earth.paths, &village) {
        // Bare earth: the sand's grain, tinted brown by the vertices.
        let material = assets.materials.add(StandardMaterial {
            base_color_texture: Some(assets.textures.sand.clone()),
            perceptual_roughness: 0.95,
            reflectance: 0.12,
            ..default()
        });
        world.spawn((Mesh3d(assets.meshes.add(paths)), MeshMaterial3d(material)));
    }
    taken.extend(path_footprints(middle_earth.paths));
    for glow in middle_earth.glows {
        world.spawn((
            glow_light(glow),
            Transform::from_translation(glow.from).looking_at(glow.to, Vec3::Y),
        ));
    }
    let shafts = middle_earth
        .glows
        .iter()
        .filter_map(|glow| glow.shaft.map(|shaft| (glow, shaft)));
    if shafts.clone().next().is_some() {
        // Light in the air: added over what is behind it, seen from either
        // side, not fogged.
        let material = assets.materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            double_sided: true,
            fog_enabled: false,
            ..default()
        });
        for (glow, shaft) in shafts {
            world.spawn((
                Mesh3d(assets.meshes.add(shaft_mesh(glow, shaft))),
                MeshMaterial3d(material.clone()),
                fading_out(SHAFT_REACH, SHAFT_FADE, true),
            ));
        }
    }
    // The circuit's flowers, clear of its props.
    if let Some(flowers) = assets.flowers.take() {
        let meadows = spawn_flowers(world, terrain, scenery.flowers, flowers, &taken, assets);
        taken.extend(meadows);
    }
    taken
}

/// Where an arch of rock stands: the middle of the road under it, across
/// the road to the left (turned as the arch is) and along it.
fn arch_frame(track: &Track, arch: &RockArch) -> (Vec3, Vec3, Vec3) {
    let index = track.index_at(arch.along);
    let foot = track.surface_point(index, 0.0);
    let left = track.offset_point(index, 1.0) - track.offset_point(index, 0.0);
    let left = Vec2::from_angle(arch.turn).rotate(left.normalize());
    (
        foot,
        Vec3::new(left.x, 0.0, left.y),
        Vec3::new(-left.y, 0.0, left.x),
    )
}

/// The curve of an arch's rock (see [`rock_arch`]), at `t` from its foot on
/// the right (0) to where it goes into the rock on the left (1): where it
/// is, across (m, to the left) and up (m) from the middle of the road, and
/// how thick it is across it there (m). Up steeply from its sunk foot, over
/// the road, and on into the rock, sinking a little.
fn arch_curve(arch: &RockArch, t: f32) -> (Vec2, f32) {
    let half = arch.width / 2.0;
    let crown = arch.height + ARCH_THICK[1];
    // Its foot's inside at the opening's edge.
    let foot = half + ARCH_THICK[0];
    let points = [
        Vec2::new(-foot, -ARCH_SINK),
        Vec2::new(-(foot + 1.0), crown * 1.05),
        Vec2::new(half * 0.2, crown * 1.18),
        Vec2::new(half + ARCH_INTO, crown * 0.7),
    ];
    let u = 1.0 - t;
    let at = points[0] * u * u * u
        + points[1] * 3.0 * u * u * t
        + points[2] * 3.0 * u * t * t
        + points[3] * t * t * t;
    let thick = if t < 0.5 {
        ARCH_THICK[0].lerp(ARCH_THICK[1], smoothstep(0.0, 0.5, t))
    } else {
        ARCH_THICK[1].lerp(ARCH_THICK[2], smoothstep(0.5, 1.0, t))
    };
    (at, thick)
}

/// The ground an arch takes (see [`arch_frame`]): its foot, and where it
/// goes into the rock, kept clear of trees.
fn arch_feet(track: &Track, arch: &RockArch) -> [Footprint; 2] {
    let (foot, across, _) = arch_frame(track, arch);
    [0.0, 1.0].map(|t| {
        let (at, thick) = arch_curve(arch, t);
        let at = foot + across * at.x;
        (Vec2::new(at.x, at.z), thick + arch.depth / 2.0)
    })
}

/// A rough fractal noise in space, about ½, over features `size` metres
/// across.
fn rock_noise(p: Vec3, size: f32) -> f32 {
    let a = fbm(Vec2::new(p.x + 0.7 * p.y, p.z) / size, 3);
    let b = fbm(
        Vec2::new(p.y - 0.6 * p.z, p.x) / size + Vec2::splat(31.0),
        3,
    );
    (a + b) / 2.0
}

/// An arch of rock over the road (see [`RockArch`]), as the sea's arches on
/// a beach of cliffs: rock out of the rock on the left, over the road,
/// down onto its foot on the right, sunk under the road: round its curve
/// ([`arch_curve`]) a body as thick across it as the curve says and as
/// `depth` along the road, its section swelling and narrowing, its surface
/// broken at two sizes, smooth between (no cut faces), so it is rock as it
/// broke and the sea wore it, not cut.
fn rock_arch(track: &Track, arch: &RockArch) -> Mesh {
    let (foot, across, along) = arch_frame(track, arch);
    let mut positions = Vec::with_capacity((ARCH_ALONG + 1) * ARCH_ROUND);
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut colors = Vec::with_capacity(positions.capacity());
    for k in 0..=ARCH_ALONG {
        let t = k as f32 / ARCH_ALONG as f32;
        let (at, thick) = arch_curve(arch, t);
        let ahead =
            arch_curve(arch, (t + 0.01).min(1.0)).0 - arch_curve(arch, (t - 0.01).max(0.0)).0;
        // Out from the curve, in the plane across the road.
        let out = Vec2::new(-ahead.y, ahead.x).normalize_or_zero();
        let middle = foot + across * at.x + Vec3::Y * at.y;
        let out = across * out.x + Vec3::Y * out.y;
        for n in 0..ARCH_ROUND {
            let angle = std::f32::consts::TAU * n as f32 / ARCH_ROUND as f32;
            let round = out * (thick * angle.cos()) + along * (arch.depth / 2.0 * angle.sin());
            let p = middle + round;
            // Broken: bulging and hollowed out at two sizes, never more
            // than the rock is thick.
            let rough = ARCH_ROUGH.0 * 2.0 * (rock_noise(p, 7.0) - 0.5)
                + ARCH_ROUGH.1 * 2.0 * (rock_noise(p, 1.8) - 0.5);
            let p = p + round.normalize_or_zero() * rough.max(-0.5 * thick);
            positions.push(p.to_array());
            let flat = p - foot;
            uvs.push([
                (flat.dot(along) + flat.dot(across)) / ARCH_TILE,
                -flat.y / ARCH_TILE,
            ]);
            let shade = 0.78 + 0.22 * smoothstep(-ARCH_SINK, arch.height, flat.y);
            colors.push([shade, shade, shade, 1.0]);
        }
    }
    let mut indices = Vec::with_capacity(ARCH_ALONG * ARCH_ROUND * 6);
    for k in 0..ARCH_ALONG as u32 {
        for n in 0..ARCH_ROUND as u32 {
            let next = (n + 1) % ARCH_ROUND as u32;
            let (a, b) = (k * ARCH_ROUND as u32 + n, k * ARCH_ROUND as u32 + next);
            let (c, d) = (b + ARCH_ROUND as u32, a + ARCH_ROUND as u32);
            indices.extend([a, b, c, a, c, d]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    // Wound the way its outside faces: on top of its crown, up.
    let top = (ARCH_ALONG / 2) * ARCH_ROUND;
    let upward = matches!(
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
        Some(VertexAttributeValues::Float32x3(normals)) if normals[top][1] > 0.0
    );
    if !upward {
        if let Some(Indices::U32(indices)) = mesh.indices_mut() {
            for triangle in indices.as_chunks_mut::<3>().0.iter_mut() {
                triangle.swap(1, 2);
            }
        }
        mesh.compute_smooth_normals();
    }
    mesh
}

/// The light of a [`Glow`]: a spot light shining at its target, as bright
/// there as the glow says (a spot light's lumens spread as a point light's,
/// over the whole sphere), reaching well past it, casting no shadow.
fn glow_light(glow: &Glow) -> SpotLight {
    let distance = glow.from.distance(glow.to);
    SpotLight {
        color: glow.color,
        intensity: glow.illuminance * 4.0 * std::f32::consts::PI * distance * distance,
        range: distance * GLOW_REACH,
        radius: 0.0,
        shadow_maps_enabled: false,
        outer_angle: glow.angle,
        inner_angle: glow.angle * GLOW_CORE,
        ..default()
    }
}

/// The shaft of light a [`Glow`] comes down from the sky in, as it shows in
/// the air: planes crossed round its axis, from what it lights up towards
/// where it comes from, as wide at their foot as its light, its soft edge
/// and all, and spreading wider up into the sky, as light diffused through
/// the haze and the clouds, as much as its `shaft` says; brightest down
/// their middle a little way over what it lights (as bright as `shaft`
/// says there), fading in from dark over [`SHAFT_CLEAR`] above it, and
/// fading out softly to their edges and up into the sky.
fn shaft_mesh(glow: &Glow, shaft: Shaft) -> Mesh {
    const ROWS: usize = 16;
    const ACROSS: [f32; 9] = [-1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0];
    let distance = glow.from.distance(glow.to);
    let up = (glow.from - glow.to) / distance;
    let length = SHAFT_LENGTH.min(distance);
    let foot = distance * glow.angle.tan();
    let light = glow.color.to_linear();
    // How bright it is up its middle, from 0 at its foot to 1 at its top:
    // fading in over its foot, out up into the sky, at most 1.
    let along = |t: f32| smoothstep(0.0, SHAFT_CLEAR / length, t) * (1.0 - t).powi(2);
    let brightest = (0..=ROWS)
        .map(|row| along(row as f32 / ROWS as f32))
        .fold(0.0, f32::max);
    let mut builder = MeshBuilder::default();
    for plane in 0..SHAFT_PLANES {
        let turn = plane as f32 * std::f32::consts::PI / SHAFT_PLANES as f32;
        let across = Quat::from_axis_angle(up, turn) * up.any_orthonormal_vector();
        let corner = |row: usize, column: usize| {
            let t = row as f32 / ROWS as f32;
            let radius = foot * (1.0 + (shaft.spread - 1.0) * t);
            let fade = along(t) / brightest * (1.0 - ACROSS[column].powi(2)).powi(2);
            (
                glow.to + up * length * t + across * radius * ACROSS[column],
                Vec2::new(column as f32, row as f32),
                // Added as light is, by its colour alone: opaque.
                Color::from((light * (shaft.light * fade)).with_alpha(1.0)),
            )
        };
        let facing = across.cross(up);
        for row in 0..ROWS {
            for column in 0..ACROSS.len() - 1 {
                let (a, b) = (corner(row, column), corner(row, column + 1));
                let (c, d) = (corner(row + 1, column + 1), corner(row + 1, column));
                builder.shaded_triangle([a, b, c], facing);
                builder.shaded_triangle([a, c, d], facing);
            }
        }
    }
    builder.build()
}

/// The lowest of the ground under a prop round `position`, `reach` metres
/// across its middle.
fn lowest_ground(terrain: &Terrain, position: Vec2, reach: f32) -> f32 {
    [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
        .into_iter()
        .map(|offset| terrain.height(position + offset * 0.6 * reach))
        .fold(f32::MAX, f32::min)
}

/// How high a prop's foot stands (see [`Footing`]).
fn foot(track: &Track, terrain: &Terrain, prop: &Prop<MiddleEarthModel>, reach: f32) -> f32 {
    let (position, _) = spot(track, prop);
    let ground = || lowest_ground(terrain, position, reach);
    match footing(prop.model) {
        Footing::Ground | Footing::Bank => ground(),
        Footing::Afloat => SEA_LEVEL - DRAUGHT,
        Footing::Shore => ground().max(SEA_LEVEL - DRAUGHT),
        Footing::Wading => ground().max(SEA_LEVEL - WADE),
        Footing::OverRoad => {
            let along = match prop.spot {
                Spot::Over { along } => along,
                _ => track.along(&track.nearest(position)),
            };
            let index = track.index_at(along);
            [-GATE_TOWERS, GATE_TOWERS]
                .into_iter()
                .map(|lateral| {
                    let road = track.surface_point(index, lateral).y;
                    road.min(terrain.height(track.offset_point(index, lateral)))
                })
                .fold(f32::MAX, f32::min)
                - 0.3
        }
    }
}

/// The hamlets' ground: the terrain and the banks of the hobbit holes among
/// `props`, whose models' boxes `bounds` gives.
fn village<'a>(
    track: &Track,
    terrain: &'a Terrain,
    props: &[Prop<MiddleEarthModel>],
    bounds: impl Fn(MiddleEarthModel) -> (Vec3, Vec3),
) -> Village<'a> {
    let holes = props
        .iter()
        .filter(|prop| footing(prop.model) == Footing::Bank);
    let banks = holes.map(|prop| {
        let (low, high) = bounds(prop.model);
        let (low, high) = (low * prop.scale, high * prop.scale);
        let reach = (high.x - low.x).max(high.z - low.z) / 2.0;
        let (position, rotation) = spot(track, prop);
        let base = Vec3::new(position.x, foot(track, terrain, prop, reach), position.y);
        Bank::of(low, high, base, rotation)
    });
    Village {
        terrain,
        banks: banks.collect(),
    }
}

/// The materials of the ithildin on the Doors of Durin and of its glow.
struct GateMaterials {
    ithildin: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
}

/// A prop, standing as its [`Footing`] says; the mill with its wheel
/// turning, a hobbit hole in its bank with its chimney over it, the Doors of
/// Durin against the rock at the mouth of the tunnel, their ithildin shining.
/// Returns the ground it takes: the middle of its box and how far it reaches
/// from it.
#[allow(clippy::too_many_arguments)]
fn spawn_prop(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    prop: &Prop<MiddleEarthModel>,
    props: &PropPack,
    gate: &GateMaterials,
    village: &Village,
    mirrored: &mut Vec<MirrorPoint>,
) -> Vec<Footprint> {
    let piece = props.piece(name(prop.model));
    let (position, rotation) = spot(track, prop);
    let (low, high) = (piece.low * prop.scale, piece.high * prop.scale);
    let reach = (high.x - low.x).max(high.z - low.z) / 2.0;
    let foot = foot(track, terrain, prop, reach);
    let material = MeshMaterial3d(props.material.clone());
    // The mill and its wheel have their origin at the middle of the axle,
    // as high over the ground as the mill reaches down.
    let lift = if prop.model == MiddleEarthModel::Mill {
        -low.y
    } else {
        0.0
    };
    let mut transform = Transform::from_xyz(position.x, foot + lift, position.y)
        .with_rotation(rotation)
        .with_scale(Vec3::splat(prop.scale));
    // The Doors of Durin stand where they are placed with their back, at
    // the rock of the mouth of the tunnel, their front to the riders coming.
    if prop.model == MiddleEarthModel::DurinDoors {
        transform.translation += rotation * Vec3::Z * (DOORS_OFF_ROCK - low.z);
    }
    world.spawn((Mesh3d(piece.mesh.clone()), material.clone(), transform));
    // (The Water before Hobbiton, the pool and the rivers mirror them.)
    // (But the hobbit holes and Rivendell's halls, mirrored whole: see [`reflection`].)
    if footing(prop.model) != Footing::Bank && !rivendells(prop.model) {
        mirrored.extend(piece.surface.iter().map(|point| point.placed(&transform)));
    }
    if prop.model == MiddleEarthModel::DurinDoors {
        for (part, paint) in [(ITHILDIN, &gate.ithildin), (GLOW, &gate.glow)] {
            world.spawn((
                Mesh3d(props.piece(part).mesh.clone()),
                MeshMaterial3d(paint.clone()),
                transform,
            ));
        }
    }
    if prop.model == MiddleEarthModel::Mill {
        let wheel = props.piece(WHEEL);
        world.spawn((
            Mesh3d(wheel.mesh.clone()),
            material.clone(),
            transform,
            Turning,
        ));
    }
    if footing(prop.model) == Footing::Bank {
        let base = Vec3::new(position.x, foot, position.y);
        let bank = Bank::of(low, high, base, rotation);
        // A chimney rising out of the turf, behind and to one side.
        let chimney = props.piece(CHIMNEY);
        let at = bank.world(Vec2::new(bank.half_width * 0.5, bank.brow - 3.2));
        world.spawn((
            Mesh3d(chimney.mesh.clone()),
            material,
            Transform::from_translation(village.on(at, -0.4)).with_rotation(rotation),
        ));
        return bank.takes().to_vec();
    }
    let middle = (low + high) / 2.0;
    let turned = transform.translation - Vec3::new(position.x, transform.translation.y, position.y)
        + rotation * Vec3::new(middle.x, 0.0, middle.z);
    vec![(position + Vec2::new(turned.x, turned.z), reach)]
}

#[cfg(test)]
mod tests {
    use super::hobbiton::path_samples;
    use super::*;
    use crate::game::CIRCUITS;
    use motorust_engine::bike::model::imported::read;
    use motorust_engine::track::WALL_DISTANCE;
    use motorust_engine::world::prop_pack::{VIEW_CLEAR, bounds};

    /// The props' pack, read as the game reads it.
    fn pack() -> Vec<(String, Mesh)> {
        read(motorust_engine::content::file(
            "models/fellowship/props.bin",
        ))
        .meshes
        .into_iter()
        .map(|piece| (piece.name, piece.mesh))
        .collect()
    }

    fn piece<'a>(pack: &'a [(String, Mesh)], name: &str) -> &'a Mesh {
        &pack
            .iter()
            .find(|(piece, _)| piece == name)
            .unwrap_or_else(|| panic!("no {name}"))
            .1
    }

    fn positions(mesh: &Mesh) -> &[[f32; 3]] {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|p| p.as_float3())
            .unwrap()
    }

    /// The circuits with the scenery of Middle-earth.
    fn in_middle_earth() -> Vec<(&'static motorust_engine::circuits::Circuit, Track, Terrain)> {
        CIRCUITS
            .iter()
            .filter(|circuit| circuit.scenery.themes.get::<MiddleEarth>().is_some())
            .map(|circuit| {
                let track = Track::new(&circuit.layout);
                let terrain = Terrain::new(&track, &circuit.scenery);
                (circuit, track, terrain)
            })
            .collect()
    }

    /// The hamlets' ground on a circuit.
    fn village_of<'a>(
        circuit: &motorust_engine::circuits::Circuit,
        track: &Track,
        terrain: &'a Terrain,
    ) -> Village<'a> {
        let pack = pack();
        let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
        village(track, terrain, middle_earth.props, |model| {
            bounds(piece(&pack, name(model)))
        })
    }

    #[test]
    fn the_turf_of_the_hill_comes_down_to_the_eaves_of_the_holes_and_covers_no_front() {
        crate::game::register();
        for (circuit, track, terrain) in &in_middle_earth() {
            let village = village_of(circuit, track, terrain);
            assert!(village.banks.len() >= 12, "{}", circuit.name);
            for bank in &village.banks {
                let at = |x: f32, z: f32| bank.world(Vec2::new(x, z));
                // Over it, grass as high as its top or more.
                let roof = village.height(at(0.0, bank.brow - 0.5));
                assert!(
                    roof > bank.base.y + bank.top - 0.3,
                    "{}: no turf over the hole at {}",
                    circuit.name,
                    bank.base
                );
                // Before its door, the ground as low as its doorstep, its
                // own hill's or another's: nothing buries it.
                for x in [-0.6, 0.0, 0.6] {
                    for ahead in [0.6, 2.0, 5.0, 8.0] {
                        let at = at(x * bank.half_width, bank.brow + ahead);
                        let over = village.height(at) - bank.base.y;
                        assert!(
                            over < 0.8,
                            "{}: the ground {over} m up the front at {}",
                            circuit.name,
                            bank.base
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn what_stands_about_the_hamlets_is_clear_of_the_roads_and_the_fronts() {
        crate::game::register();
        for (circuit, track, terrain) in &in_middle_earth() {
            let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
            assert!(!middle_earth.things.is_empty(), "{}", circuit.name);
            let village = village_of(circuit, track, terrain);
            for thing in middle_earth.things {
                let what = format!("{}: {:?} at {}", circuit.name, thing.kind, thing.at);
                let road = track.nearest(thing.at).distance;
                assert!(road > WALL_DISTANCE + 0.5, "{what}: {road} m from a road");
                let by_water = matches!(
                    thing.kind,
                    hobbiton::Rustic::Reeds | hobbiton::Rustic::Jetty
                );
                assert!(
                    by_water || terrain.height(thing.at) > SEA_LEVEL + 0.3,
                    "{what}: in the water"
                );
                for bank in &village.banks {
                    let door = bank.world(Vec2::new(0.0, bank.brow + 2.0));
                    assert!(door.distance(thing.at) > 3.0, "{what}: before a door");
                }
            }
        }
    }

    #[test]
    fn rivendells_halls_stand_on_their_courts_by_a_lake_off_the_road() {
        crate::game::register();
        for (circuit, track, terrain) in &in_middle_earth() {
            let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
            let rivendell = middle_earth.rivendell.as_ref().unwrap();
            for prop in middle_earth.props.iter().filter(|p| rivendells(p.model)) {
                let (at, _) = spot(track, prop);
                assert!(
                    (rivendell.courts.iter())
                        .any(|court| court.center.distance(at) < court.radius / 2.0),
                    "{}: {:?} on no court",
                    circuit.name,
                    prop.model
                );
            }
            for court in rivendell.courts {
                let road = track.nearest(court.center).distance;
                assert!(road > court.radius + WALL_DISTANCE, "{}", court.center);
                // Its floor over all the ground under what stands on it.
                let floor = rivendell::floor(terrain, court);
                for k in 0..12 {
                    let way = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 12.0);
                    let ground = terrain.height(court.center + way * court.radius * 0.5);
                    assert!(ground < floor + 0.6, "{}: {ground} {floor}", court.center);
                }
            }
            // The falls down, and into the lake or another's foot; the lake
            // over the ground of its bed.
            let level = terrain.water_level(rivendell.lake.center);
            assert!(terrain.height(rivendell.lake.center) < level - 0.5);
            for fall in rivendell.falls {
                assert!(terrain.height(fall.from) > terrain.height(fall.to) + 1.0);
            }
        }
    }

    #[test]
    fn the_buildings_stand_on_their_ground_not_buried_in_it() {
        crate::game::register();
        // The ground round a building, as far out as most of its walls,
        // rises over its foot by no more than a fifth of its height: the
        // ruins on Weathertop's summit, not in the bank under it. (The seat
        // of seeing is set into the slope of Amon Hen behind it.)
        let pack = pack();
        let buildings = [
            MiddleEarthModel::WeathertopRuin,
            MiddleEarthModel::StoneTrolls,
            MiddleEarthModel::PrancingPony,
            MiddleEarthModel::GreenDragon,
            MiddleEarthModel::LastHomelyHouse,
            MiddleEarthModel::ElvenTower,
            MiddleEarthModel::Gazebo,
        ];
        for (circuit, track, terrain) in &in_middle_earth() {
            let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
            for prop in middle_earth
                .props
                .iter()
                .filter(|p| buildings.contains(&p.model))
            {
                let (low, high) = bounds(piece(&pack, name(prop.model)));
                let reach = (high.x - low.x).max(high.z - low.z) / 2.0;
                let (position, _) = spot(track, prop);
                let foot = foot(track, terrain, prop, reach);
                let over = (0..16)
                    .map(|k| {
                        let turn = k as f32 * std::f32::consts::TAU / 16.0;
                        let at = position + Vec2::from_angle(turn) * 0.8 * reach;
                        terrain.height(at) - foot
                    })
                    .fold(f32::MIN, f32::max);
                assert!(
                    over < 0.2 * (high.y - low.y),
                    "{}: {:?} buried {over:.1} m",
                    circuit.name,
                    prop.model
                );
            }
        }
    }

    #[test]
    fn every_prop_is_in_the_pack_on_the_ground_and_light() {
        crate::game::register();
        let pack = pack();
        for name in MODELS
            .iter()
            .map(|&model| name(model))
            .chain([WHEEL, CHIMNEY])
        {
            let mesh = piece(&pack, name);
            let (low, high) = bounds(mesh);
            // The mill and its wheel are about the wheel's axle; the rest
            // stand on the ground, centred on their origin (the great trees
            // on the foot of their trunks).
            if name != "mill" && name != WHEEL {
                assert!(low.y.abs() < 1e-3, "{name} stands on the ground");
            }
            if !matches!(
                name,
                "mill"
                    | WHEEL
                    | "party_tree"
                    | "bag_end_oak"
                    | "root_tree"
                    | "mallorn_flet"
                    | "durin_doors"
            ) {
                assert!((low.x + high.x).abs() < 0.05 * (high.x - low.x), "{name}");
                assert!((low.z + high.z).abs() < 0.05 * (high.z - low.z), "{name}");
            }
            let triangles = mesh.indices().unwrap().len() / 3;
            assert!(triangles < 8_000, "{name}: {triangles} triangles");
            assert!(high.y - low.y < 61.0, "{name}: {} m", high.y - low.y);
        }
        // The kings of the Argonath, 60 m high.
        let (low, high) = bounds(piece(&pack, "argonath_a"));
        assert!((high.y - low.y - 60.0).abs() < 0.1);
    }

    #[test]
    fn the_mill_wheel_turns_about_its_axle_against_the_mill() {
        crate::game::register();
        let pack = pack();
        let (wheel_low, wheel_high) = bounds(piece(&pack, WHEEL));
        let (mill_low, mill_high) = bounds(piece(&pack, "mill"));
        // Round its axle, at the origin.
        assert!(
            (wheel_low.x + wheel_high.x).abs() < 0.2,
            "{wheel_low} {wheel_high}"
        );
        assert!(
            (wheel_low.y + wheel_high.y).abs() < 0.2,
            "{wheel_low} {wheel_high}"
        );
        // The axle over the ground, the wheel's rim a little into it.
        assert!(mill_low.y < -2.0, "{mill_low}");
        let sunk = mill_low.y - wheel_low.y;
        assert!((0.1..0.6).contains(&sunk), "{sunk} m into the ground");
        // The mill behind the wheel (towards -Z), the wheel turning clear
        // of its wall.
        let wall = positions(piece(&pack, "mill"))
            .iter()
            .filter(|p| p[0].abs() < 2.0 && p[1].abs() < 1.5)
            .map(|p| p[2])
            .fold(f32::MIN, f32::max);
        assert!(
            wall < wheel_low.z,
            "the wall at {wall}, the wheel from {}",
            wheel_low.z
        );
        assert!(mill_high.z < wheel_high.z);
    }

    #[test]
    fn bree_gate_leaves_the_road_clear_under_its_beam() {
        crate::game::register();
        let pack = pack();
        let mesh = piece(&pack, "bree_gate");
        let (_, high) = bounds(mesh);
        // Below its beam nothing stands nearer the middle than its towers,
        // just outside the walls, and the beam is high over a rider's head.
        let nearest = positions(mesh)
            .iter()
            .filter(|p| p[1] < 0.5 * high.y)
            .map(|p| p[0].abs())
            .fold(f32::MAX, f32::min);
        assert!(
            nearest > WALL_DISTANCE && nearest < WALL_DISTANCE + 0.6,
            "{nearest} m"
        );
        let beam = positions(mesh)
            .iter()
            .filter(|p| p[0].abs() < nearest - 0.05)
            .map(|p| p[1])
            .fold(f32::MAX, f32::min);
        assert!(beam > 7.5, "the beam {beam} m up");
    }

    #[test]
    fn the_doors_of_durin_stand_open_with_their_ithildin_on_them() {
        crate::game::register();
        let pack = pack();
        let doors = piece(&pack, "durin_doors");
        let (low, high) = bounds(doors);
        // Grand, their leaves swung open in front of them.
        assert!((high.y - 35.0).abs() < 0.1, "{high}");
        assert!(high.z - low.z > 7.0, "{low} {high}");
        // Under the arch, nothing in the way but at its sides (the feet of
        // the pillars), and the leaves up to the arch.
        let opening = positions(doors)
            .iter()
            .filter(|p| p[1] > 0.2 && p[1] < 25.0)
            .map(|p| p[0].abs())
            .fold(f32::MAX, f32::min);
        assert!(opening > 5.6, "{opening} m");
        // The drawing on the arch and the pillars, over it on the rock
        // behind, and on the leaves, swung forward: from just above the
        // ground to over the doors, wider than the doorway, and out on the
        // leaves.
        let (drawn_low, drawn_high) = bounds(piece(&pack, ITHILDIN));
        assert!(drawn_high.y > high.y, "{drawn_high}");
        assert!(drawn_low.y < 2.0 && drawn_low.z > low.z, "{drawn_low}");
        assert!(drawn_high.x > opening + 2.0 && -drawn_low.x > opening + 2.0);
        assert!(drawn_high.z > high.z - 2.5, "{drawn_high} {high}");
        // Its glow round it, wider.
        let (glow_low, glow_high) = bounds(piece(&pack, GLOW));
        assert!(glow_high.x > drawn_high.x && glow_low.x < drawn_low.x);
        assert!(glow_high.y > drawn_high.y);
    }

    #[test]
    fn the_footpaths_lie_on_the_ground_off_the_roads_and_out_of_the_water() {
        crate::game::register();
        for (circuit, track, terrain) in &in_middle_earth() {
            let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
            assert!(!middle_earth.paths.is_empty(), "{}", circuit.name);
            for path in middle_earth.paths {
                for at in path_samples(path) {
                    let road = track.nearest(at).distance;
                    assert!(
                        road > WALL_DISTANCE + 1.5,
                        "{}: a path at {at}, {road} m from a road",
                        circuit.name
                    );
                    assert!(
                        terrain.height(at) > SEA_LEVEL + 0.3,
                        "{}: a path at {at} in the water",
                        circuit.name
                    );
                }
            }
            // Worn into the ground, its edges under it and its middle over.
            let village = village_of(circuit, track, terrain);
            let mesh = path_mesh(middle_earth.paths, &village).unwrap();
            for p in positions(&mesh) {
                let over = p[1] - village.height(Vec2::new(p[0], p[2]));
                assert!(
                    (-0.31..0.21).contains(&over),
                    "{}: a path {over} m over the ground",
                    circuit.name
                );
            }
        }
    }

    #[test]
    fn props_stand_clear_of_the_roads_on_land_or_on_the_water() {
        crate::game::register();
        let circuits = in_middle_earth();
        assert!(!circuits.is_empty());
        let pack = pack();
        for (circuit, track, terrain) in &circuits {
            let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
            for prop in middle_earth.props {
                let mesh = piece(&pack, name(prop.model));
                let (low, high) = bounds(mesh);
                let reach = prop.scale * (high.x - low.x).max(high.z - low.z) / 2.0;
                let (position, _) = spot(track, prop);
                let road = track.nearest(position).distance;
                let what = format!("{}: {:?} at {position}", circuit.name, prop.model);
                match prop.model {
                    // Over the road.
                    MiddleEarthModel::BreeGate => assert!(road < 1.0, "{what}"),
                    // Over the road, at the mouth of a tunnel, where the
                    // road narrows to go through them.
                    MiddleEarthModel::DurinDoors => {
                        assert!(road < 1.0, "{what}");
                        let along = track.along(&track.nearest(position));
                        let lap = track.lap_length();
                        assert!(circuit.scenery.tunnels.iter().any(|tunnel| {
                            (along - tunnel.from).rem_euclid(lap) < 1.0
                                || (tunnel.from - along).rem_euclid(lap) < 1.0
                        }));
                        let index = track.index_at(along);
                        let opening = positions(mesh)
                            .iter()
                            .filter(|p| p[1] > 0.2 && p[1] < 6.0)
                            .map(|p| p[0].abs())
                            .fold(f32::MAX, f32::min);
                        assert!(
                            track.wall_at(index) < opening,
                            "{what}: walls {} m out, the doors {opening} m",
                            track.wall_at(index)
                        );
                    }
                    // Over a way of the road, which runs through its archway:
                    // nothing of it as high as a rider stands within that
                    // way's walls.
                    MiddleEarthModel::PrancingPony => {
                        let nearest = track.nearest(position);
                        assert!(nearest.distance < 1.0 && nearest.road != 0, "{what}");
                        let way = track.road(nearest.road);
                        let (_, rotation) = spot(track, prop);
                        for p in positions(mesh).iter().filter(|p| p[1] * prop.scale < 3.0) {
                            let at = rotation * (Vec3::from_array(*p) * prop.scale);
                            let at = position + Vec2::new(at.x, at.z);
                            let on = way.nearest_among(at, 0, way.sample_count() - 1);
                            assert!(
                                on.distance > way.wall_at(on.index),
                                "{what}: {} m from its way, its walls {} m",
                                on.distance,
                                way.wall_at(on.index)
                            );
                        }
                    }
                    _ => assert!(road - reach * 0.7 > WALL_DISTANCE, "{what}: {road} m"),
                }
                let wet = terrain.height(position) < SEA_LEVEL;
                match footing(prop.model) {
                    Footing::Afloat => assert!(wet, "{what}: a boat ashore"),
                    Footing::Wading => {
                        // On its rock in the river, a little over the water
                        // or under it.
                        let ground = terrain.height(position);
                        assert!((ground - SEA_LEVEL).abs() < 6.0, "{what}: {ground} m");
                    }
                    Footing::Shore => {
                        let ground = terrain.height(position);
                        assert!((ground - SEA_LEVEL).abs() < 1.5, "{what}: {ground} m");
                    }
                    Footing::Ground | Footing::Bank => assert!(!wet, "{what}: in the water"),
                    Footing::OverRoad => {}
                }
            }
        }
    }

    #[test]
    fn glows_light_rivendell_s_halls_on_their_fronts_and_sunbeams_fall_on_the_landmarks() {
        crate::game::register();
        for (circuit, track, terrain) in &in_middle_earth() {
            let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
            assert!(!middle_earth.glows.is_empty(), "{}", circuit.name);
            for glow in middle_earth.glows {
                // As bright on what it lights as it says, and reaching
                // well past it.
                let light = glow_light(glow);
                let distance = glow.from.distance(glow.to);
                let lux = light.intensity / (4.0 * std::f32::consts::PI * distance * distance);
                assert!((lux / glow.illuminance - 1.0).abs() < 1e-3, "{lux} lx");
                assert!(light.range > 2.0 * distance);
                assert!(!light.shadow_maps_enabled);
            }
            // The halls at the head of Rivendell's valley, which the low sun
            // lights from behind as the riders come down it: each in the
            // full light of a glow, which falls on its front, and in a
            // sunbeam's, down from the sky onto it; and in a sunbeam's, the
            // seat of seeing on Amon Hen, the ruins on Weathertop and the
            // stone trolls.
            let halls = [
                MiddleEarthModel::Gazebo,
                MiddleEarthModel::LastHomelyHouse,
                MiddleEarthModel::ElvenTower,
                MiddleEarthModel::AmonHenSeat,
                MiddleEarthModel::WeathertopRuin,
                MiddleEarthModel::StoneTrolls,
            ];
            let fronts = &halls[..3];
            for prop in middle_earth
                .props
                .iter()
                .filter(|p| halls.contains(&p.model))
            {
                let (position, rotation) = spot(track, prop);
                let at = Vec3::new(position.x, terrain.height(position) + 8.0, position.y);
                let front = rotation * Vec3::Z;
                let on_front = fronts.contains(&prop.model);
                let lit = |glow: &&Glow| {
                    let axis = glow.to - glow.from;
                    axis.angle_between(at - glow.from) < glow.angle * GLOW_CORE
                        && (!on_front || (at - glow.from).dot(front) < 0.0)
                };
                assert!(
                    middle_earth.glows.iter().any(|glow| lit(&glow)),
                    "{}: {:?} in the shade",
                    circuit.name,
                    prop.model
                );
                assert!(
                    middle_earth
                        .glows
                        .iter()
                        .filter(|glow| glow.shaft.is_some())
                        .any(|glow| {
                            let down = glow.from - glow.to;
                            lit(&glow) && down.y > 0.8 * down.length()
                        }),
                    "{}: no sunbeam on {:?}",
                    circuit.name,
                    prop.model
                );
            }
        }
    }

    #[test]
    fn a_sunbeam_s_shaft_fades_out_to_its_edges_and_up_into_the_sky() {
        crate::game::register();
        let glow = Glow {
            from: Vec3::new(0.0, 150.0, 0.0),
            to: Vec3::ZERO,
            illuminance: 6000.0,
            color: Color::WHITE,
            angle: 0.1,
            shaft: None,
        };
        let shaft = Shaft {
            spread: 2.5,
            light: 0.04,
        };
        let mesh = shaft_mesh(&glow, shaft);
        let colors = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Float32x4(colors)) => colors.clone(),
            _ => panic!("no colours"),
        };
        let foot = 150.0 * 0.1f32.tan();
        let mut brightest = 0.0f32;
        let mut widest_at_top = 0.0f32;
        for (p, c) in positions(&mesh).iter().zip(&colors) {
            let (out, up) = (Vec2::new(p[0], p[2]).length(), p[1]);
            // As wide at its foot as the glow's light, spreading wider up to
            // as high as it shows.
            let radius = foot * (1.0 + (shaft.spread - 1.0) * up / SHAFT_LENGTH);
            assert!(out < radius + 1e-3 && (-1e-3..=SHAFT_LENGTH + 1e-3).contains(&up));
            if up > SHAFT_LENGTH - 1e-3 {
                widest_at_top = widest_at_top.max(out);
            }
            // Dark (adding nothing) at its edges, at its top, and at its
            // foot, so as not to veil what it lights.
            if out > radius - 1e-3 || !(1e-3..=SHAFT_LENGTH - 1e-3).contains(&up) {
                assert!(c[0].max(c[1]).max(c[2]) < 1e-6, "{c:?} at {p:?}");
            }
            assert_eq!(c[3], 1.0);
            brightest = brightest.max(c[0]);
        }
        assert!(
            (widest_at_top - shaft.spread * foot).abs() < 1e-2,
            "{widest_at_top}"
        );
        // Brightest down its middle, a little over what it lights, faint
        // even there.
        assert!((brightest - shaft.light).abs() < 1e-4, "{brightest}");
    }

    #[test]
    fn the_arches_of_rock_come_out_of_the_rock_on_the_left_high_over_the_road() {
        crate::game::register();
        let mut arches = 0;
        for (circuit, track, terrain) in &in_middle_earth() {
            let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
            for arch in middle_earth.arches {
                let mesh = rock_arch(track, arch);
                let (foot, across, along) = arch_frame(track, arch);
                // Along the road ahead, and across it to the left.
                let next = track.surface_point(track.index_at(arch.along) + 3, 0.0);
                assert!((next - foot).dot(along) > 0.0);
                let mut crown = f32::MAX;
                for p in positions(&mesh) {
                    assert!(p.iter().all(|v| v.is_finite()), "{p:?}");
                    let point = Vec3::from_array(*p) - foot;
                    let (lateral, up) = (point.dot(across), point.y);
                    // Between the walls, high over the road.
                    if lateral.abs() < motorust_engine::track::WALL_DISTANCE + 0.5 {
                        assert!(up > 7.0, "{}: {up} m up, {lateral} m across", circuit.name);
                    }
                    if lateral.abs() < 2.0 {
                        crown = crown.min(up);
                    }
                }
                // Over the middle of the road, about as high as it says.
                assert!(
                    (crown - arch.height).abs() < 3.0,
                    "{}: its crown {crown} m up",
                    circuit.name
                );
                // Out of the rock on the left, where it ends inside it, and
                // its foot on the right sunk in the ground.
                let at = |t: f32| {
                    let (at, thick) = arch_curve(arch, t);
                    (foot + across * at.x + Vec3::Y * at.y, thick)
                };
                let ground = |p: Vec3| terrain.height(Vec2::new(p.x, p.z));
                let (end, thick) = at(1.0);
                assert!(
                    ground(end) > end.y + thick,
                    "{}: its end {} m up, the rock {} m",
                    circuit.name,
                    end.y,
                    ground(end)
                );
                let (start, _) = at(0.0);
                assert!(ground(start) > start.y);
                // Its outside out: on its crown, up.
                let Some(VertexAttributeValues::Float32x3(normals)) =
                    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!("normals");
                };
                assert!(normals[(ARCH_ALONG / 2) * ARCH_ROUND][1] > 0.5);
                // No tree in it.
                assert!(
                    arch_feet(track, arch)
                        .iter()
                        .all(|(_, reach)| *reach > arch.depth / 2.0)
                );
                arches += 1;
            }
        }
        assert_eq!(arches, 2, "Fellowship Road's two at the pass");
    }

    #[test]
    fn a_sunbeam_s_shaft_shows_coming_up_to_what_it_lights_not_from_afar() {
        crate::game::register();
        let range = fading_out(SHAFT_REACH, SHAFT_FADE, true);
        // Its middle, half way up it, from the road 60 m short of what it
        // lights: whole; from 250 m off, gone.
        let to_middle = |off: f32| Vec2::new(off, SHAFT_LENGTH / 2.0).length();
        assert!(to_middle(60.0) < range.end_margin.start);
        assert!(to_middle(250.0) > range.end_margin.end);
    }

    #[test]
    fn no_tree_stands_in_the_way_of_a_landmark() {
        crate::game::register();
        for (circuit, track, _) in &in_middle_earth() {
            let middle_earth = circuit.scenery.themes.get::<MiddleEarth>().unwrap();
            let (mut holes, mut seen) = (0, 0);
            for prop in middle_earth.props.iter().filter(|p| landmark(p.model)) {
                let (position, _) = spot(track, prop);
                let clear = in_view(track, position);
                // (A hamlet goes on round its hill, out of the riders' way:
                // most of its holes are ahead of them, not all.)
                if footing(prop.model) == Footing::Bank && prop.model != MiddleEarthModel::BagEnd {
                    holes += 1;
                    if clear.is_empty() {
                        continue;
                    }
                    seen += 1;
                }
                // Ground kept clear from past the road's walls up to it,
                // from some way along the road coming at it.
                let near = clear
                    .iter()
                    .map(|&(at, _)| at.distance(position))
                    .fold(f32::MAX, f32::min);
                assert!(near < 2.0 * VIEW_CLEAR + 10.0, "{:?}: {near} m", prop.model);
                let from = clear
                    .iter()
                    .map(|&(at, _)| at.distance(position))
                    .fold(0.0, f32::max);
                assert!(
                    from > 60.0,
                    "{}: {:?} seen from {from} m",
                    circuit.name,
                    prop.model
                );
            }
            assert!(4 * seen >= 3 * holes, "{seen} of {holes} holes ahead");
        }
    }
}
