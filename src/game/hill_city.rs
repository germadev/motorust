//! What stands round Siete Colinas ([`HillCity`]), a road circuit through a
//! sunny, hilly city by a bay: its rows of painted houses with their bay
//! windows, its blocks of flats and its shops, its towers, the streets that
//! cross the lap's, the cable cars that climb beside it, the cars parked
//! along it, the red suspension bridge, the piers with their sheds, the
//! market's stalls, the beds of hydrangeas down the winding street, and its
//! landmarks.
//!
//! All of it is built in code, for now: the models to come are listed in
//! `docs/seven-hills-props.md`. A city of thousands of faces, it is put in
//! the world as a mesh or two for each square of [`SQUARE`] metres.
//!
//! What moves ([`HillCityPlugin`]): the cable cars.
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
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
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
    /// The beds of flowers beside the lap.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub flower_beds: &'static [Beds],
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
}

/// Things in a row beside the lap, `every` so many metres, some left out.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parked {
    pub span: Span,
    pub side: Side,
    pub lateral: f32,
    pub every: f32,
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
            Sight::Fortress => 46.0,
        }
    }
}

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
/// The parked cars' paint.
const CAR_PAINTS: [Color; 8] = [
    Color::srgb(0.85, 0.84, 0.8),
    Color::srgb(0.62, 0.64, 0.66),
    Color::srgb(0.16, 0.17, 0.19),
    Color::srgb(0.55, 0.16, 0.13),
    Color::srgb(0.25, 0.36, 0.5),
    Color::srgb(0.42, 0.5, 0.42),
    Color::srgb(0.75, 0.66, 0.46),
    Color::srgb(0.36, 0.38, 0.4),
];
/// The hydrangeas'.
const BLOOMS: [Color; 5] = [
    Color::srgb(0.78, 0.5, 0.62),
    Color::srgb(0.55, 0.58, 0.79),
    Color::srgb(0.88, 0.86, 0.85),
    Color::srgb(0.7, 0.42, 0.55),
    Color::srgb(0.66, 0.6, 0.8),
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
    let index = track.index_at(along);
    let middle = track.surface_point(index, 0.0);
    let at = track.offset_point(index, side.sign() * lateral);
    let to_road = (middle.xz() - at).normalize_or(Vec2::Y);
    Transform::from_xyz(at.x, street(track, index, side.sign(), lateral), at.y)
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

/// A narrow painted house of three floors, `wide` across, `n` its number.
fn painted_house(site: &mut Site, wide: f32, foot: f32, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(37) + k);
    let paint = pick(&PAINTS, r(1));
    let trim = TRIM.mix(&paint, 0.12);
    let deep = 13.0;
    let floor = 3.3;
    let high = 3.0 * floor + 0.9 + 0.7 * r(2);
    let half = wide / 2.0;
    site.plain(
        Vec3::new(-half, foot, -deep),
        Vec3::new(half, high, 0.0),
        paint,
    );
    // Windows down its sides, seen where a street crosses.
    for side in [-1.0, 1.0] {
        let x = side * (half + 0.03);
        site.tiled(
            [
                Vec3::new(x, 0.6, -deep + 0.3),
                Vec3::new(x, 0.6, -0.3),
                Vec3::new(x, 0.6 + 3.0 * 3.2, -0.3),
                Vec3::new(x, 0.6 + 3.0 * 3.2, -deep + 0.3),
            ],
            Vec3::X * side,
            paint,
            Wall::Flats,
        );
    }
    // Which half the bays are on; the door and the single windows on the
    // other.
    let bays = if r(3) < 0.5 { -1.0 } else { 1.0 };
    let bay_at = bays * half * 0.42;
    let door_at = -bays * half * 0.5;
    let bay_half = half * 0.44;
    let out = 1.05;
    // The garage under the bays, dark, and the front door up its steps.
    site.quad(
        [
            Vec3::new(bay_at - bay_half, 0.0, 0.05),
            Vec3::new(bay_at + bay_half, 0.0, 0.05),
            Vec3::new(bay_at + bay_half, 2.4, 0.05),
            Vec3::new(bay_at - bay_half, 2.4, 0.05),
        ],
        Vec3::Z,
        paint.mix(&Color::srgb(0.3, 0.27, 0.24), 0.65),
    );
    for step in 0..4 {
        let k = step as f32;
        site.plain(
            Vec3::new(door_at - 0.9, foot, 0.0),
            Vec3::new(door_at + 0.9, 1.15 - 0.28 * k, 0.45 * (k + 1.0)),
            CONCRETE,
        );
    }
    site.quad(
        [
            Vec3::new(door_at - 0.65, 1.15, 0.06),
            Vec3::new(door_at + 0.65, 1.15, 0.06),
            Vec3::new(door_at + 0.65, 3.5, 0.06),
            Vec3::new(door_at - 0.65, 3.5, 0.06),
        ],
        Vec3::Z,
        pick(&PAINTS, r(4)).mix(&Color::srgb(0.25, 0.12, 0.1), 0.6),
    );
    // Over the door, a little roof on two posts.
    site.floating(
        Vec3::new(door_at - 1.0, 3.6, 0.0),
        Vec3::new(door_at + 1.0, 3.9, 1.0),
        trim,
    );
    // The bays, a floor over another.
    let round = r(5) < 0.3;
    let (low, top) = (2.75, high + if round { 1.6 } else { 0.0 });
    if round {
        site.round(
            Vec3::new(bay_at, low, -0.3),
            (bay_half * 1.05, bay_half * 1.05),
            top - low,
            8,
            paint,
        );
        site.round(
            Vec3::new(bay_at, top, -0.3),
            (bay_half * 1.25, 0.0),
            3.6,
            8,
            Color::srgb(0.36, 0.37, 0.4),
        );
    } else {
        site.floating(
            Vec3::new(bay_at - bay_half, low, 0.0),
            Vec3::new(bay_at + bay_half, top - 0.5, out),
            paint,
        );
    }
    let front = if round { bay_half * 0.97 - 0.3 } else { out };
    for storey in 1..3 {
        let middle = storey as f32 * floor + 1.75;
        let pane = Vec2::new(bay_half * 0.62, 1.9);
        if round {
            for turn in [-1.0f32, 0.0, 1.0] {
                let turn = turn * TAU / 8.0;
                let facing = Vec3::new(turn.sin(), 0.0, turn.cos());
                let at = Vec3::new(bay_at, middle, -0.3) + facing * bay_half * 0.97;
                site.window(at, Vec2::new(bay_half * 0.5, 1.9), facing);
            }
        } else {
            for side in [-0.5, 0.5] {
                let at = Vec3::new(bay_at + side * bay_half, middle, front);
                site.window(at, pane, Vec3::Z);
            }
            for side in [-1.0, 1.0] {
                let at = Vec3::new(bay_at + side * bay_half, middle, out / 2.0);
                site.window(at, Vec2::new(0.55, 1.9), Vec3::X * side);
            }
            // A band of trim between its floors.
            site.floating(
                Vec3::new(bay_at - bay_half - 0.12, middle - 1.75, 0.0),
                Vec3::new(bay_at + bay_half + 0.12, middle - 1.5, out + 0.12),
                trim,
            );
        }
        let at = Vec3::new(door_at, middle, 0.0);
        site.window(at, Vec2::new(1.05, 1.9), Vec3::Z);
    }
    // Its top: a cornice, or a gable to the street.
    if r(6) < 0.5 {
        site.floating(
            Vec3::new(-half, high - 0.1, -deep * 0.2),
            Vec3::new(half, high + 0.75, out + 0.45),
            trim,
        );
    } else {
        let slate = Color::srgb(0.42, 0.42, 0.43).mix(&paint, 0.15);
        site.gable(
            Vec3::new(-half, high, -deep),
            Vec3::new(half, high, 0.35),
            wide * 0.42,
            slate,
            paint.mix(&TRIM, 0.35),
        );
        site.window(
            Vec3::new(0.0, high + wide * 0.15, 0.35),
            Vec2::new(1.0, 1.3),
            Vec3::Z,
        );
        site.floating(
            Vec3::new(-half, high - 0.2, 0.0),
            Vec3::new(half, high + 0.1, 0.5),
            trim,
        );
    }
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

/// A villa of two floors under a roof of tiles.
fn villa(site: &mut Site, wide: f32, foot: f32, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(47) + k);
    let paint = pick(&PAINTS, r(1)).mix(&Color::srgb(0.93, 0.89, 0.8), 0.6);
    let half = wide / 2.0;
    let deep = 10.0;
    let high = 6.6;
    site.plain(
        Vec3::new(-half, foot, -deep),
        Vec3::new(half, high, 0.0),
        paint,
    );
    site.gable(
        Vec3::new(-half - 0.6, high, -deep - 0.6),
        Vec3::new(half + 0.6, high, 0.6),
        2.6,
        TILES,
        paint,
    );
    for x in [-0.6, 0.0, 0.6] {
        site.window(Vec3::new(x * half, 4.9, 0.0), Vec2::new(1.2, 1.6), Vec3::Z);
        if x != 0.0 {
            site.window(Vec3::new(x * half, 1.7, 0.0), Vec2::new(1.6, 1.8), Vec3::Z);
        }
    }
    site.quad(
        [
            Vec3::new(-0.7, 0.0, 0.06),
            Vec3::new(0.7, 0.0, 0.06),
            Vec3::new(0.7, 2.4, 0.06),
            Vec3::new(-0.7, 2.4, 0.06),
        ],
        Vec3::Z,
        Color::srgb(0.33, 0.24, 0.18),
    );
    site.floating(
        Vec3::new(-half * 0.8, 3.2, 0.0),
        Vec3::new(half * 0.8, 3.45, 1.4),
        paint.mix(&Color::srgb(0.5, 0.4, 0.3), 0.3),
    );
}

/// Where a building of a row stands: its frame, how wide it is and its
/// number.
fn plots(
    track: &Track,
    terrain: &Terrain,
    crossings: &[Crossing],
    fronts: &Fronts,
) -> Vec<(Transform, f32, u32)> {
    let lap = track.lap_length();
    let (least, most, gap, deep) = match fronts.kind {
        Front::Painted => (7.2, 8.6, 0.0, 13.0),
        Front::Flats => (13.0, 20.0, 0.0, 14.0),
        Front::Offices => (24.0, 32.0, 3.0, 24.0),
        Front::Villas => (11.0, 14.0, 9.0, 10.0),
    };
    let length = fronts.span.length(lap);
    let seed = fronts.span.from as u32 * 7 + (fronts.side.sign() > 0.0) as u32 * 5003;
    let (mut into, mut n) = (0.0, seed);
    let mut stood = Vec::new();
    loop {
        n += 1;
        let wide = least + (most - least) * random01(n.wrapping_mul(29));
        if into + wide > length {
            return stood;
        }
        let along = (fronts.span.from + into + wide / 2.0).rem_euclid(lap);
        let apart = from_crossing(crossings, along, lap) - wide / 2.0;
        if apart < STREET_ROOM {
            into += 1.5;
            continue;
        }
        into += wide + gap;
        let mut at = beside(track, along, fronts.side, fronts.lateral);
        // Among gardens, on the ground there is.
        if fronts.kind == Front::Villas {
            at.translation.y = [-0.45, 0.0, 0.45]
                .map(|x| terrain.height((at * Vec3::new(x * wide, 0.0, 0.0)).xz()))
                .into_iter()
                .fold(f32::MIN, f32::max);
        }
        // Not where the road, or another stretch of it, comes round behind.
        let clear = [(-0.5, 0.0), (0.5, 0.0), (-0.5, -1.0), (0.5, -1.0)]
            .iter()
            .all(|(x, z)| {
                let corner = (at * Vec3::new(x * wide, 0.0, z * deep)).xz();
                track.distance_to_centerline(corner) > fronts.lateral - 1.5
            });
        if clear {
            stood.push((at, wide, n));
        }
    }
}

fn build_fronts(
    city: &mut City,
    track: &Track,
    terrain: &Terrain,
    crossings: &[Crossing],
    fronts: &Fronts,
    kept: &[Footprint],
) {
    for (at, wide, n) in plots(track, terrain, crossings, fronts) {
        let deep = if fronts.kind == Front::Offices {
            24.0
        } else {
            14.0
        };
        // (Round the landmarks, and round a corner's first building.)
        let middle = (at * Vec3::new(0.0, 0.0, -deep / 2.0)).xz();
        if (kept.iter()).any(|&(sight, room)| sight.distance(middle) < room + wide / 2.0) {
            continue;
        }
        let foot = ground_under(terrain, &at, wide, deep);
        let mut site = city.site(at);
        match fronts.kind {
            Front::Painted => painted_house(&mut site, wide, foot, n),
            Front::Flats => flats(&mut site, wide, foot, n),
            Front::Villas => villa(&mut site, wide, foot, n),
            Front::Offices => {
                let high = 30.0 + 75.0 * random01(n.wrapping_mul(53)).powi(2);
                offices(&mut site, wide, deep, foot, high, n);
            }
        }
        city.taken.push((middle, wide.max(deep) * 0.75));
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

/// A parked car, `n` its number: +Z ahead, on its wheels at the frame's
/// height.
fn parked_car(site: &mut Site, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(67) + k);
    let paint = pick(&CAR_PAINTS, r(1));
    let van = r(2) < 0.25;
    let (length, waist, top) = if van {
        (4.6, 1.15, 2.0)
    } else {
        (4.7, 0.92, 1.42)
    };
    let (half, wide) = (length / 2.0, 0.88);
    site.floating(
        Vec3::new(-wide, 0.28, -half),
        Vec3::new(wide, waist, half),
        paint,
    );
    // Its cabin: glass, narrower to its roof, which is painted.
    let (back, front) = if van {
        (-half + 0.1, half - 0.9)
    } else {
        (-half + 0.9, half - 1.5)
    };
    let slope = if van { 0.25 } else { 0.6 };
    let glass = Color::srgb(0.2, 0.25, 0.3);
    let foot = [(-wide, back), (wide, back), (wide, front), (-wide, front)];
    let roof = [
        (-wide + 0.17, back + slope),
        (wide - 0.17, back + slope),
        (wide - 0.17, front - slope),
        (-wide + 0.17, front - slope),
    ];
    let low = foot.map(|(x, z)| Vec3::new(x, waist, z));
    let high = roof.map(|(x, z)| Vec3::new(x, top, z));
    for (k, facing) in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X]
        .into_iter()
        .enumerate()
    {
        let next = (k + 1) % 4;
        site.quad(
            [low[k], low[next], high[next], high[k]],
            facing + Vec3::Y * 0.3,
            glass,
        );
    }
    site.quad(high, Vec3::Y, paint);
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let z = z * (half - 0.85);
        site.floating(
            Vec3::new(x * wide - 0.12, 0.0, z - 0.32),
            Vec3::new(x * wide + 0.12, 0.62, z + 0.32),
            Color::srgb(0.09, 0.09, 0.1),
        );
        let (color, at) = match z > 0.0 {
            true => (Color::srgb(0.92, 0.9, 0.82), half + 0.01),
            false => (Color::srgb(0.5, 0.1, 0.08), -half - 0.01),
        };
        let x = x * (wide - 0.22);
        site.quad(
            [
                Vec3::new(x - 0.15, waist - 0.35, at),
                Vec3::new(x + 0.15, waist - 0.35, at),
                Vec3::new(x + 0.15, waist - 0.13, at),
                Vec3::new(x - 0.15, waist - 0.13, at),
            ],
            Vec3::Z * at,
            color,
        );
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

/// A stall of the market's: a counter of fish on ice under a striped
/// awning.
fn stall(site: &mut Site, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(73) + k);
    let stripes = [
        Color::srgb(0.24, 0.4, 0.55),
        Color::srgb(0.62, 0.25, 0.2),
        Color::srgb(0.28, 0.45, 0.4),
    ];
    let color = pick(&stripes, r(1));
    let wood = Color::srgb(0.5, 0.38, 0.27);
    site.plain(Vec3::new(-2.6, 0.0, -0.6), Vec3::new(2.6, 0.95, 0.6), wood);
    site.plain(
        Vec3::new(-2.5, 0.95, -0.5),
        Vec3::new(2.5, 1.05, 0.5),
        Color::srgb(0.86, 0.9, 0.92),
    );
    for k in 0..5 {
        let x = -2.0 + k as f32;
        let catch = [
            Color::srgb(0.7, 0.33, 0.22),
            Color::srgb(0.6, 0.65, 0.68),
            Color::srgb(0.76, 0.52, 0.4),
        ];
        site.plain(
            Vec3::new(x - 0.38, 1.05, -0.35),
            Vec3::new(x + 0.38, 1.2, 0.35),
            pick(&catch, r(10 + k)),
        );
    }
    for x in [-2.7, 2.7] {
        site.beam(
            Vec3::new(x, 0.0, -1.3),
            Vec3::new(x, 3.4, -1.3),
            0.12,
            0.12,
            TRIM,
        );
        site.beam(
            Vec3::new(x, 0.0, 1.1),
            Vec3::new(x, 2.6, 1.1),
            0.12,
            0.12,
            TRIM,
        );
    }
    let count = 10;
    for k in 0..count {
        let at = |k: u32| -3.0 + 6.0 * k as f32 / count as f32;
        let color = if k % 2 == 0 { color } else { TRIM };
        for facing in [Vec3::Y, Vec3::NEG_Y] {
            site.quad(
                [
                    Vec3::new(at(k), 3.45, -1.5),
                    Vec3::new(at(k + 1), 3.45, -1.5),
                    Vec3::new(at(k + 1), 2.55, 1.6),
                    Vec3::new(at(k), 2.55, 1.6),
                ],
                facing,
                color,
            );
        }
        site.quad(
            [
                Vec3::new(at(k), 2.55, 1.6),
                Vec3::new(at(k + 1), 2.55, 1.6),
                Vec3::new(at(k + 1), 2.2, 1.62),
                Vec3::new(at(k), 2.2, 1.62),
            ],
            Vec3::Z,
            color,
        );
    }
}

/// A round bush of flat facets at `at`, `out` metres round.
fn bush(site: &mut Site, at: Vec3, out: f32, color: Color) {
    let rings = [(-0.35, 0.75), (0.35, 0.95), (0.85, 0.5)];
    for pair in rings.windows(2) {
        let ((low, wide), (high, narrow)) = (pair[0], pair[1]);
        site.round(
            at + Vec3::Y * low * out,
            (wide * out, narrow * out),
            (high - low) * out,
            6,
            color,
        );
    }
}

fn build_beds(city: &mut City, track: &Track, beds: &Beds) {
    let sign = beds.side.sign();
    let hedge = Color::srgb(0.25, 0.36, 0.2);
    let every = 1.9;
    for (k, along) in along_span(track, beds.span, every).into_iter().enumerate() {
        let index = track.index_at(along);
        for (row, lateral) in [beds.from, (beds.from + beds.to) / 2.0, beds.to]
            .into_iter()
            .enumerate()
        {
            let point = track.offset_point(index, sign * lateral);
            // (Inside a bend, the other side of it is near.)
            if track.distance_to_centerline(point) < lateral - 0.6 {
                continue;
            }
            let n = (k * 3 + row) as u32 + beds.span.from as u32 * 11;
            let r = |k: u32| random01(n.wrapping_mul(79) + k);
            let out = 0.75 + 0.35 * r(1);
            let color = match r(2) < 0.72 {
                true => {
                    // The same colour a few in a row.
                    let run = random01((k / 5 * 3 + row) as u32 + beds.span.from as u32);
                    pick(&BLOOMS, run)
                }
                false => hedge,
            };
            let height = street(track, index, sign, lateral);
            let mut site = city.site(Transform::from_xyz(
                point.x,
                height + 0.35 + 0.2 * row as f32,
                point.y,
            ));
            bush(&mut site, Vec3::ZERO, out, color);
        }
    }
}

/// A pier's shed, over the water: its deck on piles from the shore out,
/// its great front to the road.
fn pier(site: &mut Site, n: u32) {
    const HALF: f32 = 13.0;
    const LONG: f32 = 78.0;
    let paint = [
        Color::srgb(0.86, 0.83, 0.75),
        Color::srgb(0.76, 0.79, 0.78),
        Color::srgb(0.84, 0.77, 0.66),
    ];
    let paint = pick(&paint, random01(n.wrapping_mul(83)));
    let trim = Color::srgb(0.42, 0.52, 0.55);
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
    site.plain(
        Vec3::new(-HALF, 0.0, -LONG),
        Vec3::new(HALF, 7.5, -3.0),
        paint,
    );
    site.gable(
        Vec3::new(-HALF - 0.5, 7.5, -LONG - 0.5),
        Vec3::new(HALF + 0.5, 7.5, -3.0),
        3.4,
        Color::srgb(0.5, 0.5, 0.49),
        paint,
    );
    // Its front stands over its roof, stepped, a great arched door in it.
    site.plain(
        Vec3::new(-HALF - 1.0, 0.0, -3.4),
        Vec3::new(HALF + 1.0, 9.0, -1.0),
        paint,
    );
    site.plain(
        Vec3::new(-HALF * 0.62, 9.0, -3.4),
        Vec3::new(HALF * 0.62, 12.6, -1.0),
        paint,
    );
    site.floating(
        Vec3::new(-HALF - 1.3, 8.6, -3.6),
        Vec3::new(HALF + 1.3, 9.3, -0.7),
        trim,
    );
    site.floating(
        Vec3::new(-HALF * 0.62 - 0.3, 12.3, -3.6),
        Vec3::new(HALF * 0.62 + 0.3, 13.0, -0.7),
        trim,
    );
    let (door, spring) = (4.6, 4.6);
    let dark = Color::srgb(0.24, 0.28, 0.3);
    site.quad(
        [
            Vec3::new(-door, 0.0, -0.95),
            Vec3::new(door, 0.0, -0.95),
            Vec3::new(door, spring, -0.95),
            Vec3::new(-door, spring, -0.95),
        ],
        Vec3::Z,
        dark,
    );
    for k in 0..8 {
        let at = |k: u32| {
            let turn = PI * k as f32 / 8.0;
            Vec3::new(-door * turn.cos(), spring + 0.75 * door * turn.sin(), -0.95)
        };
        let middle = Vec3::new(0.0, spring, -0.95);
        site.quad([middle, at(k), at(k + 1), middle], Vec3::Z, dark);
        site.beam(
            at(k) + Vec3::Z * 0.1,
            at(k + 1) + Vec3::Z * 0.1,
            0.5,
            0.5,
            trim,
        );
    }
    for x in [-9.6, 9.6] {
        site.window(Vec3::new(x, 4.2, -1.0), Vec2::new(4.2, 4.4), Vec3::Z);
    }
    for side in [-1.0, 1.0] {
        for k in 0..8 {
            let at = Vec3::new(side * HALF, 4.6, -10.0 - 9.0 * k as f32);
            site.window(at, Vec2::new(5.0, 2.6), Vec3::X * side);
        }
    }
    site.beam(
        Vec3::new(0.0, 13.0, -2.2),
        Vec3::new(0.0, 19.0, -2.2),
        0.18,
        0.18,
        TRIM,
    );
}

/// How far from the lap's middle the bridge's cables hang and its towers'
/// legs stand (m), past its walls, how thick the legs are, and every how
/// many metres a hanger comes down.
const CABLE_OUT: f32 = 2.6;
const LEG: f32 = 4.2;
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

/// The bridge: its two towers, each of two stepped legs joined over the
/// road, its cables, its hangers, and the truss that stiffens its deck.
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
        let mut site = city.site(frame);
        let steps = [
            (ground, 0.36, 1.0),
            (0.36, 0.6, 0.86),
            (0.6, 0.82, 0.72),
            (0.82, 1.0, 0.58),
        ];
        for side in [-1.0, 1.0] {
            // A pier of concrete in the water, a fender round it.
            let across = side * (out + 0.6);
            site.plain(
                Vec3::new(-7.0, ground, across - 5.0),
                Vec3::new(7.0, SEA_LEVEL + 5.0 - road.y, across + 5.0),
                CONCRETE,
            );
            for (k, (from, to, share)) in steps.into_iter().enumerate() {
                let from = if k == 0 { from } else { from * bridge.high };
                let half = Vec2::new(LEG * 0.72, LEG * 0.5) * share;
                site.plain(
                    Vec3::new(-half.x, from, across - half.y),
                    Vec3::new(half.x, to * bridge.high, across + half.y),
                    BRIDGE_RED,
                );
                // Ribs up its faces.
                for x in [-0.45, 0.45] {
                    for face in [-1.0, 1.0] {
                        let z = across + face * (half.y + 0.12);
                        let low = if k == 0 {
                            SEA_LEVEL + 5.0 - road.y
                        } else {
                            from
                        };
                        site.beam(
                            Vec3::new(x * half.x, low, z),
                            Vec3::new(x * half.x, to * bridge.high - 0.6, z),
                            0.5,
                            0.3,
                            BRIDGE_RED.mix(&Color::BLACK, 0.1),
                        );
                    }
                }
            }
            // A cap, and a lamp.
            site.plain(
                Vec3::new(-1.3, bridge.high, across - 1.0),
                Vec3::new(1.3, bridge.high + 1.6, across + 1.0),
                BRIDGE_RED,
            );
        }
        // The struts between its legs, over the road, with stepped corners.
        for (at, deep) in [(0.35, 5.2), (0.59, 4.4), (0.81, 3.8), (0.985, 3.4)] {
            let top = at * bridge.high;
            let half = 2.0 * (1.2 - 0.6 * at);
            site.floating(
                Vec3::new(-half, top - deep, -out),
                Vec3::new(half, top, out),
                BRIDGE_RED,
            );
            for side in [-1.0, 1.0] {
                for (reach, down) in [(3.6, 1.1), (1.9, 2.3)] {
                    let (a, b) = (side * (out - reach), side * out);
                    site.floating(
                        Vec3::new(-half * 0.9, top - deep - down, a.min(b)),
                        Vec3::new(half * 0.9, top - deep, a.max(b)),
                        BRIDGE_RED,
                    );
                }
            }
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
    let mut site = city.site(at);
    match landmark.kind {
        Sight::Church => church(&mut site, foot),
        Sight::Pyramid => pyramid(&mut site, foot),
        Sight::FerryHall => ferry_hall(&mut site, foot),
        Sight::Lookout => lookout(&mut site, foot),
        Sight::Rotunda => rotunda(&mut site, foot),
        Sight::Ballpark => ballpark(&mut site, foot),
        Sight::Fortress => fortress(&mut site, foot),
    }
}

fn church(site: &mut Site, foot: f32) {
    let stone = Color::srgb(0.88, 0.86, 0.81);
    let shade = Color::srgb(0.7, 0.68, 0.64);
    let slate = Color::srgb(0.5, 0.52, 0.54);
    site.plain(
        Vec3::new(-7.5, foot, -34.0),
        Vec3::new(7.5, 14.0, 0.0),
        stone,
    );
    site.gable(
        Vec3::new(-8.0, 14.0, -34.4),
        Vec3::new(8.0, 14.0, 0.4),
        6.0,
        slate,
        stone,
    );
    for side in [-1.0, 1.0] {
        let x = side * 9.0;
        site.plain(
            Vec3::new(x - 3.2, foot, -5.4),
            Vec3::new(x + 3.2, 24.0, 1.0),
            stone,
        );
        site.floating(
            Vec3::new(x - 3.5, 23.6, -5.7),
            Vec3::new(x + 3.5, 24.5, 1.3),
            shade,
        );
        // The belfry, and its spire between four pinnacles.
        site.plain(
            Vec3::new(x - 2.6, 24.5, -4.8),
            Vec3::new(x + 2.6, 30.0, 0.4),
            stone,
        );
        site.round(Vec3::new(x, 30.0, -2.2), (3.0, 0.0), 17.0, 8, stone);
        for (dx, dz) in [(-2.4, -4.6), (2.4, -4.6), (-2.4, 0.2), (2.4, 0.2)] {
            site.round(Vec3::new(x + dx, 30.0, dz), (0.7, 0.0), 4.2, 4, shade);
        }
        for high in [8.0, 14.5, 20.0] {
            site.window(Vec3::new(x, high, 1.0), Vec2::new(1.3, 3.6), Vec3::Z);
        }
        site.window(Vec3::new(x, 27.2, 0.4), Vec2::new(1.6, 3.6), Vec3::Z);
        for k in 0..6 {
            let at = Vec3::new(side * 7.5, 7.5, -8.5 - 4.4 * k as f32);
            site.window(at, Vec2::new(1.5, 6.0), Vec3::X * side);
        }
    }
    // Three doors under a rose window, up wide steps.
    for x in [-4.2, 0.0, 4.2] {
        let wide = if x == 0.0 { 1.4 } else { 1.1 };
        site.quad(
            [
                Vec3::new(x - wide, 1.4, 0.45),
                Vec3::new(x + wide, 1.4, 0.45),
                Vec3::new(x + wide, 5.4, 0.45),
                Vec3::new(x - wide, 5.4, 0.45),
            ],
            Vec3::Z,
            Color::srgb(0.32, 0.22, 0.16),
        );
    }
    site.beam(
        Vec3::new(0.0, 10.5, -0.1),
        Vec3::new(0.0, 10.5, 0.5),
        5.2,
        5.2,
        shade,
    );
    site.window(Vec3::new(0.0, 10.5, 0.5), Vec2::new(3.6, 3.6), Vec3::Z);
    for step in 0..5 {
        let k = step as f32;
        site.plain(
            Vec3::new(-12.5, foot, 0.0),
            Vec3::new(12.5, 1.4 - 0.28 * k, 2.0 + 0.7 * k),
            CONCRETE,
        );
    }
}

fn pyramid(site: &mut Site, foot: f32) {
    let stone = Color::srgb(0.87, 0.86, 0.83);
    const HIGH: f32 = 168.0;
    const HALF: f32 = 17.0;
    site.plain(
        Vec3::new(-HALF - 1.0, foot, -HALF - 1.0),
        Vec3::new(HALF + 1.0, 7.0, HALF + 1.0),
        stone.mix(&Color::BLACK, 0.25),
    );
    // Four faces of windows, in pieces, plain at its tip.
    let out = |high: f32| HALF * (1.0 - high / HIGH).max(0.0) + 0.2;
    let levels = [7.0, 40.0, 75.0, 108.0, 136.0, HIGH];
    for pair in levels.windows(2) {
        let (low, high) = (pair[0], pair[1]);
        let wall = if high == HIGH {
            Wall::Plain
        } else {
            Wall::Offices
        };
        for facing in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
            let across = Vec3::Y.cross(facing);
            let at = |high: f32, side: f32| {
                facing * out(high) + across * side * out(high) + Vec3::Y * high
            };
            site.tiled(
                [at(low, -1.0), at(low, 1.0), at(high, 1.0), at(high, -1.0)],
                facing,
                stone,
                wall,
            );
        }
    }
    // Two fins up its sides.
    for side in [-1.0, 1.0] {
        site.beam(
            Vec3::new(side * out(88.0), 88.0, 0.0),
            Vec3::new(side * (out(136.0) + 1.6), 138.0, 0.0),
            4.0,
            3.4,
            stone,
        );
    }
}

fn ferry_hall(site: &mut Site, foot: f32) {
    let stone = Color::srgb(0.8, 0.79, 0.75);
    let shade = Color::srgb(0.66, 0.65, 0.62);
    site.plain(
        Vec3::new(-36.0, foot - 5.0, -26.0),
        Vec3::new(36.0, 0.0, 9.0),
        CONCRETE,
    );
    site.plain(
        Vec3::new(-32.0, 0.0, -20.0),
        Vec3::new(32.0, 11.0, 0.0),
        stone,
    );
    site.floating(
        Vec3::new(-32.6, 10.6, -20.6),
        Vec3::new(32.6, 11.8, 0.6),
        shade,
    );
    for k in 0..13 {
        let x = -28.8 + 4.8 * k as f32;
        if x.abs() < 4.0 {
            continue;
        }
        site.window(Vec3::new(x, 3.6, 0.0), Vec2::new(3.0, 5.2), Vec3::Z);
        site.window(Vec3::new(x, 8.6, 0.0), Vec2::new(3.0, 1.8), Vec3::Z);
    }
    // Its tower: a tall shaft, a clock on each face, and three little
    // storeys over it, each smaller, to a dome.
    site.plain(
        Vec3::new(-5.0, 0.0, -11.0),
        Vec3::new(5.0, 36.0, 0.8),
        stone,
    );
    site.window(Vec3::new(0.0, 3.8, 0.8), Vec2::new(5.0, 6.4), Vec3::Z);
    for high in [14.0, 19.0, 24.0] {
        for x in [-2.0, 2.0] {
            site.window(Vec3::new(x, high, 0.8), Vec2::new(1.2, 3.0), Vec3::Z);
        }
    }
    let middle = Vec3::new(0.0, 31.0, -5.1);
    for (facing, half) in [
        (Vec3::Z, 5.9),
        (Vec3::NEG_Z, 5.9),
        (Vec3::X, 5.0),
        (Vec3::NEG_X, 5.0),
    ] {
        let face = middle + facing * (half + 0.05);
        let across = Vec3::Y.cross(facing);
        for k in 0..16 {
            let at = |k: u32, out: f32| {
                let turn = TAU * k as f32 / 16.0;
                face + (across * turn.sin() + Vec3::Y * turn.cos()) * out
            };
            site.quad([face, at(k, 3.4), at(k + 1, 3.4), face], facing, STEEL);
            let front = facing * 0.05;
            site.quad(
                [
                    face + front,
                    at(k, 3.0) + front,
                    at(k + 1, 3.0) + front,
                    face + front,
                ],
                facing,
                TRIM,
            );
        }
        let hand = |turn: f32, long: f32| {
            face + facing * 0.15 + (across * turn.sin() + Vec3::Y * turn.cos()) * long
        };
        site.beam(face + facing * 0.15, hand(1.05, 1.7), 0.32, 0.12, STEEL);
        site.beam(face + facing * 0.15, hand(-0.9, 2.5), 0.24, 0.12, STEEL);
    }
    site.floating(
        Vec3::new(-5.6, 35.6, -11.6),
        Vec3::new(5.6, 36.8, 1.4),
        shade,
    );
    for (low, high, half) in [(36.8, 42.0, 3.8), (42.0, 46.5, 2.9), (46.5, 50.0, 2.1)] {
        site.plain(
            Vec3::new(-half, low, -5.1 - half),
            Vec3::new(half, high, -5.1 + half),
            stone,
        );
        site.window(
            Vec3::new(0.0, (low + high) / 2.0, -5.1 + half),
            Vec2::new(half * 0.8, (high - low) * 0.6),
            Vec3::Z,
        );
    }
    site.round(Vec3::new(0.0, 50.0, -5.1), (2.2, 0.0), 5.0, 8, shade);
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

fn rotunda(site: &mut Site, foot: f32) {
    let stone = Color::srgb(0.78, 0.65, 0.52);
    let dome = Color::srgb(0.7, 0.5, 0.38);
    site.round(Vec3::Y * foot, (15.5, 15.5), 0.8 - foot, 16, CONCRETE);
    for k in 0..8 {
        let turn = TAU * k as f32 / 8.0;
        for off in [-0.13, 0.13] {
            let out = Vec3::new((turn + off).sin(), 0.0, (turn + off).cos());
            site.round(out * 12.6 + Vec3::Y * 0.8, (1.0, 0.85), 15.0, 8, stone);
        }
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        site.plain(
            out * 12.0 - Vec3::new(1.6, 0.0, 1.6) + Vec3::Y * 0.8,
            out * 12.0 + Vec3::new(1.6, 2.2, 1.6),
            stone,
        );
    }
    site.round(Vec3::Y * 15.8, (14.4, 14.4), 3.4, 16, stone);
    site.round(Vec3::Y * 19.2, (15.2, 15.2), 0.9, 16, stone);
    site.round(Vec3::Y * 20.1, (12.6, 12.6), 3.2, 16, stone);
    // Its dome, in rings.
    let (wide, rise) = (12.4, 11.0);
    for ring in 0..5 {
        let at = |k: u32| (FRAC_PI_2 * k as f32 / 5.0).sin_cos();
        let ((low, out), (high, inner)) = (at(ring), at(ring + 1));
        site.round(
            Vec3::Y * (23.3 + rise * low),
            (wide * out, wide * inner),
            rise * (high - low),
            16,
            dome,
        );
    }
    // (What closes it from under, seen between the columns.)
    site.quad(
        [
            Vec3::new(-10.0, 15.9, -10.0),
            Vec3::new(10.0, 15.9, -10.0),
            Vec3::new(10.0, 15.9, 10.0),
            Vec3::new(-10.0, 15.9, 10.0),
        ],
        Vec3::NEG_Y,
        stone,
    );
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

fn fortress(site: &mut Site, foot: f32) {
    let wall = Color::srgb(0.73, 0.69, 0.61);
    site.block(
        Vec3::new(-34.0, foot - 4.0, -9.0),
        Vec3::new(30.0, 16.0, 9.0),
        wall,
        Wall::Flats,
    );
    site.plain(
        Vec3::new(-35.0, 16.0, -10.0),
        Vec3::new(31.0, 17.2, 10.0),
        wall.mix(&Color::BLACK, 0.15),
    );
    site.block(
        Vec3::new(-20.0, foot - 4.0, 12.0),
        Vec3::new(8.0, 7.0, 24.0),
        wall,
        Wall::Flats,
    );
    site.plain(
        Vec3::new(-46.0, foot - 4.0, -18.0),
        Vec3::new(42.0, 1.0, 28.0),
        wall.mix(&Color::BLACK, 0.2),
    );
    // Its lighthouse and its water tank.
    let lamp = Vec3::new(37.0, 0.0, 8.0);
    site.round(lamp, (2.6, 1.9), 26.0, 8, TRIM);
    site.round(lamp + Vec3::Y * 26.0, (2.6, 2.6), 0.6, 8, STEEL);
    site.round(
        lamp + Vec3::Y * 26.6,
        (1.5, 1.5),
        2.6,
        8,
        Color::srgb(0.6, 0.68, 0.7),
    );
    site.round(lamp + Vec3::Y * 29.2, (2.0, 0.0), 1.8, 8, STEEL);
    let tank = Vec3::new(-42.0, 17.0, -4.0);
    site.round(tank, (4.0, 4.0), 6.0, 10, Color::srgb(0.52, 0.42, 0.36));
    site.round(
        tank + Vec3::Y * 6.0,
        (4.3, 0.0),
        2.2,
        10,
        Color::srgb(0.45, 0.4, 0.37),
    );
    for (x, z) in [(-2.8, -2.8), (2.8, -2.8), (-2.8, 2.8), (2.8, 2.8)] {
        let leg = tank + Vec3::new(x, 0.0, z);
        site.beam(leg.with_y(foot), leg, 0.5, 0.5, STEEL);
    }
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
    strip(city, &edges(-1.4, 1.4, 0.03), Color::srgb(0.42, 0.41, 0.4));
    for rail in [-0.75, 0.0, 0.75] {
        let half = if rail == 0.0 { 0.05 } else { 0.08 };
        strip(
            city,
            &edges(rail - half, rail + half, 0.05),
            Color::srgb(0.2, 0.2, 0.21),
        );
    }
}

/// A cable car, as a mesh of its own: +Z ahead, its wheels on the ground at
/// the origin.
fn cable_car() -> Mesh {
    let red = Color::srgb(0.48, 0.15, 0.12);
    let cream = Color::srgb(0.88, 0.82, 0.68);
    let wood = Color::srgb(0.45, 0.3, 0.19);
    let mut city = City::default();
    let mut site = city.site(Transform::default());
    site.floating(Vec3::new(-1.0, 0.25, -3.6), Vec3::new(1.0, 0.6, 3.6), STEEL);
    site.floating(Vec3::new(-1.25, 0.6, -4.2), Vec3::new(1.25, 0.8, 4.2), wood);
    // Its closed cabin in the middle, benches at its open ends.
    site.plain(Vec3::new(-1.15, 0.8, -1.9), Vec3::new(1.15, 1.75, 1.9), red);
    site.plain(
        Vec3::new(-1.1, 1.75, -1.85),
        Vec3::new(1.1, 2.75, 1.85),
        cream,
    );
    for side in [-1.0, 1.0] {
        for k in 0..4 {
            let z = -1.35 + 0.9 * k as f32;
            site.window(
                Vec3::new(side * 1.1, 2.22, z),
                Vec2::new(0.6, 0.74),
                Vec3::X * side,
            );
        }
        for x in [-0.5, 0.5] {
            site.window(
                Vec3::new(x, 2.22, side * 1.85),
                Vec2::new(0.6, 0.74),
                Vec3::Z * side,
            );
        }
        for x in [-0.45, 0.45] {
            site.plain(
                Vec3::new(x - 0.28, 0.8, (side * 2.1).min(side * 3.9)),
                Vec3::new(x + 0.28, 1.3, (side * 2.1).max(side * 3.9)),
                wood,
            );
        }
        site.plain(
            Vec3::new(-1.2, 0.8, side * 4.1 - 0.08),
            Vec3::new(1.2, 1.7, side * 4.1 + 0.08),
            red,
        );
        for x in [-1.15, 1.15] {
            for z in [2.5, 3.3, 4.1] {
                site.beam(
                    Vec3::new(x, 0.8, side * z),
                    Vec3::new(x, 2.85, side * z),
                    0.07,
                    0.07,
                    Color::srgb(0.72, 0.6, 0.32),
                );
            }
        }
        site.beam(
            Vec3::new(0.0, 1.95, side * 4.1),
            Vec3::new(0.0, 1.95, side * 4.3),
            0.4,
            0.4,
            Color::srgb(0.95, 0.92, 0.75),
        );
    }
    site.floating(Vec3::new(-1.35, 2.8, -4.4), Vec3::new(1.35, 2.95, 4.4), red);
    site.plain(
        Vec3::new(-0.65, 2.95, -3.2),
        Vec3::new(0.65, 3.3, 3.2),
        cream,
    );
    site.plain(Vec3::new(-0.75, 3.3, -3.4), Vec3::new(0.75, 3.38, 3.4), red);
    let mut meshes = city.squares.into_values();
    meshes.next().unwrap_or_default().build()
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
        let point = |far: f32| {
            let k = (far / RAIL_STEP).clamp(0.0, (self.line.len() - 1) as f32);
            let i = (k as usize).min(self.line.len() - 2);
            self.line[i].lerp(self.line[i + 1], k - i as f32)
        };
        let (back, front) = (point((far - 2.5).max(0.0)), point((far + 2.5).min(long)));
        Transform::from_translation((back + front) / 2.0).looking_to(back - front, Vec3::Y)
    }

    /// The cars of `line`, evenly spread.
    fn of(track: &Track, line: &CableCars) -> Vec<Self> {
        let sign = line.side.sign();
        let points: Vec<Vec3> = along_span(track, line.span, RAIL_STEP)
            .into_iter()
            .map(|along| {
                let index = track.index_at(along);
                let point = track.offset_point(index, sign * line.lateral);
                let height = street(track, index, sign, line.lateral) + LAID + 0.06;
                Vec3::new(point.x, height, point.y)
            })
            .collect();
        (0..line.cars)
            .map(|k| CableCar {
                line: points.clone(),
                phase: (k as f32 + 0.35) / line.cars as f32,
            })
            .collect()
    }
}

/// Moves what moves.
pub struct HillCityPlugin;

impl Plugin for HillCityPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, climb);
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
        }
        for fronts in self.fronts {
            // Clear of the landmarks, and of the buildings of the rows before.
            let kept = city.taken.clone();
            build_fronts(&mut city, track, terrain, self.crossings, fronts, &kept);
        }
        for row in self.parked {
            for (along, n) in in_row(track, self.crossings, row, 0.8) {
                let at = on_the_slope(track, along, row.side, row.lateral);
                parked_car(&mut city.site(at), n);
            }
        }
        for (k, &along) in self.piers.iter().enumerate() {
            let mut at = beside(track, along, Side::Left, 31.0);
            at.translation.y = SEA_LEVEL + 3.6;
            pier(&mut city.site(at), k as u32 + 1);
        }
        for row in self.stalls {
            for (along, n) in in_row(track, self.crossings, row, 0.88) {
                let mut at = beside(track, along, row.side, row.lateral);
                at.translation.y += LAID;
                stall(&mut city.site(at), n);
            }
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
        city
    }
}

impl Theme for HillCity {
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _scenery: &Scenery,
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
        if !self.cable_cars.is_empty() {
            let car = Mesh3d(assets.meshes.add(cable_car()));
            for line in self.cable_cars {
                for on_it in CableCar::of(track, line) {
                    world.spawn((car.clone(), looks[0].1.clone(), on_it.at(0.0), on_it));
                }
            }
        }
        city.taken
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
            for (at, wide, _) in stood {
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
                ashore || landmark.kind == Sight::FerryHall,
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
