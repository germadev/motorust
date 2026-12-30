//! The old city on the bay at Bahía Perla ([`OldPort`]): the walls round it on
//! the edge of the sea, whose top the lap runs along; the towers on them, the
//! keep and the fort by the harbour; the high street the lap goes back
//! through, under them; its houses of stone under orange tiles, wall to wall,
//! with the lanes between them, its church, its cathedral, its bell tower and
//! its fountain; and the bridge over the bay.
//!
//! All of it is made in code, with one material of its own ([`kit`],
//! `stone.wgsl`) that draws masonry, paving, tiles and shutters. Where the lap
//! runs on it the circuit's bridges are [`BridgeStyle::Aloft`]: the engine
//! draws no road there.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"old_port": (...)`.
//!
//! [`BridgeStyle::Aloft`]: motorust_engine::world::scenery::BridgeStyle::Aloft

mod gate;
mod houses;
mod kit;
mod landmarks;
mod walls;

use std::f32::consts::PI;

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::track::{SURFACE_Y, Track};
use motorust_engine::world::Assets3d;
use motorust_engine::world::props::{Footprint, House as Placed};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Scenery, Side, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

use houses::House;
use kit::*;
use walls::Wall;

/// An old city on the sea (see [`crate::game::old_port`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OldPort {
    /// Stretches of the lap along the top of the walls, and the side of
    /// them the merlons are on.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rides: &'static [Ride],
    /// The walls nobody rides.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub walls: &'static [Rampart],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub towers: &'static [Tower],
    /// Where the lap goes through a gate of the city's (m along it).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub gates: &'static [f32],
    /// Stretches of the lap that are streets of the city.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub streets: &'static [Span],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub quarters: &'static [Quarter],
    /// Paved squares, each from one corner to the other, and how high.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub squares: &'static [(Vec2, Vec2, f32)],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub buildings: &'static [Building],
    /// Bridges held up by cables from a tower at their middle.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub bridges: &'static [Span],
    #[serde(deserialize_with = "motorust_engine::circuits::data::paths", default)]
    pub moles: &'static [&'static [Vec2]],
    /// Whether the houses the engine places round the lap are of the city's
    /// kind too.
    #[serde(default)]
    pub houses: bool,
}

/// A stretch of the lap along the top of the walls.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ride {
    pub span: Span,
    pub sea: Side,
}

/// A wall nobody rides, from one point (x, z) to the next, its top `high`
/// (m over the sea) and `wide`, its merlons to the side `sea` of its way.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rampart {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub points: &'static [Vec2],
    pub wide: f32,
    pub high: f32,
    pub sea: Side,
}

/// A tower of the walls, `out` metres from its middle to its sides and its
/// top `high` over the sea.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tower {
    pub shape: Shape,
    pub at: Vec2,
    pub out: f32,
    pub high: f32,
    #[serde(default)]
    pub heading: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Shape {
    Round,
    Square,
    /// The great one, a drum on a drum.
    Keep,
}

/// How much wider the foot of a tower is than its top, at most (m).
const TOWER_FOOT: f32 = 2.5;

/// A quarter of the city, from one corner to the other: rows of houses
/// back to back along x, the street before the first of them on the side
/// `street` of it (1 for +z, -1 for -z).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quarter {
    pub from: Vec2,
    pub to: Vec2,
    /// How high its ground is (m over the sea).
    pub level: f32,
    pub street: f32,
    /// How much higher it is at its back than on its street, by terraces with
    /// steps in the lanes (m).
    #[serde(default)]
    pub rises: f32,
    /// How many storeys its houses have at most over the one on the ground,
    /// but for those on its street: low ones let what is behind be seen.
    #[serde(default = "three")]
    pub most: u32,
}

fn three() -> u32 {
    3
}

/// Something of the city's, at `at` (x, z), its front turned so (rad, from
/// +Z to +X).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub kind: Kind,
    pub at: Vec2,
    #[serde(default)]
    pub heading: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Kind {
    Church,
    Cathedral,
    BellTower,
    /// A convent's.
    Campanile,
    Fountain,
    Palace,
    Standard,
    Fort,
}

/// How long the palace's front is (m).
const PALACE: f32 = 34.0;

impl Kind {
    fn built(self) -> MeshBuilder {
        match self {
            Kind::Church => landmarks::church(),
            Kind::Cathedral => landmarks::cathedral(),
            Kind::BellTower => landmarks::bell_tower(),
            Kind::Campanile => landmarks::campanile(),
            Kind::Fountain => landmarks::fountain(),
            Kind::Palace => landmarks::palace(PALACE),
            Kind::Standard => landmarks::standard(),
            Kind::Fort => {
                let mut mesh = MeshBuilder::default();
                landmarks::fort(&mut mesh, Vec3::ZERO, 0.0);
                mesh
            }
        }
    }
}

/// How deep a row of houses is, and how wide a lane and a way between two
/// rows are (m); how many houses there are from one lane to the next.
const DEEP: f32 = 9.6;
const LANE: f32 = 3.2;
const BLOCK: u32 = 3;
/// How far houses keep from the walls beside the lap: in a street, and
/// from the foot of the walls it runs along the top of (m).
/// How close to the lap a house is built with all its detail (m).
const FINE: f32 = 44.0;
const FROM_A_STREET: f32 = 3.1;
const FROM_THE_WALLS: f32 = 4.6;

/// A house of a quarter's, and which block of them it is in.
struct Lot {
    house: House,
    at: Transform,
    block: u32,
}

impl Lot {
    fn corners(&self) -> [Vec2; 4] {
        let half = Vec2::new(self.house.wide, self.house.deep) / 2.0;
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| {
            let corner = Vec3::new(x * half.x, 0.0, z * half.y);
            self.at.transform_point(corner).xz()
        })
    }
}

/// Whether something down on the ground at `point`, `level` high, stands
/// clear of the lap: of a street, or of the walls it runs on over there.
fn clear_of_the_lap(track: &Track, point: Vec2, level: f32) -> bool {
    let close = |near: &motorust_engine::track::Nearest| {
        let over = track.height_beside(near) - level;
        let from = if over > 3.5 {
            FROM_THE_WALLS
        } else {
            FROM_A_STREET
        };
        near.distance < track.wall_at(near.index) + from
    };
    track.nearest_of(point, close).is_none()
}

/// How high a step in a lane is, and how deep (m).
const STAIR: (f32, f32) = (0.3, 0.46);

impl Quarter {
    fn size(&self) -> Vec2 {
        (self.to - self.from).abs()
    }

    /// Where each of its terraces begins, back from its street (m): the first
    /// row of houses is on the first, and two rows, a way between them, on
    /// each of the others. And where the last one ends.
    fn terraces(&self) -> Vec<f32> {
        let deep = self.size().y;
        let mut begin = vec![0.0];
        if self.rises > 0.0 {
            let others = (0..).map(|k| DEEP + k as f32 * (2.0 * DEEP + LANE));
            begin.extend(others.take_while(|back| back + DEEP <= deep));
        }
        begin.push(deep);
        begin
    }

    /// How much higher than on its street the ground is on a terrace.
    fn raised(&self, terrace: usize) -> f32 {
        let last = (self.terraces().len() - 2).max(1);
        self.rises * terrace.min(last) as f32 / last as f32
    }

    /// The rows of blocks its houses stand in, from where to where along it,
    /// and how wide the houses of each are: a lane between any two.
    fn blocks(&self) -> Vec<(u32, f32, [f32; BLOCK as usize])> {
        let (low, high) = (self.from.min(self.to), self.from.max(self.to));
        let mut blocks = Vec::new();
        let mut x = low.x;
        for block in 0.. {
            let seed = (low.x.abs() + 3.0 * low.y) as u32 + 977 * block;
            let wide = std::array::from_fn(|k| 8.6 + 3.6 * random01(seed + 5 * k as u32));
            let long: f32 = wide.iter().sum();
            if x + long > high.x {
                break;
            }
            blocks.push((seed, x, wide));
            x += long + LANE;
        }
        blocks
    }

    /// A point of it, `back` metres from its street.
    fn at(&self, x: f32, high: f32, back: f32) -> Vec3 {
        let (low, high_z) = (self.from.y.min(self.to.y), self.from.y.max(self.to.y));
        let z = if self.street > 0.0 {
            high_z - back
        } else {
            low + back
        };
        Vec3::new(x, self.level + high, z)
    }

    /// How high its ground is at `point`, if that is in it.
    fn ground_at(&self, point: Vec2) -> Option<f32> {
        let (low, high) = (self.from.min(self.to), self.from.max(self.to));
        if point.cmplt(low).any() || point.cmpgt(high).any() {
            return None;
        }
        let back = match self.street > 0.0 {
            true => high.y - point.y,
            false => point.y - low.y,
        };
        let begun = self
            .terraces()
            .iter()
            .filter(|begin| **begin <= back)
            .count();
        Some(self.level + self.raised(begun.max(1) - 1))
    }

    /// Its ground: its terraces, what holds them up and the steps up to each.
    fn ground(&self) -> MeshBuilder {
        const PAVED: f32 = 0.06;
        let mut mesh = MeshBuilder::default();
        let (from, to) = (self.from.x.min(self.to.x), self.from.x.max(self.to.x));
        let front = Vec3::Z * self.street;
        let terraces = self.terraces();
        for (k, ends) in terraces.windows(2).enumerate() {
            let high = self.raised(k) + PAVED;
            let on = |x: f32, high: f32, end: usize| self.at(x, high, ends[end]);
            let top = [
                on(from, high, 0),
                on(to, high, 0),
                on(to, high, 1),
                on(from, high, 1),
            ];
            flat(&mut mesh, top, Vec3::Y, STREET);
            if k == 0 {
                continue;
            }
            // Its walls: in front, down to the one below; at its ends and at
            // its back, down to the ground round the quarter.
            let foot = self.raised(k - 1);
            for (corners, out) in [
                (
                    [
                        on(from, foot, 0),
                        on(to, foot, 0),
                        on(to, high, 0),
                        on(from, high, 0),
                    ],
                    front,
                ),
                (
                    [
                        on(from, -1.0, 1),
                        on(to, -1.0, 1),
                        on(to, high, 1),
                        on(from, high, 1),
                    ],
                    -front,
                ),
                (
                    [
                        on(from, -1.0, 0),
                        on(from, -1.0, 1),
                        on(from, high, 1),
                        on(from, high, 0),
                    ],
                    Vec3::NEG_X,
                ),
                (
                    [
                        on(to, -1.0, 0),
                        on(to, -1.0, 1),
                        on(to, high, 1),
                        on(to, high, 0),
                    ],
                    Vec3::X,
                ),
            ] {
                flat(&mut mesh, corners, out, WALL);
            }
            // The steps, in each lane between two blocks.
            let rise = high - PAVED - foot;
            let steps = (rise / STAIR.0).round().max(1.0) as usize;
            for (_, x, wide) in self.blocks() {
                let x = x + wide.iter().sum::<f32>();
                if x + LANE > to {
                    continue;
                }
                for n in 0..steps {
                    let up = foot + rise * (n + 1) as f32 / steps as f32;
                    let down = foot + rise * n as f32 / steps as f32;
                    let near = ends[0] - STAIR.1 * (steps - n) as f32;
                    let far = near + STAIR.1;
                    let on = |x: f32, high: f32, back: f32| self.at(x, high, back);
                    let tread = [
                        on(x, up, near),
                        on(x + LANE, up, near),
                        on(x + LANE, up, far),
                        on(x, up, far),
                    ];
                    flat(&mut mesh, tread, Vec3::Y, STREET);
                    let riser = [
                        on(x, down, near),
                        on(x + LANE, down, near),
                        on(x + LANE, up, near),
                        on(x, up, near),
                    ];
                    flat(&mut mesh, riser, front, FRAME);
                }
            }
        }
        mesh
    }

    /// Its houses, but where the lap or something in `taken` is.
    fn lots(&self, track: &Track, taken: &[Footprint]) -> Vec<Lot> {
        let size = self.size();
        let blocks = self.blocks();
        let mut lots = Vec::new();
        let mut back = 0.0;
        let mut row = 0_u32;
        while back + DEEP <= size.y {
            // Its rows, from the street on: two back to back, a way, two more.
            let out = if row.is_multiple_of(2) {
                self.street
            } else {
                -self.street
            };
            let middle = back + DEEP / 2.0;
            let heading = if out > 0.0 { 0.0 } else { PI };
            let raised = self.raised(row.div_ceil(2) as usize);
            // The lanes run through all the rows, from the street down.
            for (block, &(seed, start, wides)) in blocks.iter().enumerate() {
                let mut x = start;
                for (k, wide) in wides.into_iter().enumerate() {
                    let own = seed * 7 + 31 * k as u32 + 1009 * row;
                    let random = random01(own + 3);
                    let lot = Lot {
                        house: House {
                            wide,
                            deep: DEEP,
                            storeys: match row {
                                0 => 2 + (random < 0.45) as u32,
                                _ => (1 + (random < 0.7) as u32 + (random < 0.15) as u32)
                                    .min(self.most),
                            },
                            shops: row == 0,
                            fine: false,
                            // (The row turns round with its front.)
                            against: match out > 0.0 {
                                true => [k + 1 < BLOCK as usize, k > 0],
                                false => [k > 0, k + 1 < BLOCK as usize],
                            },
                            seed: own,
                        },
                        at: Transform::from_translation(self.at(x + wide / 2.0, raised, middle))
                            .with_rotation(Quat::from_rotation_y(heading)),
                        block: block as u32 * 100 + row / 2,
                    };
                    x += wide;
                    let corners = lot.corners();
                    let middle = lot.at.translation.xz();
                    let free = corners.iter().chain([&middle]).all(|&corner| {
                        clear_of_the_lap(track, corner, self.level + raised)
                            && taken.iter().all(|(at, reach)| at.distance(corner) > *reach)
                    });
                    if free {
                        let seen = |near: &motorust_engine::track::Nearest| near.distance < FINE;
                        let mut lot = lot;
                        lot.house.fine = track.nearest_of(middle, seen).is_some();
                        lots.push(lot);
                    }
                }
            }
            back += DEEP;
            if row % 2 == 1 {
                back += LANE;
            }
            row += 1;
        }
        lots
    }
}

/// How far from its middle a building keeps the houses off (m).
fn reach(kind: Kind) -> f32 {
    match kind {
        Kind::Church => 17.0,
        Kind::Cathedral => 24.0,
        Kind::BellTower | Kind::Campanile => 5.5,
        Kind::Fountain => 9.5,
        Kind::Palace => 19.0,
        Kind::Standard => 3.0,
        Kind::Fort => 30.0,
    }
}

/// How high the kerbs beside a street are, and how thick (m); and how far
/// apart the posts on them are, chains from one to the next (m).
const KERB: (f32, f32) = (0.24, 0.42);
const POSTS: f32 = 4.0;
/// How far apart its lanterns are, and the strings of little flags over it
/// (m).
const LANTERNS: f32 = 26.0;
const BUNTING: f32 = 52.0;

/// A street of the city's along `span` of the lap: its paving from one row of
/// houses to the other, the low walls beside what is ridden, its lanterns
/// and what is hung over it. In pieces, for those out of sight to be left
/// out.
fn street(track: &Track, span: Span) -> Vec<MeshBuilder> {
    const PIECE: usize = 32;
    let steps = (span.length(track.lap_length()) / track.step_length()) as usize;
    let from = track.index_at(span.from);
    let mut pieces: Vec<MeshBuilder> = (0..=steps / PIECE).map(|_| default()).collect();
    let on = |k: usize, side: f32, past: f32, up: f32| {
        let index = (from + k) % track.sample_count();
        let wall = track.wall_at(index);
        // (Level past its edge, and as it banks within.)
        let edge = track.surface_point(index, side * (wall + past.min(0.0)));
        let at = track.offset_point(index, side * (wall + past));
        Vec3::new(at.x, edge.y + up, at.y)
    };
    for k in 0..steps {
        let mesh = &mut pieces[k / PIECE];
        for side in [-1.0, 1.0] {
            let strip = |mesh: &mut MeshBuilder, a: [(f32, f32); 2], facing, color| {
                let corners = [
                    on(k, side, a[0].0, a[0].1),
                    on(k + 1, side, a[0].0, a[0].1),
                    on(k + 1, side, a[1].0, a[1].1),
                    on(k, side, a[1].0, a[1].1),
                ];
                flat(mesh, corners, facing, color);
            };
            let index = (from + k) % track.sample_count();
            let half = track.wall_at(index);
            let out = track.offset_point(index, side) - track.offset_point(index, 0.0);
            let out = Vec3::new(out.x, 0.0, out.y);
            strip(
                mesh,
                [(-half, SURFACE_Y), (0.0, SURFACE_Y)],
                Vec3::Y,
                STREET,
            );
            strip(mesh, [(KERB.1, 0.12), (4.4, 0.12)], Vec3::Y, STREET);
            strip(mesh, [(4.4, -2.0), (4.4, 0.12)], out, WALL);
            strip(mesh, [(0.0, 0.0), (0.0, KERB.0)], -out, WHITE_STONE);
            strip(mesh, [(KERB.1, 0.0), (KERB.1, KERB.0)], out, WHITE_STONE);
            strip(
                mesh,
                [(-0.04, KERB.0), (KERB.1 + 0.04, KERB.0)],
                Vec3::Y,
                FRAME,
            );
            // The line beside what is ridden.
            strip(
                mesh,
                [(-1.4, SURFACE_Y + 0.012), (-1.2, SURFACE_Y + 0.012)],
                Vec3::Y,
                LINE,
            );
        }
    }
    let step = (POSTS / track.step_length()) as usize;
    for k in (0..steps).step_by(step) {
        for side in [-1.0, 1.0] {
            let mesh = &mut pieces[k / PIECE];
            let foot = |k: usize| on(k, side, KERB.1 / 2.0, KERB.0);
            let post = [
                (0.17, 0.0),
                (0.13, 0.12),
                (0.11, 0.62),
                (0.16, 0.68),
                (0.0, 0.86),
            ];
            drum(mesh, Transform::from_translation(foot(k)), &post, 7, |_| {
                WHITE_STONE
            });
            if k + step < steps {
                let (from, to) = (foot(k), foot(k + step));
                let sag = |share: f32| {
                    let down = 0.26 * (1.0 - (2.0 * share - 1.0).powi(2));
                    from.lerp(to, share) + Vec3::Y * (0.58 - down)
                };
                for n in 0..4 {
                    bar(
                        mesh,
                        sag(n as f32 / 4.0),
                        sag((n + 1) as f32 / 4.0),
                        0.05,
                        IRON,
                    );
                }
            }
        }
    }
    let every = |apart: f32| {
        let steps_apart = (apart / track.step_length()) as usize;
        (steps_apart / 2..steps).step_by(steps_apart)
    };
    for (n, k) in every(LANTERNS).enumerate() {
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        lantern(&mut pieces[k / PIECE], on(k, side, 1.0, 0.0));
    }
    for (n, k) in every(BUNTING).enumerate() {
        let ends = [1.0, -1.0].map(|side| on(k, side, 3.4, 8.8));
        hung(&mut pieces[k / PIECE], ends, n as u32);
    }
    pieces
}

/// A lantern on its post.
fn lantern(mesh: &mut MeshBuilder, foot: Vec3) {
    let post = [
        (0.24, 0.0),
        (0.22, 0.5),
        (0.09, 0.7),
        (0.07, 3.6),
        (0.16, 3.7),
        (0.24, 4.3),
        (0.3, 4.34),
        (0.0, 4.75),
    ];
    drum(
        mesh,
        Transform::from_translation(foot),
        &post,
        8,
        |k| match k {
            4 => CANVAS,
            _ => IRON,
        },
    );
}

/// A string of little flags, or of washing, from one side of a street to the
/// other.
fn hung(mesh: &mut MeshBuilder, [from, to]: [Vec3; 2], seed: u32) {
    let washing = seed % 3 == 1;
    let long = from.distance(to);
    let way = (to - from) / long;
    let sag =
        |share: f32| from.lerp(to, share) - Vec3::Y * 1.1 * (1.0 - (2.0 * share - 1.0).powi(2));
    const PARTS: usize = 10;
    for k in 0..PARTS {
        let ends = [k, k + 1].map(|k| sag(k as f32 / PARTS as f32));
        bar(mesh, ends[0], ends[1], 0.03, IRON);
    }
    let facing = way.cross(Vec3::Y);
    let (wide, apart) = if washing { (0.9, 1.35) } else { (0.42, 0.62) };
    for k in 0..(long / apart) as u32 - 2 {
        let at = sag((k as f32 + 1.5) * apart / long);
        let color = CLOTHS[((seed + k) % 5) as usize];
        let half = way * wide / 2.0;
        for side in [1.0, -1.0] {
            if washing {
                let down = Vec3::Y * (0.8 + 0.7 * random01(seed * 40 + k));
                flat(
                    mesh,
                    [at - half - down, at + half - down, at + half, at - half],
                    facing * side,
                    color,
                );
            } else {
                let on = |at: Vec3, x: f32, y: f32| (at, Vec2::new(x, y));
                let low = at - Vec3::Y * 0.55;
                mesh.triangle(
                    [
                        on(at - half, 0.0, 0.0),
                        on(at + half, wide, 0.0),
                        on(low, wide / 2.0, 0.55),
                    ],
                    facing * side,
                    color,
                );
            }
        }
    }
}

/// The paving of a square, from one corner to the other.
fn paving(from: Vec2, to: Vec2, high: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let corners = [
        (from.x, from.y),
        (to.x, from.y),
        (to.x, to.y),
        (from.x, to.y),
    ]
    .map(|(x, z)| Vec3::new(x, high, z));
    flat(&mut mesh, corners, Vec3::Y, STREET);
    mesh
}

/// Has the material of it all.
pub struct OldPortPlugin;

impl Plugin for OldPortPlugin {
    fn build(&self, app: &mut App) {
        kit::plugin(app);
    }
}

impl OldPort {
    /// The ground its buildings and its towers take.
    fn taken(&self) -> Vec<Footprint> {
        let towers = self.towers.iter().map(|tower| {
            let out = match tower.shape {
                Shape::Square => tower.out * 1.42,
                _ => tower.out,
            };
            (tower.at, out + TOWER_FOOT)
        });
        let buildings = self.buildings.iter().map(|b| (b.at, reach(b.kind)));
        buildings.chain(towers).collect()
    }

    /// How high the ground is where something of its stands: a quarter's
    /// terrace, or as it lies.
    fn ground_at(&self, terrain: &Terrain, point: Vec2) -> f32 {
        let quarters = self.quarters.iter();
        let terrace = quarters.filter_map(|quarter| quarter.ground_at(point));
        terrace.fold(terrain.height(point), f32::max)
    }

    /// Every house of its quarters.
    fn lots(&self, track: &Track) -> Vec<Vec<Lot>> {
        let taken = self.taken();
        (self.quarters.iter())
            .map(|quarter| quarter.lots(track, &taken))
            .collect()
    }
}

impl Theme for OldPort {
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let mut taken = self.taken();
        let still = Transform::default();
        for ride in self.rides {
            for piece in Wall::ridden(track, terrain, ride.span, ride.sea).built() {
                put(world, assets, piece, still);
            }
            for piece in walls::rocks(track, terrain, ride.span, ride.sea.sign()) {
                put(world, assets, piece, still);
            }
        }
        for wall in self.walls {
            let size = (wall.wide, wall.high);
            for piece in Wall::plain(track, terrain, wall.points, size, wall.sea).built() {
                put(world, assets, piece, still);
            }
            for ends in wall.points.windows(2) {
                let steps = (ends[0].distance(ends[1]) / 6.0) as usize;
                let on = |k: usize| ends[0].lerp(ends[1], k as f32 / steps.max(1) as f32);
                taken.extend((0..=steps).map(|k| (on(k), wall.wide / 2.0 + 5.0)));
            }
        }
        for tower in self.towers {
            let mut mesh = MeshBuilder::default();
            let low = terrain.height(tower.at) - 4.0;
            let half = Vec2::splat(tower.out);
            match tower.shape {
                Shape::Round => walls::round_tower(&mut mesh, tower.at, tower.out, low, tower.high),
                Shape::Square => {
                    walls::square_tower(&mut mesh, tower.at, tower.heading, half, low, tower.high)
                }
                Shape::Keep => walls::keep(&mut mesh, tower.at, low, tower.high),
            }
            put(world, assets, mesh, still);
        }
        for &along in self.gates {
            put(world, assets, gate::gate(track, terrain, along), still);
        }
        for &span in self.streets {
            for piece in street(track, span) {
                put(world, assets, piece, still);
            }
        }
        for &(from, to, high) in self.squares {
            put(world, assets, paving(from, to, high), still);
        }
        for (quarter, lots) in self.quarters.iter().zip(self.lots(track)) {
            put(world, assets, quarter.ground(), still);
            let mut blocks: Vec<(u32, Vec3, MeshBuilder)> = Vec::new();
            for lot in lots {
                taken.push((lot.at.translation.xz(), 0.6 * lot.house.wide.max(DEEP)));
                // (Each about its first house, to be left out when far off.)
                let known = blocks.iter().position(|block| block.0 == lot.block);
                let known = known.unwrap_or_else(|| {
                    blocks.push((lot.block, lot.at.translation, default()));
                    blocks.len() - 1
                });
                let (_, middle, mesh) = &mut blocks[known];
                let at = lot.at.with_translation(lot.at.translation - *middle);
                mesh.join(lot.house.built(), at);
            }
            for (_, middle, mesh) in blocks {
                put(world, assets, mesh, Transform::from_translation(middle));
            }
        }
        for building in self.buildings {
            let high = self.ground_at(terrain, building.at);
            let at = Transform::from_xyz(building.at.x, high, building.at.y)
                .with_rotation(Quat::from_rotation_y(building.heading));
            put(world, assets, building.kind.built(), at);
        }
        for &span in self.bridges {
            let water = terrain.water_level(track.offset_point(track.index_at(span.from), 0.0));
            put(
                world,
                assets,
                landmarks::cable_stayed(track, span, water),
                still,
            );
        }
        for &points in self.moles {
            let water = terrain.water_level(points[points.len() - 1]);
            put(world, assets, landmarks::mole(points, water), still);
        }
        taken
    }

    /// One of the city's houses where the engine has placed one.
    fn spawn_house(
        &self,
        world: &mut ChildSpawnerCommands,
        house: &Placed,
        assets: &mut Assets3d,
    ) -> bool {
        if !self.houses {
            return false;
        }
        let built = House {
            wide: house.width,
            deep: house.depth,
            storeys: house.floors.clamp(1, 2),
            shops: false,
            fine: true,
            against: [false; 2],
            seed: (house.position.x * 7.0 + house.position.y * 13.0).abs() as u32,
        }
        .built();
        let at = Transform::from_xyz(house.position.x, house.base - 0.1, house.position.y)
            .with_rotation(Quat::from_rotation_y(house.heading + PI));
        put(world, assets, built, at);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn each(check: impl Fn(&OldPort, &Scenery, &Track, &Terrain)) {
        let mut checked = 0;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(city) = circuit.scenery.themes.get::<OldPort>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            check(city, &circuit.scenery, &track, &terrain);
            checked += 1;
        }
        assert!(checked > 0);
    }

    /// The closest the lap goes, between its own walls, to `at`, of the
    /// stretches that `level` says are at its height.
    fn from_the_lap(track: &Track, at: Vec2, level: impl Fn(f32) -> bool) -> f32 {
        (0..track.sample_count())
            .filter(|&index| level(track.surface_point(index, 0.0).y))
            .map(|index| track.offset_point(index, 0.0).distance(at) - track.wall_at(index))
            .fold(f32::MAX, f32::min)
    }

    #[test]
    fn the_city_stands_out_of_the_way_of_the_lap() {
        each(|city, _, track, terrain| {
            for tower in city.towers {
                // Its foot and its crown, round it or at its corners.
                let square = tower.shape == Shape::Square;
                let near = (0..16)
                    .map(|k| {
                        let way = Vec2::from_angle(std::f32::consts::TAU * k as f32 / 16.0);
                        let out = match square {
                            true => tower.out / way.x.abs().max(way.y.abs()),
                            false => tower.out,
                        };
                        let way = Vec2::from_angle(-tower.heading).rotate(way);
                        let point = tower.at + way * (out + 0.5);
                        from_the_lap(track, point, |high| high < tower.high + 1.0)
                    })
                    .fold(f32::MAX, f32::min);
                assert!(near > 0.5, "{}: {near} m", tower.at);
            }
            for building in city.buildings {
                let foot = city.ground_at(terrain, building.at);
                // (The fort is seen from the ways round it, higher or lower.)
                let near = from_the_lap(track, building.at, |high| high > foot - 5.0);
                let kept = match building.kind {
                    Kind::Fort => 26.0,
                    kind => reach(kind) * 0.8,
                };
                assert!(near > kept, "{:?}: {near} m", building.kind);
                assert!(foot > terrain.water_level(building.at) + 2.0);
            }
            let lots = city.lots(track);
            let houses = lots.iter().flatten().count();
            assert!((200..900).contains(&houses), "{houses} houses");
            let quarters = city.quarters.iter().zip(&lots);
            for (quarter, lot) in
                quarters.flat_map(|(q, lots)| lots.iter().map(move |lot| (q, lot)))
            {
                for corner in lot.corners() {
                    let near = from_the_lap(track, corner, |_| true);
                    assert!(near > 2.0, "{corner}: {near} m");
                    let floor = quarter.level;
                    let ground = terrain.height(corner);
                    // (Paved, and closed to the sea by the walls.)
                    assert!(
                        (floor - 4.0..floor + 0.3).contains(&ground),
                        "{corner}: {ground}"
                    );
                }
            }
        });
    }

    #[test]
    fn a_quarter_that_rises_has_its_highest_houses_at_its_back() {
        each(|city, _, track, _| {
            let mut rising = 0;
            for (quarter, lots) in city.quarters.iter().zip(city.lots(track)) {
                let raised = |lot: &Lot| lot.at.translation.y - quarter.level;
                let terraces = quarter.terraces();
                assert!(terraces.windows(2).all(|ends| ends[1] > ends[0]));
                if quarter.rises == 0.0 {
                    assert!(lots.iter().all(|lot| raised(lot) == 0.0));
                    continue;
                }
                rising += 1;
                let deep = quarter.size().y;
                for lot in &lots {
                    let back = (0..=(10.0 * deep) as usize)
                        .map(|k| 0.1 * k as f32)
                        .min_by(|a, b| {
                            let far = |back: f32| {
                                (quarter.at(0.0, 0.0, back).z - lot.at.translation.z).abs()
                            };
                            far(*a).total_cmp(&far(*b))
                        })
                        .unwrap();
                    let on = terraces.iter().filter(|begin| **begin < back).count() - 1;
                    let off = raised(lot) - quarter.raised(on);
                    assert!(off.abs() < 1e-3, "{back} m back: {off} m off");
                }
                let highest = lots.iter().map(raised).fold(0.0, f32::max);
                assert!((highest - quarter.rises).abs() < 1e-3);
            }
            assert!(rising > 0);
        });
    }

    /// Whoever rides along the walls has the city before them: over the roofs
    /// of its low quarter, by them, the fronts of the houses up the hillside.
    #[test]
    fn the_city_is_seen_from_its_walls() {
        /// How high over the road the camera is, at least (m).
        const EYE: f32 = 2.4;
        /// How high the walls are only by where they cross over it (m).
        const OVER_THE_STREET: f32 = 13.0;
        each(|city, _, track, _| {
            let ride = city.rides[0].span;
            let long = ride.length(track.lap_length());
            let on_the_walls: Vec<Vec3> = (0..(long / 6.0) as usize)
                .map(|k| track.surface_point(track.index_at(ride.from + 6.0 * k as f32), 0.0))
                .collect();
            let (mut by_them, mut over_them, mut down_on) = (0, 0, 0);
            let quarters = city.quarters.iter().zip(city.lots(track));
            for (low, lot) in
                quarters.flat_map(|(q, lots)| lots.into_iter().map(|lot| (q.rises == 0.0, lot)))
            {
                let at = lot.at.translation;
                let road = (on_the_walls.iter())
                    .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
                    .expect("the walls are ridden along");
                let eaves = at.y + lot.house.eaves();
                if low && road.xz().distance(at.xz()) < 60.0 {
                    by_them += 1;
                    // (Their upper floors beside who rides, not only their
                    // roofs; but no street of them to be shut in by.)
                    assert!(
                        eaves < road.y + EYE + 4.5,
                        "{at}: hides the city from {road}"
                    );
                    // (But where the walls climb, to pass over the high
                    // street: there they look down on it.)
                    assert!(
                        eaves > road.y - 5.0 || road.y > OVER_THE_STREET,
                        "{at}: out of sight under {road}"
                    );
                    down_on += (eaves <= road.y - 5.0) as usize;
                } else {
                    over_them += (eaves > road.y + EYE + 1.0) as usize;
                }
            }
            assert!(by_them > 60, "{by_them} by the walls");
            assert!(
                4 * down_on < by_them,
                "{down_on} of {by_them} looked down on"
            );
            assert!(over_them > 60, "{over_them} rise over them");
        });
    }

    #[test]
    fn the_lap_on_the_walls_and_in_the_street_is_over_the_ground() {
        each(|city, _, track, terrain| {
            let spans = city.rides.iter().map(|ride| ride.span);
            for span in spans.chain(city.streets.iter().copied()) {
                let long = span.length(track.lap_length());
                for k in 0..(long / 4.0) as usize {
                    let along = span.from + 4.0 * k as f32;
                    let index = track.index_at(along);
                    for lateral in [-8.5, 0.0, 8.5] {
                        let at = track.offset_point(index, lateral);
                        let over = track.surface_point(index, lateral).y - terrain.height(at);
                        // (Where the lap comes onto it, on its own ground.)
                        assert!(
                            over > 0.04,
                            "{along} m, {lateral}: {over} m over the ground"
                        );
                    }
                }
            }
        });
    }

    /// Nothing drawn hangs in the way of who rides: no face of the city's is
    /// over the road and lower than a rider's head with its bike in the air,
    /// but the road itself.
    #[test]
    fn nothing_of_the_city_is_across_the_lap() {
        each(|city, _, track, terrain| {
            let mut pieces: Vec<(&str, MeshBuilder)> = Vec::new();
            for ride in city.rides {
                let wall = Wall::ridden(track, terrain, ride.span, ride.sea);
                pieces.extend(wall.built().into_iter().map(|piece| ("ride", piece)));
            }
            for wall in city.walls {
                let size = (wall.wide, wall.high);
                let wall = Wall::plain(track, terrain, wall.points, size, wall.sea);
                pieces.extend(wall.built().into_iter().map(|piece| ("wall", piece)));
            }
            for &span in city.streets {
                pieces.extend(
                    street(track, span)
                        .into_iter()
                        .map(|piece| ("street", piece)),
                );
            }
            for &along in city.gates {
                pieces.push(("gate", gate::gate(track, terrain, along)));
            }
            for &span in city.bridges {
                pieces.push(("bridge", landmarks::cable_stayed(track, span, 0.0)));
            }
            let mut across = Vec::new();
            for (name, piece) in pieces {
                let mesh = piece.build();
                let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                for corner in at.as_float3().unwrap().iter().map(|&at| Vec3::from(at)) {
                    let over = |near: &motorust_engine::track::Nearest| {
                        corner.y - track.height_beside(near)
                    };
                    let inside = |near: &motorust_engine::track::Nearest| {
                        near.distance < track.wall_at(near.index) - 0.3
                            && (0.3..4.5).contains(&over(near))
                    };
                    // (On its level, where the lap goes under itself.)
                    let hit = track.nearest_at(corner.xz(), corner.y);
                    if inside(&hit) {
                        let (along, over) = (track.along(&hit), over(&hit));
                        across.push(format!(
                            "{name}: {corner} at {along} m, {} m to the left, {over} m over",
                            hit.lateral
                        ));
                    }
                }
            }
            let some = across.len().min(12);
            assert!(
                across.is_empty(),
                "{}: {:#?}",
                across.len(),
                &across[..some]
            );
        });
    }

    #[test]
    fn a_city_is_not_too_much_to_draw() {
        each(|city, _, track, _| {
            let count = |mesh: MeshBuilder| mesh.build().indices().map_or(0, |all| all.len() / 3);
            let lots = city.lots(track);
            let houses: usize = lots
                .iter()
                .flatten()
                .map(|lot| count(lot.house.built()))
                .sum();
            println!(
                "{houses} triangles in {} houses",
                lots.iter().flatten().count()
            );
            assert!(houses < 450_000, "{houses} triangles in its houses");
        });
    }
}
