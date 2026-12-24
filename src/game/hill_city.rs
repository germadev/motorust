//! What stands round Siete Colinas ([`HillCity`]), a road circuit through a
//! sunny, hilly city by a bay: its rows of painted houses with their bay
//! windows, its blocks of flats and its shops, its towers, the streets that
//! cross the lap's, the cable cars that climb beside it, the cars parked
//! along it, the red suspension bridge, the piers with their sheds, the
//! market's stalls, the beds of hydrangeas down the winding street, and its
//! landmarks.
//!
//! Its painted houses, the shops at its corners, its cable cars, the arch
//! over its start, its church, the ferries' terminal, the piers' sheds, the
//! bridge's towers, most of the centre's and all of the market are Meshy's models (the pack [`PACK`]); the rest is built in code, for now:
//! the models to come are listed in `docs/seven-hills-props.md`. A city of
//! thousands of faces, what is built is put in the world as a mesh or two
//! for each square of [`SQUARE`] metres.
//!
//! What moves ([`HillCityPlugin`]): the cable cars, and what floats by the
//! market, on the swell.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"hill_city": (...)`.

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::prop_pack::PropPack;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::road::{GANTRY_BEAM, gantry_image};
use motorust_engine::world::scenery::{Scenery, Side, Span};
use motorust_engine::world::terrain::{SEA_LEVEL, Terrain};
use motorust_engine::world::textures::generate_mipmaps;
use motorust_engine::world::themes::Theme;

/// A hilly city by a bay, round a circuit.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HillCity {
    /// The streets that cross the lap's.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub crossings: &'static [Crossing],
    /// The pavements along the lap.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pavements: &'static [Pavement],
    /// The buildings along it, wall to wall.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub fronts: &'static [Fronts],
    /// The rest of the city, in blocks.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub blocks: &'static [Blocks],
    /// The cable cars beside the lap.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub cable_cars: &'static [CableCars],
    /// The cars parked along it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub parked: &'static [Parked],
    /// Its street lamps, just past its walls.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub lamps: &'static [Parked],
    /// The red suspension bridge that carries it over the water.
    #[serde(default)]
    pub bridge: Option<Suspension>,
    /// The piers' sheds, over the water: how far along the lap each is, to
    /// its left.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub piers: &'static [f32],
    /// The market's stalls.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub stalls: &'static [Parked],
    /// Its sign, at its entrance: how far along the lap, which side, and how
    /// far from its middle (m).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub market_signs: &'static [(f32, Side, f32)],
    /// What floats by the market.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub moored: &'static [Moored],
    /// The ferries, each round and round a long loop of the bay.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub ferries: &'static [Crossover],
    /// The beds of flowers beside the lap.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub flower_beds: &'static [Beds],
    /// Its groves of cypresses.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub cypresses: &'static [Grove],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub landmarks: &'static [Landmark],
}

/// A street that crosses the lap `along` it, square to it: how far it goes
/// to either side (m, from the lap's middle).
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crossing {
    pub along: f32,
    pub left: f32,
    pub right: f32,
}

/// A pavement beside the lap, from the foot of its wall out to `out` metres
/// from its middle.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pavement {
    pub span: Span,
    pub side: Side,
    pub out: f32,
}

/// Buildings side by side along the lap, their fronts to it, `lateral`
/// metres from its middle; none where a street crosses it.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fronts {
    pub span: Span,
    pub side: Side,
    pub lateral: f32,
    pub kind: Front,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum Front {
    /// Narrow painted houses of three floors with bay windows.
    Painted,
    /// Blocks of flats, some with a shop at their foot.
    Flats,
    /// Office buildings and towers.
    Offices,
    /// Villas with tiled roofs among gardens, apart from one another.
    Villas,
}

/// The city away from the lap: a grid of blocks within `half` of `center`
/// (x, z), each as tall as between `tall` (m), the tallest in the middle.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blocks {
    pub center: Vec2,
    pub half: Vec2,
    pub tall: (f32, f32),
    /// How the grid is turned (rad).
    #[serde(default)]
    pub turn: f32,
}

/// A line of cable cars beside the lap, up and down `span`: `cars` of them.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CableCars {
    pub span: Span,
    pub side: Side,
    pub lateral: f32,
    pub cars: u32,
    /// Whether it ends at a turntable, at the far end of its span.
    #[serde(default)]
    pub turntable: bool,
}

/// Things in a row beside the lap, `every` so many metres: of cars and
/// stalls, some left out.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parked {
    pub span: Span,
    pub side: Side,
    pub lateral: f32,
    pub every: f32,
}

/// A ferry's loop: how far it goes to either side of `center`, along where
/// it is turned to (rad) and across; and where in it one starts (0 to 1).
#[derive(Component, Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crossover {
    pub center: Vec2,
    pub reach: Vec2,
    pub turn: f32,
    pub phase: f32,
}

impl Crossover {
    /// Where the ferry is, `now` (s).
    fn at(&self, now: f32) -> Transform {
        // (As long as it is round, near enough.)
        let (a, b) = (self.reach.x, self.reach.y);
        let round = PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt());
        let turn = TAU * (self.phase + now * FERRY_SPEED / round);
        let out = |v: Vec2| Vec2::from_angle(self.turn).rotate(v);
        let at = self.center + out(self.reach * Vec2::from_angle(turn));
        let way = out(self.reach * Vec2::new(-turn.sin(), turn.cos()));
        Transform::from_xyz(at.x, SEA_LEVEL - FERRY_DRAUGHT, at.y)
            .with_rotation(Quat::from_rotation_y(way.x.atan2(way.y)))
    }
}

/// Something afloat beside the lap: `turn` is how it is turned from facing
/// the road (rad).
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moored {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
    pub turn: f32,
    pub kind: Afloat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum Afloat {
    /// A small wooden fishing boat, its bow the way it faces.
    FishingBoat,
    /// Sea lions on their raft.
    SeaLions,
}

impl Afloat {
    /// Its model, how deep it sits in the water, and how far it heaves (m)
    /// and rolls (rad).
    fn floats(self) -> (&'static str, f32, f32, f32) {
        match self {
            Afloat::FishingBoat => ("hc_fishing_boat", 0.95, 0.12, 0.05),
            Afloat::SeaLions => ("hc_sea_lions", 0.7, 0.06, 0.02),
        }
    }
}

/// A grove of wind-bent cypresses: up to `count` within `reach` metres of a
/// point `lateral` metres from the middle of the lap.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grove {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
    pub reach: f32,
    pub count: u32,
}

/// A bed of flowers beside the lap, between two distances from its middle.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beds {
    pub span: Span,
    pub side: Side,
    pub from: f32,
    pub to: f32,
}

/// A suspension bridge: the span of the lap it carries, and where along it
/// its two towers stand, `high` metres over its deck.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suspension {
    pub span: Span,
    pub towers: (f32, f32),
    pub high: f32,
}

/// One of the city's landmarks: where it stands (x, z) and which way its
/// front looks (as a boat's bow).
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Landmark {
    pub kind: Sight,
    pub position: Vec2,
    pub heading: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum Sight {
    /// A white church with two spires.
    Church,
    /// A slender pyramid of a tower.
    Pyramid,
    /// The ferries' long hall by the water, and its clock tower.
    FerryHall,
    /// A round white tower on a hilltop, to look out from.
    Lookout,
    /// A great dome on columns, in the park.
    Rotunda,
    /// A baseball ground: a horseshoe of stands under its floodlights.
    Ballpark,
    /// The old fortress on its island, and its lighthouse.
    Fortress,
}

impl Sight {
    /// How much ground it takes round its middle (m).
    fn reach(self) -> f32 {
        match self {
            Sight::Church => 20.0,
            Sight::Pyramid => 25.0,
            Sight::FerryHall => 34.0,
            Sight::Lookout => 9.0,
            Sight::Rotunda => 17.0,
            Sight::Ballpark => 72.0,
            Sight::Fortress => 82.0,
        }
    }
}

/// The folder of its models (`assets/models/hill_city/`, prepared by
/// `tools/import_hill_city.py`).
const PACK: &str = "hill_city";

/// A building of the pack's: it stands with the wall of its front at its
/// frame's z = 0, its sides as far to either side of its middle.
struct Model {
    name: &'static str,
    /// How many coats of paint it comes in, a piece for each.
    coats: u32,
    /// How wide it is, wall to wall, and how far back it goes (m).
    wide: f32,
    deep: f32,
}

/// The painted houses.
const HOUSES: [Model; 3] = [
    Model {
        name: "hc_victorian_a",
        coats: 3,
        wide: 6.4,
        deep: 8.0,
    },
    Model {
        name: "hc_victorian_b",
        coats: 3,
        wide: 6.0,
        deep: 7.2,
    },
    Model {
        name: "hc_victorian_c",
        coats: 3,
        wide: 5.8,
        deep: 6.1,
    },
];
/// The shop at a corner: its second good side is its +X one, or its -X one
/// if it is mirrored.
const SHOP: Model = Model {
    name: "hc_corner_shop",
    coats: 2,
    wide: 7.6,
    deep: 11.3,
};
/// The house of the winding street, with its stairs up its +X side, or its
/// -X one if it is mirrored.
const GARDEN_HOUSE: Model = Model {
    name: "hc_garden_house",
    coats: 3,
    wide: 8.6,
    deep: 8.9,
};
/// A bed of hydrangeas before its hedge, how long and how deep it is (m),
/// and how high over the street its two terraces are.
const FLOWER_BED: (&str, Vec2) = ("hc_flower_bed", Vec2::new(6.0, 1.3));
const TERRACES: [f32; 2] = [0.4, 1.15];
/// The park's rotunda, and how high its steps are (m).
const PAVILION: &str = "hc_park_pavilion";
const PAVILION_STEPS: f32 = 0.8;
/// A cypress bent by the wind of the bay, which way it is blown, and how
/// far apart they grow at least (m).
const CYPRESS: &str = "hc_cypress";
const BLOWN: f32 = 0.7;
const CYPRESS_APART: f32 = 6.5;
/// The parked cars, a saloon and a van, and in how many colours each; and
/// how many of them are vans.
const PARKED: [(&str, u32); 2] = [("hc_parked_car_a", 5), ("hc_parked_car_b", 3)];
const VANS: f32 = 0.25;
/// A street lamp with three globes.
const LAMP: &str = "hc_street_lamp";
const CABLE_CAR: &str = "hc_cable_car";
/// The turntable with its shelter: how far its deck is over its foot and
/// its middle from the model's, how far round it goes (m), and how far it
/// is turned from facing the road for a car to come on between its
/// railings, the shelter on the far side.
const TURNTABLE: &str = "hc_tram_shelter";
const TURNTABLE_DECK: f32 = 0.32;
const TURNTABLE_OFF: f32 = 0.74;
const TURNTABLE_OUT: f32 = 3.8;
const TURNTABLE_TURN: f32 = -0.908;
/// The arch over the start: drawn wherever the circuit has a gantry the
/// engine is told not to draw. The blank panel on either side of its beam,
/// for its sign: how wide and how high it is, how high up its middle and how
/// far from the arch's (m).
const START_ARCH: &str = "hc_start_arch";
const PANEL: Vec2 = Vec2::new(19.4, 1.2);
const PANEL_AT: Vec2 = Vec2::new(9.05, 0.53);
/// How far its legs stand from the middle of the road (m).
const ARCH_LEGS: f32 = 12.2;
const CHURCH: &str = "hc_church";
const FERRY_HALL: &str = "hc_ferry_tower";
const PYRAMID: &str = "hc_tower_pyramid";
/// The fortress on its island, and how much of its rock is under the water
/// (m).
const ISLAND: &str = "hc_island_prison";
const ISLAND_SUNK: f32 = 2.5;
/// The ferry, how deep it sits in the water (m) and how fast it goes (m/s).
const FERRY: &str = "hc_ferry";
const FERRY_DRAUGHT: f32 = 1.6;
const FERRY_SPEED: f32 = 6.5;
/// The market's stalls, in which coats they come (one's as many times as it
/// is seen), and its sign: how high the middle of its face is, and how far
/// before its post (m).
const STALL: &str = "hc_market_stall";
const STALL_COATS: [u32; 4] = [0, 0, 1, 2];
const MARKET_SIGN: &str = "hc_market_sign";
const SIGN_FACE: (f32, f32) = (4.56, 0.2);
/// The piers' shed: how long it is, and how far from the pier's end (m).
const PIER_SHED: &str = "hc_pier_shed";
const SHED_LONG: f32 = 66.0;
const SHED_BACK: f32 = 3.0;
/// The towers of the centre, one of the thirties and one of glass (in two
/// coats): how wide, how high and how deep each is as made (m).
const OLD_TOWER: (&str, Vec3) = ("hc_tower_a", Vec3::new(30.0, 110.0, 27.0));
const GLASS_TOWER: (&str, Vec3) = ("hc_tower_b", Vec3::new(30.0, 64.0, 30.0));
/// From how high up an office building is one of either, and how many of
/// those are.
const GLASS_FROM: f32 = 44.0;
const OLD_FROM: f32 = 76.0;
const MODELLED: f32 = 0.75;
/// A tower of the red bridge, across the road: how high its legs are under
/// their spikes, where the cables come to (m).
const BRIDGE_TOWER: &str = "hc_bridge_tower";
const BRIDGE_SHOULDER: f32 = 84.5;
/// How much wider than its place each building is, for no gap to show
/// between two.
const OVERLAP: f32 = 1.015;

/// How big the squares are that the city is put in the world in (m).
const SQUARE: f32 = 190.0;
/// How wide a street that crosses the lap's is, its pavements in it, and how
/// much room it leaves between the buildings either side (m, from its
/// middle).
const STREET: f32 = 15.0;
const STREET_ROOM: f32 = 9.5;
/// How high over the ground a street and a pavement lie (m).
const LAID: f32 = 0.14;
/// How far from the lap's walls the city's blocks keep (m): past what is
/// along it.
const BLOCKS_CLEAR: f32 = 27.0;

const ASPHALT: Color = Color::srgb(0.3, 0.3, 0.31);
const PAVING: Color = Color::srgb(0.66, 0.65, 0.62);
const TRIM: Color = Color::srgb(0.93, 0.92, 0.88);
const STEEL: Color = Color::srgb(0.33, 0.34, 0.36);
/// The bridge's red, sun-faded: more orange than red.
const BRIDGE_RED: Color = Color::srgb(0.6, 0.17, 0.075);
const CONCRETE: Color = Color::srgb(0.72, 0.71, 0.68);
/// What shows of a house's foundation down the hill.
const FOUNDATION: Color = Color::srgb(0.6, 0.57, 0.53);
const TILES: Color = Color::srgb(0.6, 0.33, 0.23);
/// The painted houses' walls: pastels, faded by the sun.
const PAINTS: [Color; 9] = [
    Color::srgb(0.66, 0.74, 0.79),
    Color::srgb(0.71, 0.76, 0.67),
    Color::srgb(0.87, 0.82, 0.69),
    Color::srgb(0.82, 0.69, 0.64),
    Color::srgb(0.82, 0.71, 0.49),
    Color::srgb(0.74, 0.7, 0.77),
    Color::srgb(0.56, 0.68, 0.68),
    Color::srgb(0.9, 0.88, 0.83),
    Color::srgb(0.74, 0.52, 0.45),
];
/// The flats' and the blocks' walls.
const WALLS: [Color; 7] = [
    Color::srgb(0.86, 0.82, 0.74),
    Color::srgb(0.9, 0.89, 0.85),
    Color::srgb(0.76, 0.6, 0.5),
    Color::srgb(0.8, 0.76, 0.7),
    Color::srgb(0.72, 0.74, 0.74),
    Color::srgb(0.84, 0.74, 0.6),
    Color::srgb(0.62, 0.43, 0.36),
];
/// The offices' stone, concrete and glass.
const OFFICES: [Color; 5] = [
    Color::srgb(0.84, 0.82, 0.77),
    Color::srgb(0.7, 0.72, 0.74),
    Color::srgb(0.78, 0.71, 0.62),
    Color::srgb(0.58, 0.62, 0.66),
    Color::srgb(0.9, 0.89, 0.86),
];

fn pick<const N: usize>(from: &[Color; N], random: f32) -> Color {
    from[((random * N as f32) as usize).min(N - 1)]
}

/// What a wall is drawn with: plain, or with a texture of windows on it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Wall {
    Plain,
    /// Sash windows in white frames, [`Self::tile`] metres to a repetition.
    Flats,
    /// Bands of glass.
    Offices,
}

impl Wall {
    /// How much wall each repetition of its texture covers (m).
    fn tile(self) -> Vec2 {
        match self {
            Wall::Plain => Vec2::ONE,
            Wall::Flats => Vec2::new(6.6, 6.4),
            Wall::Offices => Vec2::new(7.2, 7.4),
        }
    }
}

/// The city as it is built: a mesh for each kind of wall in each square.
#[derive(Default)]
struct City {
    squares: BTreeMap<(i32, i32, Wall), MeshBuilder>,
    taken: Vec<Footprint>,
    /// Where no tree is to grow besides: in front of the doors.
    clear: Vec<Footprint>,
    /// The models that stand in it: each one's piece of the pack, and where.
    models: Vec<(String, Transform)>,
}

impl City {
    fn mesh(&mut self, at: Vec3, wall: Wall) -> &mut MeshBuilder {
        let square = (at.xz() / SQUARE).floor();
        self.squares
            .entry((square.x as i32, square.y as i32, wall))
            .or_default()
    }

    /// Something to be built in the frame `at`, +Z its front.
    fn site(&mut self, at: Transform) -> Site<'_> {
        Site { city: self, at }
    }
}

/// A place of the city's something is built at, in its own frame: +Z is
/// where it looks, +Y up.
struct Site<'a> {
    city: &'a mut City,
    at: Transform,
}

impl Site<'_> {
    fn quad(&mut self, corners: [Vec3; 4], facing: Vec3, color: Color) {
        self.tiled(corners, facing, color, Wall::Plain);
    }

    /// A quad of `wall`, its texture laid along it and up it.
    fn tiled(&mut self, corners: [Vec3; 4], facing: Vec3, color: Color, wall: Wall) {
        let tile = wall.tile();
        let across = Vec3::Y.cross(facing).normalize_or(Vec3::X);
        let at = self.at;
        let corners = corners.map(|p| {
            let uv = Vec2::new(p.dot(across), -p.y) / tile;
            (at * p, uv)
        });
        let facing = at.rotation * facing;
        self.city
            .mesh(at.translation, wall)
            .quad(corners, facing, color);
    }

    /// A box from `low` to `high`, its sides of `wall`, its roof plain; open
    /// at its foot.
    fn block(&mut self, low: Vec3, high: Vec3, color: Color, wall: Wall) {
        let p = |x: bool, y: bool, z: bool| {
            Vec3::new(
                if x { high.x } else { low.x },
                if y { high.y } else { low.y },
                if z { high.z } else { low.z },
            )
        };
        let side = |a: (bool, bool), b: (bool, bool)| {
            [
                p(a.0, false, a.1),
                p(b.0, false, b.1),
                p(b.0, true, b.1),
                p(a.0, true, a.1),
            ]
        };
        self.tiled(side((false, true), (true, true)), Vec3::Z, color, wall);
        self.tiled(
            side((false, false), (true, false)),
            Vec3::NEG_Z,
            color,
            wall,
        );
        self.tiled(side((true, false), (true, true)), Vec3::X, color, wall);
        self.tiled(
            side((false, false), (false, true)),
            Vec3::NEG_X,
            color,
            wall,
        );
        let roof = match wall {
            Wall::Plain => color,
            _ => color.mix(&Color::srgb(0.5, 0.49, 0.47), 0.6),
        };
        self.quad(
            [
                p(false, true, false),
                p(true, true, false),
                p(true, true, true),
                p(false, true, true),
            ],
            Vec3::Y,
            roof,
        );
    }

    fn plain(&mut self, low: Vec3, high: Vec3, color: Color) {
        self.block(low, high, color, Wall::Plain);
    }

    /// A box closed at its foot too, for what is seen from under.
    fn floating(&mut self, low: Vec3, high: Vec3, color: Color) {
        self.plain(low, high, color);
        self.quad(
            [
                low,
                Vec3::new(high.x, low.y, low.z),
                Vec3::new(high.x, low.y, high.z),
                Vec3::new(low.x, low.y, high.z),
            ],
            Vec3::NEG_Y,
            color,
        );
    }

    /// A window in the plane that faces `facing` at `middle`, `size` across
    /// and up, in a white frame: its glass darker at its foot, the sky in it
    /// at its top.
    fn window(&mut self, middle: Vec3, size: Vec2, facing: Vec3) {
        let across = Vec3::Y.cross(facing).normalize_or(Vec3::X);
        let corners = |grown: f32, out: f32| {
            let (w, h) = (
                across * (size.x / 2.0 + grown),
                Vec3::Y * (size.y / 2.0 + grown),
            );
            let middle = middle + facing * out;
            [
                middle - w - h,
                middle + w - h,
                middle + w + h,
                middle - w + h,
            ]
        };
        self.quad(corners(0.14, 0.03), facing, TRIM);
        let (dark, sky) = (Color::srgb(0.17, 0.21, 0.25), Color::srgb(0.42, 0.5, 0.56));
        let at = self.at;
        let [a, b, c, d] = corners(0.0, 0.06).map(|p| at * p);
        self.city.mesh(at.translation, Wall::Plain).shaded_quad(
            [
                (a, Vec2::ZERO, dark),
                (b, Vec2::X, dark),
                (c, Vec2::ONE, sky),
                (d, Vec2::Y, sky),
            ],
            at.rotation * facing,
        );
    }

    /// A prism or a cone of `sides` sides standing at `foot`: how far out it
    /// goes at its foot and at its top, and how high it is.
    fn round(&mut self, foot: Vec3, out: (f32, f32), high: f32, sides: u32, color: Color) {
        let ring = |k: u32, out: f32| {
            let turn = TAU * (k as f32 + 0.5) / sides as f32;
            out * Vec3::new(turn.sin(), 0.0, turn.cos())
        };
        let up = Vec3::Y * high;
        for k in 0..sides {
            let (a, b) = (ring(k, 1.0), ring(k + 1, 1.0));
            let facing = (a + b).normalize() * high + Vec3::Y * (out.0 - out.1);
            self.quad(
                [
                    foot + a * out.0,
                    foot + b * out.0,
                    foot + b * out.1 + up,
                    foot + a * out.1 + up,
                ],
                facing.normalize(),
                color,
            );
            if out.1 > 0.05 {
                let top = foot + up;
                self.quad([top, top + a * out.1, top + b * out.1, top], Vec3::Y, color);
            }
        }
    }

    /// A roof of two slopes over the box from `low` to `high` (at its
    /// eaves), its ridge `rise` higher, along z, its gables of `wall`.
    fn gable(&mut self, low: Vec3, high: Vec3, rise: f32, roof: Color, wall: Color) {
        let ridge = Vec3::new((low.x + high.x) / 2.0, high.y + rise, 0.0);
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        for (x, side) in [(low.x, -1.0), (high.x, 1.0)] {
            self.quad(
                [
                    at(x, high.y, low.z),
                    at(x, high.y, high.z),
                    at(ridge.x, ridge.y, high.z),
                    at(ridge.x, ridge.y, low.z),
                ],
                Vec3::new(side * rise, (high.x - low.x) / 2.0, 0.0).normalize(),
                roof,
            );
        }
        for (z, facing) in [(low.z, Vec3::NEG_Z), (high.z, Vec3::Z)] {
            let tip = at(ridge.x, ridge.y, z);
            self.quad(
                [at(low.x, high.y, z), at(high.x, high.y, z), tip, tip],
                facing,
                wall,
            );
        }
    }

    fn beam(&mut self, a: Vec3, b: Vec3, wide: f32, high: f32, color: Color) {
        let at = self.at;
        self.city
            .mesh(at.translation, Wall::Plain)
            .beam(at * a, at * b, wide, high, color);
    }
}

/// How high the street is `lateral` metres to `side` (1 to the left) of the
/// lap's middle at point `index`: banked as the road out past its walls, and
/// level from there on.
fn street(track: &Track, index: usize, side: f32, lateral: f32) -> f32 {
    track.surface_point(index, side * lateral.min(13.0)).y
}

/// The frame of something beside the lap at `along`, `lateral` metres to
/// `side` of its middle, that looks at it: on the street's height there.
fn beside(track: &Track, along: f32, side: Side, lateral: f32) -> Transform {
    // (Between the track's points, not on the nearest: what stands wall to
    // wall would leave gaps.)
    let into = along.rem_euclid(track.lap_length()) / track.step_length();
    let (index, share) = (into as usize, into.fract());
    let next = track.index_at((index + 1) as f32 * track.step_length());
    let index = track.index_at(index as f32 * track.step_length());
    let at = |lateral: f32| {
        track
            .offset_point(index, side.sign() * lateral)
            .lerp(track.offset_point(next, side.sign() * lateral), share)
    };
    let height = |index: usize| street(track, index, side.sign(), lateral);
    let out = at(lateral);
    let to_road = (at(0.0) - out).normalize_or(Vec2::Y);
    Transform::from_xyz(out.x, height(index).lerp(height(next), share), out.y)
        .with_rotation(Quat::from_rotation_y(to_road.x.atan2(to_road.y)))
}

/// The points of a span of the lap, one every `every` metres or so, from
/// its start to its end.
fn along_span(track: &Track, span: Span, every: f32) -> Vec<f32> {
    let lap = track.lap_length();
    let length = span.length(lap);
    let count = (length / every).round().max(1.0) as usize;
    (0..=count)
        .map(|k| (span.from + length * k as f32 / count as f32).rem_euclid(lap))
        .collect()
}

/// How far `along` is from the nearest of the lap's crossings (m).
fn from_crossing(crossings: &[Crossing], along: f32, lap: f32) -> f32 {
    crossings
        .iter()
        .map(|crossing| {
            let apart = (crossing.along - along).rem_euclid(lap);
            apart.min(lap - apart)
        })
        .fold(f32::MAX, f32::min)
}

/// The middle of each crossing street: its two ends (x, z).
fn streets(track: &Track, crossings: &[Crossing]) -> Vec<(Vec2, Vec2)> {
    crossings
        .iter()
        .map(|crossing| {
            let index = track.index_at(crossing.along);
            (
                track.offset_point(index, crossing.left),
                track.offset_point(index, -crossing.right),
            )
        })
        .collect()
}

/// How far `point` is from the segment between `ends` (m).
fn from_segment(point: Vec2, ends: (Vec2, Vec2)) -> f32 {
    let along = ends.1 - ends.0;
    let t = ((point - ends.0).dot(along) / along.length_squared()).clamp(0.0, 1.0);
    point.distance(ends.0 + along * t)
}

/// A strip laid on the ground or over it along `points`, each its two edges.
fn strip(city: &mut City, edges: &[(Vec3, Vec3)], color: Color) {
    for pair in edges.windows(2) {
        let ((a, b), (c, d)) = (pair[0], pair[1]);
        let mut site = city.site(Transform::from_translation(a.with_y(0.0)));
        let own = |p: Vec3| p - a.with_y(0.0);
        site.quad([own(a), own(b), own(d), own(c)], Vec3::Y, color);
    }
}

/// The outer edge of a strip, `down` metres: a kerb, or the side of a deck.
fn skirt(city: &mut City, edge: &[Vec3], out: impl Fn(usize) -> Vec3, down: f32, color: Color) {
    for (k, pair) in edge.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let from = a.with_y(0.0);
        let mut site = city.site(Transform::from_translation(from));
        let low = Vec3::Y * down;
        site.quad(
            [a - from - low, b - from - low, b - from, a - from],
            out(k),
            color,
        );
    }
}

fn build_pavement(city: &mut City, track: &Track, terrain: &Terrain, pavement: &Pavement) {
    let sign = pavement.side.sign();
    // From its wall's foot to its edge, over what ground there is.
    let across = [track.wall() + 0.35, 12.5, 15.5, pavement.out];
    let rows: Vec<[Vec3; 4]> = along_span(track, pavement.span, 4.0)
        .into_iter()
        .map(|along| {
            let index = track.index_at(along);
            across.map(|lateral| {
                let point = track.offset_point(index, sign * lateral);
                let height = street(track, index, sign, lateral).max(terrain.height(point));
                Vec3::new(point.x, height + LAID, point.y)
            })
        })
        .collect();
    for k in 0..3 {
        let edges: Vec<(Vec3, Vec3)> = rows.iter().map(|row| (row[k], row[k + 1])).collect();
        strip(city, &edges, PAVING);
    }
    let outer: Vec<Vec3> = rows.iter().map(|row| row[3]).collect();
    let ways: Vec<Vec3> = rows.iter().map(|row| row[3] - row[0]).collect();
    skirt(
        city,
        &outer,
        |k| ways[k],
        3.0,
        PAVING.mix(&Color::BLACK, 0.2),
    );
}

/// A street that crosses the lap's: its asphalt over the ground from the
/// lap's walls out, between its pavements.
fn build_crossing(city: &mut City, track: &Track, terrain: &Terrain, crossing: &Crossing) {
    let index = track.index_at(crossing.along);
    let road = track.surface_point(index, 0.0).y;
    let ahead = (track.offset_point(index + 1, 0.0) - track.offset_point(index, 0.0)).normalize();
    for (sign, far) in [(1.0, crossing.left), (-1.0, crossing.right)] {
        let from = track.wall() + 0.35;
        let count = ((far - from) / 5.0).max(1.0) as u32;
        let mut rows = Vec::new();
        for k in 0..=count {
            let out = from + (far - from) * k as f32 / count as f32;
            let middle = track.offset_point(index, sign * out);
            let ground = [-1.0, -0.5, 0.0, 0.5, 1.0]
                .map(|across| terrain.height(middle + ahead * across * STREET / 2.0))
                .into_iter()
                .fold(f32::MIN, f32::max);
            // (Level with the lap where it meets it.)
            let near = ((out - from) / 14.0).clamp(0.0, 1.0);
            rows.push((middle, (road - 0.05).lerp(ground, near) + LAID));
        }
        let edges = |a: f32, b: f32, up: f32| -> Vec<(Vec3, Vec3)> {
            rows.iter()
                .map(|&(middle, height)| {
                    let at = |across: f32| {
                        let point = middle + ahead * across;
                        Vec3::new(point.x, height + up, point.y)
                    };
                    (at(a), at(b))
                })
                .collect()
        };
        let half = STREET / 2.0;
        let kerb = half - 2.6;
        strip(city, &edges(-kerb, kerb, 0.0), ASPHALT);
        strip(city, &edges(-half, -kerb, 0.12), PAVING);
        strip(city, &edges(kerb, half, 0.12), PAVING);
        strip(
            city,
            &edges(-0.08, 0.08, 0.03),
            Color::srgb(0.75, 0.62, 0.28),
        );
        for side in [-1.0, 1.0] {
            let edge: Vec<Vec3> = edges(side * half, 0.0, 0.12)
                .iter()
                .map(|edge| edge.0)
                .collect();
            let out = Vec3::new(ahead.x, 0.0, ahead.y) * side;
            skirt(city, &edge, |_| out, 2.5, PAVING.mix(&Color::BLACK, 0.2));
        }
    }
}

/// How low the ground is under a building standing at `at`, `wide` across
/// and `deep` back from its front (m, over its frame).
fn ground_under(terrain: &Terrain, at: &Transform, wide: f32, deep: f32) -> f32 {
    [(-0.5, 0.0), (0.5, 0.0), (-0.5, -1.0), (0.5, -1.0)]
        .map(|(x, z)| {
            let corner = *at * Vec3::new(x * wide, 0.0, z * deep);
            terrain.height(corner.xz()) - at.translation.y
        })
        .into_iter()
        .fold(0.0, f32::min)
        - 0.8
}

/// A block of flats, `wide` across and `high` up, a shop at its foot if it
/// has one.
fn flats(site: &mut Site, wide: f32, foot: f32, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(41) + k);
    let paint = pick(&WALLS, r(1));
    let storeys = 4 + (r(2) * 3.0) as u32;
    let high = 4.2 + storeys as f32 * 3.2;
    let half = wide / 2.0;
    let deep = 14.0;
    site.block(
        Vec3::new(-half, 4.2, -deep),
        Vec3::new(half, high, 0.0),
        paint,
        Wall::Flats,
    );
    let base = paint.mix(&Color::srgb(0.45, 0.42, 0.4), 0.45);
    site.plain(
        Vec3::new(-half, foot, -deep),
        Vec3::new(half, 4.2, 0.12),
        base,
    );
    site.floating(
        Vec3::new(-half - 0.1, high - 0.2, -deep),
        Vec3::new(half + 0.1, high + 0.7, 0.55),
        TRIM.mix(&paint, 0.4),
    );
    // Shop windows, and an awning in stripes over them.
    let bays = (wide / 4.5).floor().max(1.0) as u32;
    let step = wide / bays as f32;
    let awning = [
        Color::srgb(0.5, 0.2, 0.17),
        Color::srgb(0.22, 0.36, 0.33),
        Color::srgb(0.25, 0.32, 0.45),
        Color::srgb(0.66, 0.5, 0.25),
    ];
    let awning = pick(&awning, r(3));
    for k in 0..bays {
        let x = -half + (k as f32 + 0.5) * step;
        site.window(
            Vec3::new(x, 1.75, 0.12),
            Vec2::new(step * 0.76, 2.5),
            Vec3::Z,
        );
        if r(10 + k) < 0.75 {
            let stripes = 6;
            for stripe in 0..stripes {
                let at = |s: f32| x + step * 0.44 * (2.0 * s / stripes as f32 - 1.0);
                let (a, b) = (at(stripe as f32), at(stripe as f32 + 1.0));
                let color = if stripe % 2 == 0 { awning } else { TRIM };
                site.quad(
                    [
                        Vec3::new(a, 3.7, 0.15),
                        Vec3::new(b, 3.7, 0.15),
                        Vec3::new(b, 3.0, 1.7),
                        Vec3::new(a, 3.0, 1.7),
                    ],
                    Vec3::new(0.0, 1.0, 0.4),
                    color,
                );
            }
        }
    }
    // A water tank on some of the roofs.
    if r(4) < 0.35 {
        let foot = Vec3::new(half * 0.3, high + 1.6, -deep * 0.6);
        site.round(foot, (1.5, 1.5), 2.6, 8, Color::srgb(0.45, 0.36, 0.29));
        site.round(
            foot + Vec3::Y * 2.6,
            (1.7, 0.0),
            1.1,
            8,
            Color::srgb(0.35, 0.34, 0.33),
        );
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let leg = foot + Vec3::new(x, -2.0, z);
            site.beam(leg, leg + Vec3::Y * 2.0, 0.2, 0.2, STEEL);
        }
    }
}

/// An office building or a tower, `wide` across, `deep` back and `high` up,
/// stepped back towards its top if it is tall.
fn offices(site: &mut Site, wide: f32, deep: f32, foot: f32, high: f32, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(43) + k);
    let paint = pick(&OFFICES, r(1));
    let half = wide / 2.0;
    if high > GLASS_FROM && r(9) < MODELLED {
        let (name, size) = if high > OLD_FROM {
            (OLD_TOWER.0.to_string(), OLD_TOWER.1)
        } else {
            let coat = (r(10) < 0.5) as u32;
            (format!("{}_{coat}", GLASS_TOWER.0), GLASS_TOWER.1)
        };
        let at = site.at
            * Transform::from_xyz(0.0, 0.0, -deep / 2.0)
                .with_scale(Vec3::new(wide, high, deep) / size);
        site.city.models.push((name, at));
        site.plain(
            Vec3::new(-half + 0.2, foot, -deep + 0.2),
            Vec3::new(half - 0.2, 0.02, -0.2),
            FOUNDATION,
        );
        return;
    }
    let stone = paint.mix(&Color::srgb(0.5, 0.49, 0.47), 0.4);
    site.plain(
        Vec3::new(-half - 0.3, foot, -deep - 0.3),
        Vec3::new(half + 0.3, 5.0, 0.3),
        stone,
    );
    for k in 0..(wide / 5.0) as u32 {
        let x = -half + 2.5 + 5.0 * k as f32;
        site.window(Vec3::new(x, 2.3, 0.3), Vec2::new(3.8, 3.4), Vec3::Z);
    }
    let steps = if high > 55.0 { 3 } else { 1 };
    let (mut low, mut inset) = (5.0, 0.0);
    for step in 0..steps {
        let share = [0.55, 0.85, 1.0][step];
        let top = if steps == 1 { high } else { high * share };
        site.block(
            Vec3::new(-half + inset, low, -deep + inset),
            Vec3::new(half - inset, top, -inset),
            paint,
            Wall::Offices,
        );
        // A parapet round its roof.
        site.plain(
            Vec3::new(-half + inset - 0.25, top, -deep + inset - 0.25),
            Vec3::new(half - inset + 0.25, top + 1.0, -inset + 0.25),
            stone,
        );
        low = top;
        inset += wide.min(deep) * (0.08 + 0.06 * r(5 + step as u32));
    }
    // What stands on it: its plant, or a mast.
    if high > 80.0 && r(8) < 0.6 {
        site.round(
            Vec3::new(0.0, high + 1.0, -deep / 2.0),
            (0.7, 0.15),
            high * 0.16,
            6,
            STEEL,
        );
    } else {
        site.plain(
            Vec3::new(-half * 0.3, high, -deep * 0.65),
            Vec3::new(half * 0.35, high + 3.2, -deep * 0.35),
            stone,
        );
    }
}

/// A building of a row: where it stands, how wide it is, its number, and
/// what it is.
struct Plot {
    at: Transform,
    wide: f32,
    n: u32,
    built: Built,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Built {
    /// Built in code, of the row's kind.
    Row,
    /// One of the painted [`HOUSES`].
    House(usize),
    /// The [`SHOP`] at a corner, `mirrored` or not.
    Shop { mirrored: bool },
}

/// The stretches of a row between the streets that cross it: how far into
/// its span each starts, how long it is, and whether a street is at its
/// start and at its end.
fn stretches(crossings: &[Crossing], span: Span, lap: f32) -> Vec<(f32, f32, [bool; 2])> {
    let length = span.length(lap);
    let mut streets: Vec<f32> = crossings
        .iter()
        // (One just before its start is a little less than none into it.)
        .map(|crossing| (crossing.along - span.from + STREET_ROOM).rem_euclid(lap) - STREET_ROOM)
        .filter(|into| *into < length + STREET_ROOM)
        .collect();
    streets.sort_by(f32::total_cmp);
    let (mut from, mut corner) = (0.0, false);
    let mut stretches = Vec::new();
    for into in streets {
        if into - STREET_ROOM > from {
            stretches.push((from, into - STREET_ROOM - from, [corner, true]));
        }
        (from, corner) = ((into + STREET_ROOM).max(0.0), true);
    }
    if from < length {
        stretches.push((from, length - from, [corner, false]));
    }
    stretches
}

/// What stands along a stretch of a row `long` metres long, a street at its
/// `corners` or not: how wide each building is, its number and what it is;
/// wall to wall, as wide as it takes for them to fill it. `n`, the last
/// number given.
fn filled(kind: Front, long: f32, corners: [bool; 2], n: &mut u32) -> Vec<(f32, u32, Built)> {
    // (A shop at each corner; which way it looks, its place says.)
    let shop = Built::Shop { mirrored: false };
    let shops = corners.map(|corner| corner && long > 3.0 * SHOP.wide);
    let room = long - SHOP.wide * shops.iter().filter(|&&shop| shop).count() as f32;
    let mut row = Vec::new();
    let mut sum = 0.0;
    let mut house = *n as usize % HOUSES.len();
    loop {
        *n += 1;
        let random = random01(n.wrapping_mul(29));
        let (wide, built) = if kind == Front::Painted {
            // (Never two alike side by side.)
            house = (house + 1 + (random < 0.45) as usize) % HOUSES.len();
            (HOUSES[house].wide, Built::House(house))
        } else {
            (13.0 + 7.0 * random, Built::Row)
        };
        if sum + wide / 2.0 > room {
            break;
        }
        sum += wide;
        row.push((wide, *n, built));
    }
    for (wide, _, _) in &mut row {
        *wide *= room / sum;
    }
    if shops[0] {
        *n += 1;
        row.insert(0, (SHOP.wide, *n, shop));
    }
    if shops[1] {
        *n += 1;
        row.push((SHOP.wide, *n, shop));
    }
    row
}

/// Where the buildings of a row stand.
fn plots(track: &Track, terrain: &Terrain, crossings: &[Crossing], fronts: &Fronts) -> Vec<Plot> {
    let lap = track.lap_length();
    let mut n = fronts.span.from as u32 * 7 + (fronts.side.sign() > 0.0) as u32 * 5003;
    // Each one's middle, how far into the span.
    let mut row: Vec<(f32, f32, u32, Built)> = Vec::new();
    match fronts.kind {
        Front::Painted | Front::Flats => {
            for (from, long, corners) in stretches(crossings, fronts.span, lap) {
                let mut into = from;
                let count = row.len();
                for (wide, n, built) in filled(fronts.kind, long, corners, &mut n) {
                    let built = match built {
                        // Its good side to the street: the one before it, or
                        // the one after.
                        Built::Shop { .. } => {
                            let after = row.len() > count;
                            let left = fronts.side.sign() > 0.0;
                            Built::Shop {
                                mirrored: after != left,
                            }
                        }
                        built => built,
                    };
                    row.push((into + wide / 2.0, wide, n, built));
                    into += wide;
                }
            }
        }
        Front::Offices | Front::Villas => {
            let (least, most, gap) = match fronts.kind {
                Front::Offices => (24.0, 32.0, 3.0),
                _ => (8.4, 9.8, 9.0),
            };
            let mut into = 0.0;
            loop {
                n += 1;
                let wide = least + (most - least) * random01(n.wrapping_mul(29));
                if into + wide > fronts.span.length(lap) {
                    break;
                }
                let along = (fronts.span.from + into + wide / 2.0).rem_euclid(lap);
                if from_crossing(crossings, along, lap) - wide / 2.0 < STREET_ROOM {
                    into += 1.5;
                    continue;
                }
                row.push((into + wide / 2.0, wide, n, Built::Row));
                into += wide + gap;
            }
        }
    }
    let mut stood = Vec::new();
    for (into, wide, n, built) in row {
        let along = (fronts.span.from + into).rem_euclid(lap);
        let mut at = beside(track, along, fronts.side, fronts.lateral);
        // Among gardens, on the ground there is.
        if fronts.kind == Front::Villas {
            at.translation.y = [-0.45, 0.0, 0.45]
                .map(|x| terrain.height((at * Vec3::new(x * wide, 0.0, 0.0)).xz()))
                .into_iter()
                .fold(f32::MIN, f32::max);
        }
        // Not where the road, or another stretch of it, comes round behind.
        let deep = depth(fronts.kind, built);
        let clear = [(-0.5, 0.0), (0.5, 0.0), (-0.5, -1.0), (0.5, -1.0)]
            .iter()
            .all(|(x, z)| {
                let corner = (at * Vec3::new(x * wide, 0.0, z * deep)).xz();
                track.distance_to_centerline(corner) > fronts.lateral - 1.5
            });
        if clear {
            stood.push(Plot { at, wide, n, built });
        }
    }
    stood
}

/// How far back a building of a row goes (m).
fn depth(kind: Front, built: Built) -> f32 {
    match (built, kind) {
        (Built::House(house), _) => HOUSES[house].deep,
        (Built::Shop { .. }, _) => SHOP.deep,
        (Built::Row, Front::Offices) => 24.0,
        (Built::Row, Front::Villas) => GARDEN_HOUSE.deep,
        (Built::Row, _) => 14.0,
    }
}

/// A building of the pack's at `at`, `wide` across, on a foundation down to
/// `foot`.
fn stand(
    city: &mut City,
    model: &Model,
    mirrored: bool,
    at: Transform,
    wide: f32,
    foot: f32,
    n: u32,
) {
    let coat = (random01(n.wrapping_mul(47)) * model.coats as f32) as u32 % model.coats;
    let side = if mirrored { "_mirrored" } else { "" };
    let scale = Vec3::new(wide / model.wide * OVERLAP, 1.0, 1.0);
    let half = wide / 2.0;
    city.site(at).plain(
        Vec3::new(-half, foot, -model.deep),
        Vec3::new(half, 0.02, -0.03),
        FOUNDATION,
    );
    city.models
        .push((format!("{}_{coat}{side}", model.name), at.with_scale(scale)));
}

fn build_fronts(
    city: &mut City,
    track: &Track,
    terrain: &Terrain,
    crossings: &[Crossing],
    fronts: &Fronts,
    kept: &[Footprint],
) {
    for plot in plots(track, terrain, crossings, fronts) {
        let Plot { at, wide, n, built } = plot;
        let deep = depth(fronts.kind, built);
        // (Round the landmarks, and round a corner's first building.)
        let middle = (at * Vec3::new(0.0, 0.0, -deep / 2.0)).xz();
        if (kept.iter()).any(|&(sight, room)| sight.distance(middle) < room + wide / 2.0) {
            continue;
        }
        let foot = ground_under(terrain, &at, wide, deep);
        match (built, fronts.kind) {
            (Built::House(house), _) => stand(city, &HOUSES[house], false, at, wide, foot, n),
            (Built::Shop { mirrored }, _) => stand(city, &SHOP, mirrored, at, wide, foot, n),
            (_, Front::Villas) => {
                let mirrored = random01(n.wrapping_mul(61)) < 0.5;
                stand(city, &GARDEN_HOUSE, mirrored, at, wide, foot, n);
                // (Its lower floor came open at the back.)
                let half = wide * 0.44;
                city.site(at).plain(
                    Vec3::new(-half, 0.0, 0.3 - deep),
                    Vec3::new(half, 3.4, -deep / 2.0),
                    FOUNDATION,
                );
            }
            (_, Front::Offices) => {
                let high = 30.0 + 75.0 * random01(n.wrapping_mul(53)).powi(2);
                offices(&mut city.site(at), wide, deep, foot, high, n);
            }
            _ => flats(&mut city.site(at), wide, foot, n),
        }
        city.taken.push((middle, wide.max(deep) * 0.75));
        let doors = (at * Vec3::new(0.0, 0.0, 2.0)).xz();
        city.clear.push((doors, wide / 2.0 + 3.0));
    }
}

/// How far apart the city's blocks are, along and across (m).
const BLOCK: Vec2 = Vec2::new(34.0, 27.0);

/// The blocks of a stretch of the city: the frame, the size and the height
/// of each; none on the roads, on the streets, in the water, on a steep
/// slope or on what is `taken` already.
fn block_plots(
    track: &Track,
    terrain: &Terrain,
    streets: &[(Vec2, Vec2)],
    taken: &[Footprint],
    blocks: &Blocks,
) -> Vec<(Transform, Vec2, f32, u32)> {
    let turned = Quat::from_rotation_y(blocks.turn);
    let count = (blocks.half / BLOCK).floor().as_ivec2();
    let mut stood = Vec::new();
    for i in -count.x..=count.x {
        for j in -count.y..=count.y {
            let n = ((i + 200) * 401 + (j + 200)) as u32 + blocks.center.x.abs() as u32 * 13;
            let r = |k: u32| random01(n.wrapping_mul(59) + k);
            // (A street left clear every four blocks across.)
            if j.rem_euclid(4) == 3 && r(1) < 0.8 || r(2) < 0.07 {
                continue;
            }
            let out = Vec2::new(i as f32, j as f32) * BLOCK;
            let middle = blocks.center + (turned * Vec3::new(out.x, 0.0, out.y)).xz();
            let size = Vec2::new(21.0 + 9.0 * r(3), 17.0 + 7.0 * r(4));
            let around = [
                Vec2::ZERO,
                Vec2::new(-0.5, -0.5),
                Vec2::new(0.5, -0.5),
                Vec2::new(-0.5, 0.5),
                Vec2::new(0.5, 0.5),
            ]
            .map(|corner| {
                let out = corner * size;
                middle + (turned * Vec3::new(out.x, 0.0, out.y)).xz()
            });
            let reach = size.length() / 2.0;
            let heights = around.map(|point| terrain.height(point));
            let low = heights.into_iter().fold(f32::MAX, f32::min);
            let high = heights.into_iter().fold(f32::MIN, f32::max);
            let clear = track.distance_to_centerline(middle) > track.wall() + BLOCKS_CLEAR + reach;
            if !clear
                || low < SEA_LEVEL + 1.6
                || high - low > 9.0
                || (streets.iter()).any(|&ends| from_segment(middle, ends) < reach + 5.0)
                || (taken.iter()).any(|&(at, room)| at.distance(middle) < room + reach * 0.9)
            {
                continue;
            }
            let off = (out / blocks.half).length().min(1.0);
            let share = (1.0 - off).powi(2) * (0.45 + 0.75 * r(5)) + 0.18 * r(6);
            let tall = blocks.tall.0.lerp(blocks.tall.1, share.min(1.0));
            let at = Transform::from_xyz(middle.x, high, middle.y)
                .with_rotation(turned * Quat::from_rotation_y(if r(7) < 0.5 { 0.0 } else { PI }));
            let at = at * Transform::from_xyz(0.0, 0.0, size.y / 2.0);
            stood.push((at, size, tall, n));
        }
    }
    stood
}

fn build_blocks(
    city: &mut City,
    track: &Track,
    terrain: &Terrain,
    streets: &[(Vec2, Vec2)],
    blocks: &Blocks,
) {
    for (at, size, tall, n) in block_plots(track, terrain, streets, &city.taken, blocks) {
        let foot = ground_under(terrain, &at, size.x, size.y);
        let middle = (at * Vec3::new(0.0, 0.0, -size.y / 2.0)).xz();
        let mut site = city.site(at);
        if tall > 26.0 {
            offices(&mut site, size.x, size.y, foot, tall, n);
        } else {
            // Houses side by side: two or three to a block, no two of a
            // height, seen from afar.
            let r = |k: u32| random01(n.wrapping_mul(61) + k);
            let homes = 2 + (r(1) * 2.0) as u32;
            let wide = size.x / homes as f32;
            for home in 0..homes {
                let paint = match r(20 + home) < 0.55 {
                    true => pick(&PAINTS, r(30 + home)),
                    false => pick(&WALLS, r(30 + home)),
                };
                let high = tall * (0.75 + 0.5 * r(40 + home));
                let x = -size.x / 2.0 + wide * home as f32;
                let (low, top) = (
                    Vec3::new(x, foot, -size.y),
                    Vec3::new(x + wide, high, -1.5 * r(50 + home)),
                );
                site.block(low, top, paint, Wall::Flats);
                if r(60 + home) < 0.3 {
                    site.gable(low, top, wide * 0.3, TILES, paint);
                }
            }
        }
        city.taken.push((middle, size.length() / 2.0));
    }
}

/// The frame of something on a slope beside the lap: turned along it, and
/// tipped with it.
fn on_the_slope(track: &Track, along: f32, side: Side, lateral: f32) -> Transform {
    let index = track.index_at(along);
    let point = |index: usize| {
        let at = track.offset_point(index, side.sign() * lateral);
        let height = street(track, index, side.sign(), lateral);
        Vec3::new(at.x, height + LAID, at.y)
    };
    let n = track.sample_count();
    let (back, ahead) = (point((index + n - 1) % n), point((index + 1) % n));
    Transform::from_translation(point(index)).looking_to(back - ahead, Vec3::Y)
}

/// Where the things of a row stand: how far along the lap, and their
/// number; not where a street crosses it, and some left out.
fn in_row(track: &Track, crossings: &[Crossing], row: &Parked, kept: f32) -> Vec<(f32, u32)> {
    let lap = track.lap_length();
    along_span(track, row.span, row.every)
        .into_iter()
        .enumerate()
        .map(|(k, along)| {
            (
                along,
                k as u32 + row.span.from as u32 * 3 + (row.side.sign() > 0.0) as u32 * 777,
            )
        })
        .filter(|&(along, n)| {
            random01(n.wrapping_mul(71)) < kept
                && from_crossing(crossings, along, lap) > STREET_ROOM + 1.0
        })
        .collect()
}

/// Where each of the beds beside a stretch of the lap stands: end to end
/// along two terraces, the second higher and farther, each as long as from
/// one end to the other round the bend; and none where the other side of the
/// bend is nearer.
fn bed_places(track: &Track, beds: &Beds) -> Vec<Transform> {
    let sign = beds.side.sign();
    let (long, deep) = (FLOWER_BED.1.x, FLOWER_BED.1.y);
    let mut places = Vec::new();
    let laterals = [beds.from + deep / 2.0, beds.to - deep / 2.0];
    for (lateral, raised) in laterals.into_iter().zip(TERRACES) {
        let mut start: Option<Vec3> = None;
        for along in along_span(track, beds.span, 0.5) {
            let index = track.index_at(along);
            let point = track.offset_point(index, sign * lateral);
            if track.distance_to_centerline(point) < lateral - 0.4 {
                start = None;
                continue;
            }
            let end = Vec3::new(
                point.x,
                street(track, index, sign, lateral) + raised,
                point.y,
            );
            let Some(from) = start else {
                start = Some(end);
                continue;
            };
            if from.distance(end) < long {
                continue;
            }
            // Its flowers to the road, on whichever side.
            let ahead = (end - from).normalize() * sign;
            let to_road = ahead.cross(Vec3::Y).normalize();
            let turned = Mat3::from_cols(ahead, to_road.cross(ahead), to_road);
            let stretch = from.distance(end) / long * 1.03;
            places.push(
                Transform::from_translation((from + end) / 2.0)
                    .with_rotation(Quat::from_mat3(&turned))
                    .with_scale(Vec3::new(stretch, 1.0, 1.0)),
            );
            start = Some(end);
        }
    }
    places
}

fn build_beds(city: &mut City, track: &Track, beds: &Beds) {
    let half = FLOWER_BED.1 / 2.0;
    for at in bed_places(track, beds) {
        // The wall of its terrace.
        city.site(at).plain(
            Vec3::new(-half.x, -1.9, -half.y + 0.04),
            Vec3::new(half.x, 0.02, half.y - 0.04),
            FOUNDATION,
        );
        city.models.push((FLOWER_BED.0.to_string(), at));
    }
}

/// The cypresses of a grove: on dry land, clear of the road, of what is
/// `taken` and of one another.
fn cypresses(
    track: &Track,
    terrain: &Terrain,
    taken: &[Footprint],
    grove: &Grove,
) -> Vec<Transform> {
    let middle = beside(track, grove.along, grove.side, grove.lateral)
        .translation
        .xz();
    let mut grown: Vec<Transform> = Vec::new();
    for n in 0..grove.count * 12 {
        if grown.len() as u32 == grove.count {
            break;
        }
        let r = |k: u32| random01((n * 83 + grove.along as u32 * 7).wrapping_mul(31) + k);
        let (out, turn) = (grove.reach * r(1).sqrt(), TAU * r(2));
        let point = middle + out * Vec2::new(turn.sin(), turn.cos());
        let ground = terrain.height(point);
        let free = track.distance_to_centerline(point) > track.wall() + 6.0
            && ground > SEA_LEVEL + 1.0
            && (taken.iter()).all(|&(at, room)| at.distance(point) > room + 3.0)
            && (grown.iter()).all(|other| other.translation.xz().distance(point) > CYPRESS_APART);
        if free {
            grown.push(
                Transform::from_xyz(point.x, ground - 0.25, point.y)
                    .with_rotation(Quat::from_rotation_y(BLOWN + 1.1 * (r(3) - 0.5)))
                    .with_scale(Vec3::splat(0.8 + 0.5 * r(4))),
            );
        }
    }
    grown
}

/// A pier's shed, over the water: its deck on piles from the shore out,
/// its great front to the road.
fn pier(site: &mut Site) {
    const HALF: f32 = 13.0;
    const LONG: f32 = 78.0;
    let under = SEA_LEVEL - site.at.translation.y;
    site.floating(
        Vec3::new(-HALF - 3.0, -1.0, -LONG - 5.0),
        Vec3::new(HALF + 3.0, 0.0, 3.0),
        CONCRETE,
    );
    for k in 0..9 {
        for x in [-HALF, 0.0, HALF] {
            let z = -4.0 - 9.5 * k as f32;
            site.beam(
                Vec3::new(x, under - 4.0, z),
                Vec3::new(x, -0.8, z),
                0.9,
                0.9,
                Color::srgb(0.4, 0.36, 0.31),
            );
        }
    }
    let shed = Transform::from_xyz(0.0, 0.0, -SHED_BACK - SHED_LONG / 2.0);
    let shed = (PIER_SHED.to_string(), site.at * shed);
    site.city.models.push(shed);
}

/// How far from the lap's middle the bridge's cables hang and its towers'
/// legs stand (m), past its walls, how thick the legs are, and every how
/// many metres a hanger comes down.
const CABLE_OUT: f32 = 2.6;
const HANGER_EVERY: f32 = 14.0;
/// How low over the deck the cables come in the middle (m).
const CABLE_LOW: f32 = 3.2;

/// How high over the deck the cables of `bridge` hang `into` metres of its
/// span, `long` metres long: down from its towers' tops in a curve between
/// them, and straight to its ends.
fn cable_height(bridge: &Suspension, long: f32, into: f32) -> f32 {
    let (a, b) = (
        bridge.towers.0 - bridge.span.from,
        bridge.towers.1 - bridge.span.from,
    );
    let top = bridge.high - 1.5;
    let slack = |t: f32| (4.0 * t * (1.0 - t)).max(0.0);
    if into < a {
        let t = into / a;
        1.0 + (top - 1.0) * t - 5.0 * slack(t)
    } else if into > b {
        let t = (long - into) / (long - b);
        1.0 + (top - 1.0) * t - 5.0 * slack(t)
    } else {
        let t = (into - a) / (b - a);
        top - (top - CABLE_LOW) * slack(t)
    }
}

/// The bridge: its two towers (models), and in code the piers they stand
/// on, its cables, its hangers, and the truss that stiffens its deck.
fn build_bridge(city: &mut City, track: &Track, terrain: &Terrain, bridge: &Suspension) {
    let lap = track.lap_length();
    let long = bridge.span.length(lap);
    let out = track.wall() + CABLE_OUT;
    let at = |into: f32, lateral: f32, up: f32| {
        let index = track.index_at(bridge.span.from + into);
        let road = track.surface_point(index, 0.0);
        let point = track.offset_point(index, lateral);
        Vec3::new(point.x, road.y + up, point.y)
    };
    let mut beam = |a: Vec3, b: Vec3, wide: f32, high: f32| {
        city.mesh(a, Wall::Plain).beam(a, b, wide, high, BRIDGE_RED);
    };
    let count = (long / HANGER_EVERY).round() as u32;
    let step = long / count as f32;
    let into = |k: u32| step * k as f32;
    for side in [-1.0, 1.0] {
        for k in 0..count {
            let (a, b) = (into(k), into(k + 1));
            // The cable, in two pieces between each two hangers.
            let middle = (a + b) / 2.0;
            for (a, b) in [(a, middle), (middle, b)] {
                beam(
                    at(a, side * out, cable_height(bridge, long, a)),
                    at(b, side * out, cable_height(bridge, long, b)),
                    0.75,
                    0.75,
                );
            }
            let high = cable_height(bridge, long, b);
            if k + 1 < count && high > 2.0 {
                beam(at(b, side * out, -1.0), at(b, side * out, high), 0.16, 0.16);
            }
            // The truss under the deck's edge.
            let (top, low) = (-0.9, -6.2);
            beam(at(a, side * out, top), at(b, side * out, top), 0.7, 0.9);
            beam(at(a, side * out, low), at(b, side * out, low), 0.7, 0.9);
            beam(at(a, side * out, low), at(a, side * out, top), 0.45, 0.45);
            beam(
                at(a, side * out, low),
                at(middle, side * out, top),
                0.45,
                0.45,
            );
            beam(
                at(middle, side * out, top),
                at(b, side * out, low),
                0.45,
                0.45,
            );
        }
    }
    for k in 0..=count {
        let a = into(k).min(long - 1.0);
        beam(at(a, -out, -6.2), at(a, out, -6.2), 0.5, 0.7);
        beam(at(a, -out, -1.9), at(a, out, -1.9), 0.5, 0.7);
    }
    for along in [bridge.towers.0, bridge.towers.1] {
        let index = track.index_at(along);
        let road = track.surface_point(index, 0.0);
        let mut frame = beside(track, along, Side::Left, 0.01);
        frame.translation = road;
        // Its frame: x along the road, z across it.
        let ground = terrain.height(road.xz()).min(SEA_LEVEL) - 4.0 - road.y;
        let foot = SEA_LEVEL + 2.0 - road.y;
        let tall = (bridge.high + 0.6 - foot) / BRIDGE_SHOULDER;
        city.models.push((
            BRIDGE_TOWER.to_string(),
            frame
                * Transform::from_xyz(0.0, foot, 0.0)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2))
                    .with_scale(Vec3::new(1.0, tall, 1.0)),
        ));
        let mut site = city.site(frame);
        for side in [-1.0, 1.0] {
            // A pier of concrete in the water under each leg.
            let across = side * (out + 3.6);
            site.plain(
                Vec3::new(-10.5, ground, across - 6.5),
                Vec3::new(10.5, SEA_LEVEL + 5.0 - road.y, across + 6.5),
                CONCRETE,
            );
        }
        // Under the road, a cross of beams.
        let low = SEA_LEVEL + 5.0 - road.y;
        for side in [-1.0, 1.0] {
            site.beam(
                Vec3::new(0.0, low, side * out),
                Vec3::new(0.0, -6.5, -side * out),
                1.4,
                1.4,
                BRIDGE_RED,
            );
        }
    }
    // The blocks its cables are anchored in, at either end.
    for along in [bridge.span.from + 4.0, bridge.span.to - 4.0] {
        for side in [Side::Left, Side::Right] {
            let frame = beside(track, along, side, out + 0.2);
            let foot = ground_under(terrain, &frame, 12.0, 6.0);
            city.site(frame).plain(
                Vec3::new(-6.0, foot - 1.0, -4.5),
                Vec3::new(6.0, 2.2, 1.0),
                CONCRETE,
            );
        }
    }
}

/// The frame of a landmark: on the ground, or on a quay over the water.
fn sight_at(terrain: &Terrain, landmark: &Landmark) -> Transform {
    let ground = terrain.height(landmark.position).max(SEA_LEVEL + 3.4);
    let ahead = motorust_engine::geometry::forward(landmark.heading);
    Transform::from_xyz(landmark.position.x, ground, landmark.position.y)
        .with_rotation(Quat::from_rotation_y(ahead.x.atan2(ahead.y)))
}

fn build_sight(city: &mut City, terrain: &Terrain, landmark: &Landmark) {
    let at = sight_at(terrain, landmark);
    let reach = landmark.kind.reach();
    // How low the ground is round it.
    let foot = (0..8)
        .map(|k| {
            let turn = TAU * k as f32 / 8.0;
            let point = at.translation.xz() + 0.8 * reach * Vec2::new(turn.sin(), turn.cos());
            terrain.height(point) - at.translation.y
        })
        .fold(0.0, f32::min)
        - 1.0;
    city.taken.push((landmark.position, reach + 3.0));
    // Those that are models, back from the front of the place.
    let model = match landmark.kind {
        Sight::Church => Some((CHURCH, -13.0)),
        Sight::FerryHall => Some((FERRY_HALL, -9.0)),
        Sight::Pyramid => Some((PYRAMID, 0.0)),
        Sight::Fortress => Some((ISLAND, 0.0)),
        Sight::Rotunda => Some((PAVILION, 0.0)),
        _ => None,
    };
    if let Some((name, back)) = model {
        let mut placed = at * Transform::from_xyz(0.0, 0.0, back);
        if landmark.kind == Sight::Fortress {
            placed.translation.y = SEA_LEVEL - ISLAND_SUNK;
        }
        if landmark.kind == Sight::Rotunda {
            placed.translation.y += PAVILION_STEPS;
        }
        city.models.push((name.to_string(), placed));
    }
    let mut site = city.site(at);
    match landmark.kind {
        Sight::Church => {
            // The ground falls away under it, and under its steps.
            for (low, high) in [((-12.6, -32.0), (12.6, -6.0)), ((-7.4, -6.0), (7.4, 6.4))] {
                site.plain(
                    Vec3::new(low.0, foot, low.1),
                    Vec3::new(high.0, 0.03, high.1),
                    FOUNDATION,
                );
            }
        }
        Sight::Pyramid => site.plain(
            Vec3::new(-16.6, foot, -16.6),
            Vec3::new(16.6, 0.4, 16.6),
            CONCRETE,
        ),
        Sight::FerryHall => {
            // Its quay, and the hands of its clocks.
            site.plain(
                Vec3::new(-36.0, foot - 5.0, -28.0),
                Vec3::new(36.0, 0.03, 10.0),
                CONCRETE,
            );
            for facing in [Vec3::Z, Vec3::NEG_Z] {
                let face = Vec3::new(0.0, 24.1, -9.0) + facing * 5.4;
                let across = Vec3::Y.cross(facing);
                for (turn, long, wide) in [(1.05, 1.9, 0.34), (-0.9, 2.9, 0.24)] {
                    let turn: f32 = turn;
                    let tip = (across * turn.sin() + Vec3::Y * turn.cos()) * long;
                    site.beam(face, face + tip, wide, 0.12, STEEL);
                }
            }
        }
        Sight::Lookout => lookout(&mut site, foot),
        Sight::Rotunda => {
            let high = PAVILION_STEPS;
            site.round(
                Vec3::Y * foot,
                (17.6, 17.6),
                high / 2.0 - foot,
                24,
                CONCRETE,
            );
            site.round(Vec3::Y * high / 2.0, (16.6, 16.6), high / 2.0, 24, CONCRETE);
        }
        Sight::Ballpark => ballpark(&mut site, foot),
        // (On its own rock, out of the water.)
        Sight::Fortress => {}
    }
}

fn lookout(site: &mut Site, foot: f32) {
    let white = Color::srgb(0.88, 0.87, 0.82);
    site.plain(
        Vec3::new(-8.0, foot, -8.0),
        Vec3::new(8.0, 5.0, 8.0),
        white.mix(&Color::BLACK, 0.08),
    );
    // A fluted shaft: a prism of many sides, ribs up it.
    site.round(Vec3::Y * 5.0, (4.9, 4.5), 38.0, 12, white);
    for k in 0..12 {
        let turn = TAU * k as f32 / 12.0;
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        site.beam(
            out * 4.95 + Vec3::Y * 5.0,
            out * 4.6 + Vec3::Y * 42.0,
            0.7,
            0.7,
            white.mix(&Color::BLACK, 0.12),
        );
    }
    site.round(Vec3::Y * 43.0, (5.2, 5.2), 1.2, 12, white);
    site.round(Vec3::Y * 44.2, (4.2, 4.2), 5.4, 12, white);
    for k in 0..12 {
        let turn = TAU * (k as f32 + 0.0) / 12.0;
        let facing = Vec3::new(turn.sin(), 0.0, turn.cos());
        site.window(facing * 4.1 + Vec3::Y * 46.8, Vec2::new(1.1, 3.0), facing);
    }
    site.round(Vec3::Y * 49.6, (4.7, 4.7), 0.8, 12, white);
}

fn ballpark(site: &mut Site, foot: f32) {
    let brick = Color::srgb(0.6, 0.38, 0.3);
    let seats = Color::srgb(0.22, 0.36, 0.3);
    let grass = Color::srgb(0.36, 0.47, 0.24);
    let earth = Color::srgb(0.6, 0.44, 0.31);
    const SIDES: u32 = 28;
    let ring = |k: u32, out: f32, up: f32| {
        let turn = TAU * k as f32 / SIDES as f32;
        Vec3::new(out * turn.sin(), up, out * turn.cos())
    };
    for k in 0..SIDES {
        // Its field, and the bare earth of its diamond in a corner.
        site.quad(
            [
                Vec3::Y * 0.5,
                ring(k, 48.0, 0.5),
                ring(k + 1, 48.0, 0.5),
                Vec3::Y * 0.5,
            ],
            Vec3::Y,
            if k % 2 == 0 {
                grass
            } else {
                grass.mix(&Color::BLACK, 0.08)
            },
        );
        // Its stands, open towards its front.
        let turn = (TAU * (k as f32 + 0.5) / SIDES as f32 + PI).rem_euclid(TAU) - PI;
        let high = if turn.abs() < 0.75 { 5.0 } else { 25.0 };
        let out = (ring(k, 1.0, 0.0) + ring(k + 1, 1.0, 0.0)).normalize();
        site.quad(
            [
                ring(k, 48.0, 1.5),
                ring(k + 1, 48.0, 1.5),
                ring(k + 1, 68.0, high),
                ring(k, 68.0, high),
            ],
            Vec3::Y * 20.0 - out * high,
            if k % 3 == 0 {
                seats.mix(&Color::WHITE, 0.25)
            } else {
                seats
            },
        );
        site.quad(
            [
                ring(k, 48.0, 0.0),
                ring(k + 1, 48.0, 0.0),
                ring(k + 1, 48.0, 1.5),
                ring(k, 48.0, 1.5),
            ],
            -out,
            seats.mix(&Color::BLACK, 0.4),
        );
        site.quad(
            [
                ring(k, 70.0, foot),
                ring(k + 1, 70.0, foot),
                ring(k + 1, 70.0, high + 1.0),
                ring(k, 70.0, high + 1.0),
            ],
            out,
            brick,
        );
        site.quad(
            [
                ring(k, 68.0, high + 1.0),
                ring(k + 1, 68.0, high + 1.0),
                ring(k + 1, 70.0, high + 1.0),
                ring(k, 70.0, high + 1.0),
            ],
            Vec3::Y,
            CONCRETE,
        );
        if high > 10.0 {
            let middle = (ring(k, 70.0, 0.0) + ring(k + 1, 70.0, 0.0)) / 2.0;
            for up in [6.0, 15.0] {
                site.window(middle + Vec3::Y * up, Vec2::new(7.0, 5.4), out);
            }
        }
    }
    let home = Vec3::new(0.0, 0.56, -34.0);
    let corner = |x: f32, z: f32| home + Vec3::new(x, 0.0, z);
    site.quad(
        [
            corner(0.0, -4.0),
            corner(17.0, 14.0),
            corner(0.0, 32.0),
            corner(-17.0, 14.0),
        ],
        Vec3::Y,
        earth,
    );
    site.quad(
        [
            corner(0.0, 3.0),
            corner(10.5, 14.0),
            corner(0.0, 25.0),
            corner(-10.5, 14.0),
        ]
        .map(|p| p + Vec3::Y * 0.05),
        Vec3::Y,
        grass,
    );
    // Its floodlights.
    for turn in [1.1f32, 2.0, 2.8, -1.1, -2.0, -2.8] {
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let head = out * 69.0 + Vec3::Y * 44.0;
        site.beam(out * 69.0 + Vec3::Y * 20.0, head, 0.9, 0.9, STEEL);
        let across = Vec3::Y.cross(out) * 4.0;
        for row in 0..3 {
            let up = Vec3::Y * (1.4 * row as f32);
            site.beam(
                head - across + up,
                head + across + up,
                0.7,
                1.1,
                Color::srgb(0.88, 0.88, 0.84),
            );
        }
    }
}
/// How far each rail is from the middle of its line: under the cars' wheels
/// (m).
const GAUGE: f32 = 0.56;

/// The sign on the start's arch, on both sides of it.
fn arch_sign() -> Mesh {
    let mut mesh = MeshBuilder::default();
    let half = PANEL / 2.0;
    for facing in [Vec3::Z, Vec3::NEG_Z] {
        let across = Vec3::Y.cross(facing);
        let middle = Vec3::Y * PANEL_AT.x + facing * PANEL_AT.y;
        let at = |x: f32, y: f32| {
            let uv = Vec2::new(x + 1.0, 1.0 - y) / 2.0;
            (middle + across * x * half.x + Vec3::Y * y * half.y, uv)
        };
        let corners = [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)];
        mesh.quad(corners, facing, Color::WHITE);
    }
    mesh.build()
}

/// The rails of a line of cable cars: two, and the slot of the cable
/// between them, in a bed of dark stone.
fn build_rails(city: &mut City, track: &Track, line: &CableCars) {
    let sign = line.side.sign();
    let edges = |a: f32, b: f32, up: f32| -> Vec<(Vec3, Vec3)> {
        along_span(track, line.span, 6.0)
            .into_iter()
            .map(|along| {
                let index = track.index_at(along);
                let height = street(track, index, sign, line.lateral) + LAID + up;
                let at = |across: f32| {
                    let point = track.offset_point(index, sign * (line.lateral + across));
                    Vec3::new(point.x, height, point.y)
                };
                (at(a), at(b))
            })
            .collect()
    };
    strip(city, &edges(-1.3, 1.3, 0.03), Color::srgb(0.42, 0.41, 0.4));
    for rail in [-GAUGE, 0.0, GAUGE] {
        let half = if rail == 0.0 { 0.05 } else { 0.08 };
        strip(
            city,
            &edges(rail - half, rail + half, 0.05),
            Color::srgb(0.2, 0.2, 0.21),
        );
    }
}

/// Where the turntable at the end of `line` stands, flush with its rails: a
/// car that waits there is on the middle of it.
fn turntable(track: &Track, line: &CableCars) -> Transform {
    let car = CableCar::along(track, line, 0.0);
    let stopped = car.over(car.long());
    let up = stopped.rotation * Vec3::Y;
    let end = line.span.from + line.span.length(track.lap_length());
    let road = beside(track, end, line.side, line.lateral).rotation * Vec3::Z;
    let across = up.cross(road).normalize();
    let facing = Quat::from_mat3(&Mat3::from_cols(across, up, across.cross(up)));
    let rotation = facing * Quat::from_rotation_y(TURNTABLE_TURN);
    let foot = Vec3::new(-TURNTABLE_OFF, -TURNTABLE_DECK, 0.0);
    Transform::from_translation(stopped.translation + rotation * foot).with_rotation(rotation)
}

/// A cable car on its line: up and down it, waiting a while at either end.
#[derive(Component)]
pub struct CableCar {
    /// Its line, a point every [`RAIL_STEP`] metres.
    line: Vec<Vec3>,
    /// How far into its round it was at the start (0 to 1).
    phase: f32,
}

/// How far apart a line's points are (m), how fast its cars go (m/s) and
/// how long they wait at its ends (s).
const RAIL_STEP: f32 = 4.0;
/// How far before and behind its middle a car follows the slope (m).
const CAR_REACH: f32 = 2.5;
const CAR_SPEED: f32 = 5.5;
const CAR_WAITS: f32 = 6.0;

impl CableCar {
    fn long(&self) -> f32 {
        (self.line.len() - 1) as f32 * RAIL_STEP
    }

    /// Where it is, `now` (s).
    fn at(&self, now: f32) -> Transform {
        let long = self.long();
        let run = long / CAR_SPEED;
        let round = 2.0 * (run + CAR_WAITS);
        let into = (now + self.phase * round).rem_euclid(round);
        let half = round / 2.0;
        let share = ((into % half) / run).min(1.0);
        // (Setting off and drawing up gently.)
        let share = share * share * (3.0 - 2.0 * share);
        let far = if into < half { share } else { 1.0 - share } * long;
        self.over(far)
    }

    /// Where it is, `far` metres along its line.
    fn over(&self, far: f32) -> Transform {
        let long = self.long();
        let point = |far: f32| {
            let k = (far / RAIL_STEP).clamp(0.0, (self.line.len() - 1) as f32);
            let i = (k as usize).min(self.line.len() - 2);
            self.line[i].lerp(self.line[i + 1], k - i as f32)
        };
        let (back, front) = (
            point((far - CAR_REACH).max(0.0)),
            point((far + CAR_REACH).min(long)),
        );
        Transform::from_translation((back + front) / 2.0).looking_to(back - front, Vec3::Y)
    }

    /// A car of `line`, `phase` of a round ahead.
    fn along(track: &Track, line: &CableCars, phase: f32) -> Self {
        let sign = line.side.sign();
        let line = along_span(track, line.span, RAIL_STEP)
            .into_iter()
            .map(|along| {
                let index = track.index_at(along);
                let point = track.offset_point(index, sign * line.lateral);
                let height = street(track, index, sign, line.lateral) + LAID + 0.06;
                Vec3::new(point.x, height, point.y)
            })
            .collect();
        CableCar { line, phase }
    }

    /// The cars of `line`, evenly spread.
    fn of(track: &Track, line: &CableCars) -> Vec<Self> {
        (0..line.cars)
            .map(|k| Self::along(track, line, (k as f32 + 0.35) / line.cars as f32))
            .collect()
    }
}

/// Something afloat, moored where `at` says.
#[derive(Component)]
struct Floating {
    at: Transform,
    heave: f32,
    roll: f32,
    phase: f32,
}

impl Floating {
    fn of(track: &Track, moored: &Moored) -> Self {
        let (_, draught, heave, roll) = moored.kind.floats();
        let mut at = beside(track, moored.along, moored.side, moored.lateral);
        at.translation.y = SEA_LEVEL - draught;
        at.rotate_y(moored.turn);
        Self {
            at,
            heave,
            roll,
            phase: moored.along * 1.7,
        }
    }

    /// Where it is, `now` (s).
    fn on_the_swell(&self, now: f32) -> Transform {
        let turn = |every: f32| (TAU * now / every + self.phase).sin();
        let mut at = self.at;
        at.translation.y += self.heave * turn(4.3);
        at.rotation *= Quat::from_rotation_z(self.roll * turn(5.1))
            * Quat::from_rotation_x(0.5 * self.roll * turn(3.7));
        at
    }
}

#[allow(clippy::type_complexity)]
fn swell(
    time: Res<Time>,
    mut afloat: Query<(&Floating, &mut Transform), Without<Crossover>>,
    mut ferries: Query<(&Crossover, &mut Transform)>,
) {
    for (ferry, mut transform) in &mut ferries {
        *transform = ferry.at(time.elapsed_secs());
    }
    for (floating, mut transform) in &mut afloat {
        *transform = floating.on_the_swell(time.elapsed_secs());
    }
}

/// The market's sign, facing along the lap, and the fish on both its faces.
fn market_sign(city: &mut City, track: &Track, &(along, side, lateral): &(f32, Side, f32)) {
    let mut at = beside(track, along, side, lateral);
    at.translation.y += LAID;
    at.rotate_y(FRAC_PI_2);
    city.models.push((MARKET_SIGN.to_string(), at));
    let blue = Color::srgb(0.16, 0.32, 0.46);
    let mut site = city.site(at);
    for facing in [1.0f32, -1.0] {
        let normal = Vec3::Z * facing;
        let at = |x: f32, y: f32| Vec3::new(x * facing, SIGN_FACE.0 + y, SIGN_FACE.1 * facing);
        // Its body, a leaf from its nose to its tail.
        let half = |x: f32| 0.27 * (1.0 - (x / 0.55).powi(2)).max(0.0).powf(0.8);
        for k in 0..10 {
            let (a, b) = (-0.55 + 0.11 * k as f32, -0.44 + 0.11 * k as f32);
            let body = [
                at(a, -half(a)),
                at(b, -half(b)),
                at(b, half(b)),
                at(a, half(a)),
            ];
            site.quad(body, normal, blue);
        }
        let tail = [
            at(0.42, 0.0),
            at(0.78, -0.26),
            at(0.68, 0.0),
            at(0.78, 0.26),
        ];
        site.quad(tail, normal, blue);
        let eye = [(-0.4, 0.0), (-0.34, 0.0), (-0.34, 0.07), (-0.4, 0.07)]
            .map(|(x, y)| at(x, y) + 0.01 * normal);
        site.quad(eye, normal, TRIM);
    }
}

/// Moves what moves.
pub struct HillCityPlugin;

impl Plugin for HillCityPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (climb, swell));
    }
}

fn climb(time: Res<Time>, mut cars: Query<(&CableCar, &mut Transform)>) {
    for (car, mut transform) in &mut cars {
        *transform = car.at(time.elapsed_secs());
    }
}

/// How many texels a wall's texture is across and up.
const TEXELS: u32 = 128;

/// The texture of a kind of wall: white where the wall's own paint shows.
fn wall_image(wall: Wall) -> Image {
    let glass = |up: f32, seed: u32| {
        // Darker at its foot; a blind down in some.
        let sky = 0.2 + 0.2 * up + 0.08 * random01(seed);
        [sky * 0.88, sky * 0.98, sky * 1.12]
    };
    let paint = |x: u32, y: u32| -> [f32; 3] {
        let (u, v) = (
            (x as f32 + 0.5) / TEXELS as f32,
            1.0 - (y as f32 + 0.5) / TEXELS as f32,
        );
        // Two windows across and two floors up in each repetition.
        let cell = UVec2::new((u * 2.0) as u32, (v * 2.0) as u32);
        let at = Vec2::new((u * 2.0).fract(), (v * 2.0).fract());
        let seed = cell.x * 7 + cell.y * 13 + 3;
        let grain = 0.97 + 0.03 * random01(x * 131 + y * 7);
        let plain = [grain; 3];
        match wall {
            Wall::Plain => plain,
            Wall::Flats => {
                let off = (at - Vec2::new(0.5, 0.52)).abs();
                let (frame, pane) = (Vec2::new(0.24, 0.31), Vec2::new(0.195, 0.27));
                if off.cmplt(pane).all() {
                    // (The bar across a sash window.)
                    if off.y < 0.018 {
                        return [0.95, 0.94, 0.9];
                    }
                    let up = (at.y - 0.25) / 0.54;
                    match random01(seed * 5) < 0.4 && up > 0.62 {
                        true => [0.78, 0.75, 0.68],
                        false => glass(up, seed),
                    }
                } else if off.cmplt(frame).all() {
                    [1.0, 0.99, 0.96]
                } else if at.y < 0.05 {
                    [0.86; 3]
                } else {
                    plain
                }
            }
            Wall::Offices => {
                let mullion = (at.x * 3.0).fract();
                if at.y < 0.36 {
                    plain
                } else if !(0.07..0.93).contains(&mullion) {
                    [0.72; 3]
                } else {
                    glass((at.y - 0.36) / 0.64, seed + (at.x * 3.0) as u32 * 17)
                }
            }
        }
    };
    let mut data = Vec::with_capacity((TEXELS * TEXELS * 4) as usize);
    for y in 0..TEXELS {
        for x in 0..TEXELS {
            let [r, g, b] = paint(x, y).map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
            data.extend([r, g, b, 255]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: TEXELS,
            height: TEXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    generate_mipmaps(&mut image);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

impl HillCity {
    /// All of it that stands still.
    fn built(&self, track: &Track, terrain: &Terrain) -> City {
        let mut city = City::default();
        for landmark in self.landmarks {
            build_sight(&mut city, terrain, landmark);
        }
        if let Some(bridge) = &self.bridge {
            build_bridge(&mut city, track, terrain, bridge);
        }
        for pavement in self.pavements {
            build_pavement(&mut city, track, terrain, pavement);
        }
        for crossing in self.crossings {
            build_crossing(&mut city, track, terrain, crossing);
        }
        for line in self.cable_cars {
            build_rails(&mut city, track, line);
            if line.turntable {
                let at = turntable(track, line);
                city.taken.push((at.translation.xz(), TURNTABLE_OUT + 3.2));
                city.models.push((TURNTABLE.to_string(), at));
            }
        }
        for fronts in self.fronts {
            // Clear of the landmarks, and of the buildings of the rows before.
            let kept = city.taken.clone();
            build_fronts(&mut city, track, terrain, self.crossings, fronts, &kept);
        }
        for row in self.parked {
            for (along, n) in in_row(track, self.crossings, row, 0.8) {
                let at = on_the_slope(track, along, row.side, row.lateral);
                let r = |k: u32| random01(n.wrapping_mul(67) + k);
                let (car, coats) = PARKED[(r(2) < VANS) as usize];
                let coat = (r(1) * coats as f32) as u32 % coats;
                city.models.push((format!("{car}_{coat}"), at));
            }
        }
        for row in self.lamps {
            // (None left out but at the crossings.)
            for (along, _) in in_row(track, self.crossings, row, 1.1) {
                let mut at = beside(track, along, row.side, row.lateral);
                at.translation.y += LAID;
                city.models.push((LAMP.to_string(), at));
            }
        }
        for &along in self.piers {
            let mut at = beside(track, along, Side::Left, 31.0);
            at.translation.y = SEA_LEVEL + 3.6;
            pier(&mut city.site(at));
        }
        for row in self.stalls {
            for (along, n) in in_row(track, self.crossings, row, 0.88) {
                let mut at = beside(track, along, row.side, row.lateral);
                at.translation.y += LAID;
                let coat = STALL_COATS[n as usize % STALL_COATS.len()];
                city.models.push((format!("{STALL}_{coat}"), at));
            }
        }
        // No tree between the road and what floats.
        for moored in self.moored {
            for lateral in [16.0, 28.0] {
                let at = beside(track, moored.along, moored.side, lateral);
                city.clear.push((at.translation.xz(), 13.0));
            }
        }
        for sign in self.market_signs {
            market_sign(&mut city, track, sign);
        }
        for beds in self.flower_beds {
            build_beds(&mut city, track, beds);
        }
        let streets = streets(track, self.crossings);
        for blocks in self.blocks {
            build_blocks(&mut city, track, terrain, &streets, blocks);
        }
        // No tree on a street.
        for &(a, b) in &streets {
            let count = (a.distance(b) / 8.0) as u32;
            for k in 0..=count {
                city.taken
                    .push((a.lerp(b, k as f32 / count as f32), STREET_ROOM));
            }
        }
        for grove in self.cypresses {
            let taken = [&city.taken[..], &city.clear[..]].concat();
            for at in cypresses(track, terrain, &taken, grove) {
                city.taken.push((at.translation.xz(), 5.0));
                city.models.push((CYPRESS.to_string(), at));
            }
        }
        city
    }
}

impl Theme for HillCity {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let city = self.built(track, terrain);
        let mut material = |wall: Wall| {
            let texture = (wall != Wall::Plain).then(|| assets.images.add(wall_image(wall)));
            MeshMaterial3d(assets.materials.add(StandardMaterial {
                base_color_texture: texture,
                perceptual_roughness: 0.88,
                reflectance: 0.3,
                ..default()
            }))
        };
        let looks = [Wall::Plain, Wall::Flats, Wall::Offices].map(|wall| (wall, material(wall)));
        for ((_, _, wall), mesh) in city.squares {
            let look = looks.iter().find(|(other, _)| *other == wall);
            let Some((_, look)) = look else { continue };
            world.spawn((
                Mesh3d(assets.meshes.add(mesh.build())),
                look.clone(),
                Transform::default(),
            ));
        }
        let pack: &PropPack = assets.packs.get(PACK);
        let painted = MeshMaterial3d(pack.material.clone());
        let mut arches = Vec::new();
        for gantry in scenery.gantries.iter().filter(|gantry| !gantry.drawn) {
            let index = track.index_at(gantry.along);
            let (point, heading) = track.pose_at(index);
            let ground = track.surface_point(index, 0.0).y - 0.15;
            let at = Transform::from_xyz(point.x, ground, point.y)
                .with_rotation(Quat::from_rotation_y(heading));
            world.spawn((pack.piece(START_ARCH).drawn(), painted.clone(), at));
            let image = gantry_image(gantry, GANTRY_BEAM * PANEL.x / PANEL.y / 2.0);
            let Some(image) = image else { continue };
            world.spawn((
                Mesh3d(assets.meshes.add(arch_sign())),
                MeshMaterial3d(assets.materials.add(StandardMaterial {
                    base_color_texture: Some(assets.images.add(image)),
                    perceptual_roughness: 0.7,
                    ..default()
                })),
                at,
            ));
            for side in [-1.0, 1.0] {
                arches.push((track.offset_point(index, side * ARCH_LEGS), 3.0));
            }
        }
        for (name, at) in city.models {
            world.spawn((pack.piece(&name).drawn(), painted.clone(), at));
        }
        for moored in self.moored {
            let floating = Floating::of(track, moored);
            let drawn = pack.piece(moored.kind.floats().0).drawn();
            world.spawn((drawn, painted.clone(), floating.on_the_swell(0.0), floating));
        }
        for ferry in self.ferries {
            let drawn = pack.piece(FERRY).drawn();
            world.spawn((drawn, painted.clone(), ferry.at(0.0), *ferry));
        }
        for line in self.cable_cars {
            for car in CableCar::of(track, line) {
                let drawn = pack.piece(CABLE_CAR).drawn();
                world.spawn((drawn, painted.clone(), car.at(0.0), car));
            }
        }
        [city.taken, city.clear, arches].concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;
    use bevy::mesh::VertexAttributeValues;
    use motorust_engine::circuits::Circuit;

    /// The circuit with this theme, its track, its ground and its city.
    fn seven_hills() -> (&'static Circuit, &'static HillCity, Track, Terrain) {
        CIRCUITS
            .iter()
            .find_map(|circuit| {
                let city = circuit.scenery.themes.get::<HillCity>()?;
                let track = Track::new(&circuit.layout);
                let terrain = Terrain::new(&track, &circuit.scenery);
                Some((circuit, city, track, terrain))
            })
            .expect("a circuit has a hilly city")
    }

    fn points(mesh: MeshBuilder) -> Vec<Vec3> {
        match mesh.build().attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(points)) => {
                points.iter().map(|&point| point.into()).collect()
            }
            _ => panic!("the mesh has positions"),
        }
    }

    #[test]
    fn nothing_of_the_city_stands_on_the_lap_and_it_is_not_too_much_to_draw() {
        let (_, theme, track, terrain) = seven_hills();
        let city = theme.built(&track, &terrain);
        let squares = city.squares.len();
        assert!(squares < 320, "{squares} meshes");
        let mut corners = 0;
        for mesh in city.squares.into_values() {
            for point in points(mesh) {
                corners += 1;
                let nearest = track.nearest_at(point.xz(), point.y);
                if nearest.distance > track.wall() + 0.2 {
                    continue;
                }
                // Over it, the bridge's struts and cables; under it, its
                // truss and its beams.
                let over = point.y - track.height_beside(&nearest);
                assert!(!(-0.8..14.0).contains(&over), "{point}: {over} m over it");
            }
        }
        assert!(corners < 700_000, "{corners} corners");
    }

    #[test]
    fn its_houses_are_not_buried_and_leave_no_gap_under_them() {
        let (_, theme, track, terrain) = seven_hills();
        let mut kinds = Vec::new();
        for fronts in theme.fronts {
            let stood = plots(&track, &terrain, theme.crossings, fronts);
            assert!(!stood.is_empty(), "none along {:?}", fronts.span);
            for Plot { at, wide, .. } in stood {
                for x in [-0.45, 0.0, 0.45] {
                    let door = at * Vec3::new(x * wide, 0.0, 0.4);
                    let ground = terrain.height(door.xz()) - door.y;
                    assert!(ground < 1.3, "{ground} m of earth at {door}");
                }
                let foot = ground_under(&terrain, &at, wide, 14.0);
                assert!((-26.0..-0.7).contains(&foot), "its foot {foot} m down");
            }
            if !kinds.contains(&fronts.kind) {
                kinds.push(fronts.kind);
            }
        }
        assert_eq!(kinds.len(), 4, "{kinds:?}");
    }

    #[test]
    fn its_painted_houses_stand_wall_to_wall_with_a_shop_at_each_corner() {
        let (_, theme, track, terrain) = seven_hills();
        let lap = track.lap_length();
        let path = format!("models/{PACK}/props.bin");
        let pack =
            motorust_engine::bike::model::imported::read(motorust_engine::content::file(&path));
        let has = |name: &str| pack.meshes.iter().any(|piece| piece.name == name);
        assert!(has(CABLE_CAR) && has(START_ARCH));
        let city = theme.built(&track, &terrain);
        for (name, _) in &city.models {
            assert!(has(name), "no {name} in the pack");
        }
        let mut shops = 0;
        for fronts in theme.fronts {
            let stood = plots(&track, &terrain, theme.crossings, fronts);
            let kinds: Vec<Built> = stood.iter().map(|plot| plot.built).collect();
            for plot in &stood {
                let Built::Shop { mirrored } = plot.built else {
                    if let Built::House(house) = plot.built {
                        let share = plot.wide / HOUSES[house].wide;
                        assert!((0.9..1.1).contains(&share), "{share} times as wide");
                    }
                    continue;
                };
                shops += 1;
                // Its good side looks at the street that crosses.
                let good = plot.at.rotation * if mirrored { Vec3::NEG_X } else { Vec3::X };
                let corner = plot.at.translation + good * (plot.wide / 2.0);
                let near = streets(&track, theme.crossings)
                    .into_iter()
                    .map(|street| from_segment(corner.xz(), street))
                    .fold(f32::MAX, f32::min);
                assert!(
                    (STREET_ROOM - 1.5..STREET_ROOM + 1.5).contains(&near),
                    "{near} m"
                );
            }
            if fronts.kind == Front::Painted {
                assert!(kinds.windows(2).all(|pair| pair[0] != pair[1]), "{kinds:?}");
                // No gap but where a street crosses, or the road comes round.
                let mut gaps = 0;
                for pair in stood.windows(2) {
                    let side = |plot: &Plot, x: f32| {
                        (plot.at * Vec3::new(x * plot.wide / 2.0, 0.0, 0.0)).xz()
                    };
                    let between = [(-1.0, 1.0), (1.0, -1.0)]
                        .map(|(a, b)| side(&pair[0], a).distance(side(&pair[1], b)));
                    gaps += (between[0].min(between[1]) > 0.5) as usize;
                }
                assert!(
                    gaps <= theme.crossings.len(),
                    "{gaps} gaps in {} m",
                    fronts.span.length(lap)
                );
            }
        }
        assert!((8..=16).contains(&shops), "{shops} shops");
        let named = |start: &str| {
            let models = city.models.iter();
            models.filter(|(name, _)| name.starts_with(start)).count()
        };
        assert_eq!(
            [CHURCH, FERRY_HALL, BRIDGE_TOWER, PYRAMID, PIER_SHED].map(named),
            [1, 1, 2, 1, theme.piers.len()]
        );
        let towers = [OLD_TOWER, GLASS_TOWER].map(|(name, _)| named(name));
        assert!(towers.iter().all(|&count| count >= 3), "{towers:?} towers");
        println!("{towers:?} towers of {} models", city.models.len());
        let houses = named("hc_victorian");
        assert!(houses > 100, "{houses} houses");
    }

    #[test]
    fn its_blocks_stand_on_dry_land_clear_of_the_roads_and_of_the_landmarks() {
        let (_, theme, track, terrain) = seven_hills();
        let streets = streets(&track, theme.crossings);
        let sights: Vec<Footprint> = (theme.landmarks.iter())
            .map(|landmark| (landmark.position, landmark.kind.reach() + 3.0))
            .collect();
        let mut count = 0;
        let mut tallest = 0.0f32;
        for blocks in theme.blocks {
            for (at, size, tall, _) in block_plots(&track, &terrain, &streets, &sights, blocks) {
                let middle = (at * Vec3::new(0.0, 0.0, -size.y / 2.0)).xz();
                assert!(
                    terrain.height(middle) > SEA_LEVEL + 1.0,
                    "in the sea, {middle}"
                );
                assert!(track.distance_to_centerline(middle) > track.wall() + BLOCKS_CLEAR);
                count += 1;
                tallest = tallest.max(tall);
            }
        }
        assert!(count > 500, "{count} blocks");
        assert!(tallest > 60.0, "{tallest} m, the tallest");
    }

    #[test]
    fn the_red_bridge_stands_in_the_water_and_its_cables_hang_over_the_deck() {
        let (circuit, theme, track, terrain) = seven_hills();
        let bridge = theme.bridge.as_ref().expect("it has a red bridge");
        let lap = track.lap_length();
        let long = bridge.span.length(lap);
        // It is the stretch with a bare deck.
        assert!(
            circuit.scenery.bridges.iter().any(|deck| {
                deck.span.from == bridge.span.from && deck.span.to == bridge.span.to
            })
        );
        for along in [bridge.towers.0, bridge.towers.1] {
            let foot = track.offset_point(track.index_at(along), 0.0);
            assert!(
                terrain.height(foot) < SEA_LEVEL,
                "a tower ashore at {along} m"
            );
        }
        let hangs: Vec<f32> = (0..=100)
            .map(|k| cable_height(bridge, long, long * k as f32 / 100.0))
            .collect();
        let (low, high) = (hangs.iter()).fold((f32::MAX, f32::MIN), |(low, high), &h| {
            (low.min(h), high.max(h))
        });
        assert!(low > 0.5 && high < bridge.high, "{low} to {high} m");
        assert!(high > bridge.high - 6.0, "{high} m at the towers");
        let middle = (bridge.towers.0 + bridge.towers.1) / 2.0 - bridge.span.from;
        assert!((cable_height(bridge, long, middle) - CABLE_LOW).abs() < 0.2);
    }

    #[test]
    fn what_floats_by_the_market_is_in_the_water_and_clear_of_the_rest() {
        let (_, theme, track, terrain) = seven_hills();
        assert!(theme.moored.len() >= 8);
        let places: Vec<Vec3> = theme
            .moored
            .iter()
            .map(|moored| Floating::of(&track, moored).at.translation)
            .collect();
        for (k, (at, moored)) in places.iter().zip(theme.moored).enumerate() {
            let depth = SEA_LEVEL - terrain.height(at.xz());
            println!("{:?} at {}: {depth} m deep", moored.kind, moored.along);
            assert!(depth > 1.0, "{moored:?}: {depth} m of water");
            for ferry in theme.ferries {
                for now in 0..120 {
                    let ferry = ferry.at(5.0 * now as f32).translation;
                    assert!(ferry.distance(*at) > 40.0, "a ferry over {moored:?}");
                    let depth = SEA_LEVEL - terrain.height(ferry.xz());
                    assert!(depth > FERRY_DRAUGHT, "aground at {ferry}");
                    let away = track.distance_to_centerline(ferry.xz());
                    assert!(away > 60.0, "{away} m from the road at {ferry}");
                }
            }
            for other in &places[k + 1..] {
                assert!(at.distance(*other) > 8.0, "{moored:?} against another");
            }
        }
    }

    #[test]
    fn its_landmarks_stand_clear_of_the_road_and_the_piers_reach_the_water() {
        let (_, theme, track, terrain) = seven_hills();
        for landmark in theme.landmarks {
            let away = track.distance_to_centerline(landmark.position);
            assert!(
                away > track.wall() + 8.0,
                "{:?} {away} m from the road",
                landmark.kind
            );
            let ground = terrain.height(landmark.position);
            let ashore = ground > SEA_LEVEL + 0.5;
            assert!(
                ashore || matches!(landmark.kind, Sight::FerryHall | Sight::Fortress),
                "{:?}",
                landmark.kind
            );
        }
        for &along in theme.piers {
            let at = beside(&track, along, Side::Left, 31.0);
            let end = (at * Vec3::new(0.0, 0.0, -70.0)).xz();
            assert!(
                terrain.height(end) < SEA_LEVEL,
                "a pier ashore at {along} m"
            );
        }
    }

    #[test]
    fn a_cable_car_waits_on_the_middle_of_its_turntable() {
        let (_, theme, track, _) = seven_hills();
        let lines: Vec<_> = theme.cable_cars.iter().filter(|l| l.turntable).collect();
        assert!(!lines.is_empty());
        for line in lines {
            let at = turntable(&track, line);
            let deck = at * Vec3::new(TURNTABLE_OFF, TURNTABLE_DECK, 0.0);
            let car = &CableCar::of(&track, line)[0];
            // Waiting at the far end, halfway round.
            let round = 2.0 * (car.long() / CAR_SPEED + CAR_WAITS);
            let stopped = car.at((0.49 - car.phase) * round);
            let off = stopped.translation - deck;
            assert!(off.length() < 0.15, "{off} m off its middle");
            // The railings are 107 to 149 degrees apart from the shelter's
            // way, and the car goes between them.
            let ahead = at.rotation.inverse() * (stopped.rotation * Vec3::Z);
            let (sin, cos) = 128f32.to_radians().sin_cos();
            let lined = ahead.dot(Vec3::new(cos, 0.0, sin)).abs();
            assert!(lined > 0.99, "{ahead} is not between its railings");
            // Clear of the road's wall, its shelter on the other side.
            let away = track.distance_to_centerline(deck.xz());
            assert!(away - TURNTABLE_OUT > track.wall() + 0.2, "{away} m away");
            let shelter = track.distance_to_centerline((at * Vec3::new(-4.0, 0.0, 0.0)).xz());
            assert!(shelter > away + 2.0, "its shelter {shelter} m away");
        }
    }

    #[test]
    fn its_street_lamps_stand_past_the_walls_clear_of_the_cars_and_the_rails() {
        let (_, theme, track, _) = seven_hills();
        let lap = track.lap_length();
        let mut lamps = 0;
        for row in theme.lamps {
            for (along, _) in in_row(&track, theme.crossings, row, 1.1) {
                lamps += 1;
                let index = track.index_at(along);
                let foot = beside(&track, along, row.side, row.lateral).translation;
                let off = track.distance_to_centerline(foot.xz());
                assert!(off > track.wall_at(index) + 1.0, "{off} m at {along}");
                let beside_it =
                    |span: Span, side: Side| side == row.side && span.contains(along, lap);
                for cars in theme.parked {
                    let apart = (cars.lateral - row.lateral).abs();
                    assert!(!beside_it(cars.span, cars.side) || apart > 1.6, "{along}");
                }
                for line in theme.cable_cars {
                    let apart = (line.lateral - row.lateral).abs();
                    assert!(!beside_it(line.span, line.side) || apart > 1.9, "{along}");
                    if line.turntable {
                        let at = turntable(&track, line).translation;
                        assert!(at.distance(foot) > TURNTABLE_OUT + 1.5, "{along}");
                    }
                }
            }
        }
        assert!((70..160).contains(&lamps), "{lamps}");
    }

    #[test]
    fn its_flower_beds_follow_the_winding_street_and_look_at_it() {
        let (_, theme, track, _) = seven_hills();
        for beds in theme.flower_beds {
            let places = bed_places(&track, beds);
            assert!((90..180).contains(&places.len()), "{} beds", places.len());
            for at in places {
                let half = FLOWER_BED.1 / 2.0;
                for x in [-half.x, 0.0, half.x] {
                    let brick = (at * Vec3::new(x, 0.0, half.y)).xz();
                    let away = track.distance_to_centerline(brick);
                    assert!(away > track.wall() + 0.8, "{away} m from the road");
                }
                let nearer = track.distance_to_centerline((at * Vec3::Z).xz());
                let farther = track.distance_to_centerline((at * Vec3::NEG_Z).xz());
                assert!(nearer < farther, "its back to the road at {at:?}");
                assert!((at.rotation * Vec3::Y).y > 0.9, "it leans at {at:?}");
            }
        }
    }

    #[test]
    fn its_cypresses_grow_on_dry_land_clear_of_the_rest() {
        let (_, theme, track, terrain) = seven_hills();
        let city = theme.built(&track, &terrain);
        let wanted: u32 = theme.cypresses.iter().map(|grove| grove.count).sum();
        let grown: Vec<Vec3> = (city.models.iter())
            .filter(|(name, _)| name == CYPRESS)
            .map(|(_, at)| at.translation)
            .collect();
        for grove in theme.cypresses {
            let middle = beside(&track, grove.along, grove.side, grove.lateral);
            let here = (grown.iter())
                .filter(|at| at.xz().distance(middle.translation.xz()) <= grove.reach)
                .count();
            println!("grove at {}: {here} of {}", grove.along, grove.count);
        }
        assert!(
            grown.len() as u32 * 10 >= wanted * 8,
            "{} of {wanted}",
            grown.len()
        );
        for at in &grown {
            assert!(at.y > SEA_LEVEL + 0.5, "in the water at {at}");
            let away = track.distance_to_centerline(at.xz());
            assert!(away > track.wall() + 6.0, "{away} m from the road");
        }
    }

    #[test]
    fn its_cable_cars_run_up_and_down_beside_the_wall() {
        let (_, theme, track, _) = seven_hills();
        assert!(!theme.cable_cars.is_empty());
        for line in theme.cable_cars {
            for car in CableCar::of(&track, line) {
                let round = 2.0 * (car.long() / CAR_SPEED + CAR_WAITS);
                let mut before: Option<Vec3> = None;
                let mut climbed = (f32::MAX, f32::MIN);
                for k in 0..=400 {
                    let at = car.at(round * k as f32 / 400.0).translation;
                    let away = track.distance_to_centerline(at.xz());
                    assert!(away > track.wall() + 1.6, "{away} m from the middle");
                    let ran = before.map_or(0.0, |before| before.distance(at));
                    assert!(ran < 2.0 * CAR_SPEED * round / 400.0, "it jumps {ran} m");
                    before = Some(at);
                    climbed = (climbed.0.min(at.y), climbed.1.max(at.y));
                }
                assert!(climbed.1 - climbed.0 > 20.0, "it climbs {climbed:?}");
            }
        }
    }

    #[test]
    fn its_walls_are_painted_white_with_windows_in_them() {
        for wall in [Wall::Flats, Wall::Offices] {
            let image = wall_image(wall);
            assert!(image.texture_descriptor.mip_level_count > 6);
            let data = image.data.expect("it is painted");
            let first = &data[..(TEXELS * TEXELS * 4) as usize];
            let light = first.chunks(4).filter(|p| p[0] > 230).count();
            let dark = first.chunks(4).filter(|p| p[0] < 130).count();
            let all = (TEXELS * TEXELS) as usize;
            assert!(
                light > all / 5 && dark > all / 8,
                "{light} and {dark} of {all}"
            );
        }
    }
}
