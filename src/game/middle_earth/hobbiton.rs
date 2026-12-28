//! Hobbiton, as at Fellowship Road: hobbit holes dug into the hillsides and
//! the hamlets they make. Over each hole the turf of the hill itself comes
//! down to its eaves, its shoulders falling away gently into the land either
//! side, held back before the hole by low walls of dry stone; before it, a
//! garden, its beds of vegetables and of flowers, its path to the gate and
//! its fence, wall or hedge; and, past the gates, the lanes of bare earth
//! between the holes, bushes, walls and lamps along them.
//!
//! All of it lies on the ground as [`Village::height`] gives it: the
//! terrain, and the turf of the holes where it rises over it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};

use crate::game::alpine::kit::{self, bar, drum, flat, lathe, slab};
use motorust_engine::geometry::{fbm, random01, smoothstep};
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::terrain::{GRASS_TILE, Terrain};

/// The turf over a hobbit hole: how much lower than over its door it lies
/// over the ends of its front (a part of its height), as its eaves do; how
/// far over the eaves (m); how far back it runs level into the hill, and in
/// how many metres more it comes down to the land where the hill is not as
/// high as it; in how many it does either side of the front, and before it,
/// beside the garden (m).
const DROOP: f32 = 0.25;
const OVER: f32 = 0.12;
const ROOF_DEEP: f32 = 6.0;
const BEHIND: f32 = 15.0;
const SIDE: f32 = 12.0;
const WING: f32 = 4.2;
/// How far under the land the edge of the turf goes (m), and how close to it
/// the two melt into one (m).
const UNDER: f32 = 0.3;
const BLEND: f32 = 1.6;
/// How far apart the points of the turf are (m).
const TURF_STEP: f32 = 0.6;
/// The walls that hold it back either side of the front: how far they open
/// out by their ends (m), how thick they are and how far over the turf (m).
const FLARE: f32 = 1.7;
const WALL_THICK: f32 = 0.45;
const WALL_OVER: f32 = 0.02;
/// The garden: how far out it reaches either side of the front, and before
/// it (m), and half the width of its gate (m).
const GARDEN_SIDE: f32 = 3.2;
pub(super) const GARDEN_DEEP: f32 = 10.5;
const GATE: f32 = 0.85;
/// How far off the holes the trees keep: over the roof, and round the garden
/// (how far before the front its middle is, and how far it reaches, m).
const ROOF_CLEAR: (f32, f32) = (-5.0, 11.0);
const GARDEN_CLEAR: (f32, f32) = (5.0, 10.0);

const WOOD: Color = Color::srgb(0.42, 0.32, 0.22);
const PICKET_WOOD: Color = Color::srgb(0.5, 0.47, 0.41);
const SOIL: Color = Color::srgb(0.23, 0.15, 0.09);
const STRAW: Color = Color::srgb(0.72, 0.58, 0.32);
const CLOTHES: [Color; 4] = [
    Color::srgb(0.95, 0.94, 0.9),
    Color::srgb(0.75, 0.2, 0.16),
    Color::srgb(0.3, 0.42, 0.66),
    Color::srgb(0.92, 0.85, 0.6),
];
const FLAGS: [Color; 5] = [
    Color::srgb(0.85, 0.18, 0.15),
    Color::srgb(0.95, 0.78, 0.2),
    Color::srgb(0.25, 0.6, 0.3),
    Color::srgb(0.25, 0.42, 0.8),
    Color::srgb(0.95, 0.94, 0.9),
];
/// The flowers of the borders.
const BLOOMS: [Color; 6] = [
    Color::srgb(0.93, 0.42, 0.58),
    Color::srgb(0.96, 0.94, 0.88),
    Color::srgb(0.97, 0.76, 0.2),
    Color::srgb(0.6, 0.42, 0.82),
    Color::srgb(0.88, 0.22, 0.16),
    Color::srgb(0.4, 0.52, 0.9),
];
/// How many shrubs stand about each hole.
const SHRUBS: usize = 22;
const STEM: Color = Color::srgb(0.24, 0.4, 0.14);

/// The lanes and footpaths: how wide (m), a point every so many metres, how
/// high their middles stand over the ground, how far under it their edges
/// go (m), their earth (the sand's grain tinted) down the middle and by the
/// edges, and how far off them the trees keep (m).
pub(super) const PATH_WIDTH: f32 = 2.8;
const PATH_STEP: f32 = 1.0;
pub(super) const PATH_OVER: f32 = 0.2;
const PATH_EDGE: f32 = 0.3;
const PATH_EARTH: Color = Color::srgb(0.86, 0.75, 0.56);
const PATH_VERGE: Color = Color::srgb(0.42, 0.42, 0.26);
const PATH_CLEAR: f32 = 2.8;

/// Low bushes (see [`bush`]): their leaves, tints over the grass's photo, as
/// a hedge's, and the flowers some of them are in; from how wide to how wide
/// they are (m), how high their lumps for how wide, and how far into the
/// ground they stand (m). Along the lanes one every so many metres, to
/// either side by turns, so far from the middle (m), none near the ends.
const BUSH_LEAVES: [Color; 5] = [
    Color::srgb(0.8, 0.95, 0.5),
    Color::srgb(0.66, 0.8, 0.42),
    Color::srgb(0.92, 1.0, 0.6),
    Color::srgb(0.88, 0.82, 0.5),
    Color::srgb(0.52, 0.66, 0.38),
];
const BUSH_FLOWERS: [Color; 3] = [
    Color::srgb(0.95, 0.55, 0.7),
    Color::srgb(0.96, 0.95, 0.9),
    Color::srgb(0.98, 0.82, 0.3),
];
const BUSH_WIDTH: (f32, f32) = (1.1, 2.0);
const BUSH_TALL: f32 = 1.1;
const BUSH_SINK: f32 = 0.15;
const BUSH_EVERY: f32 = 8.0;
const BUSH_BESIDE: f32 = PATH_WIDTH / 2.0 + 1.3;
const BUSH_PATH_ENDS: f32 = 8.0;

/// What stands about a hamlet, made in code, on the ground `at` a place
/// (x, z), turned `turn` radians.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    pub kind: Rustic,
    pub at: Vec2,
    #[serde(default)]
    pub turn: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum Rustic {
    /// A well of stone under a little roof.
    Well,
    /// A haystack round its pole.
    Haystack,
    /// A lantern on a post.
    Lamp,
    /// A post with boards pointing the ways.
    Signpost,
    /// Three straw beehives on their bench.
    Beehives,
    /// A field of vegetables, 12 m by 8, fenced.
    Field,
    /// A small apple tree.
    AppleTree,
    /// A row of tall clipped shrubs across a hillside, 9 m long.
    Shrubs,
    /// Washing hung out on a line between two posts.
    Washing,
    /// A chimney of brick out of the turf, of rooms deeper in the hill.
    Chimney,
    /// Sedge and rushes on a shore, about 7 m of it.
    Reeds,
    /// A jetty of planks, 9 m out over the water from `at`.
    Jetty,
}

impl Rustic {
    /// How far from its middle it reaches (m).
    pub(super) fn reach(self) -> f32 {
        match self {
            Rustic::Field => 7.5,
            Rustic::Haystack | Rustic::AppleTree => 2.2,
            Rustic::Shrubs => 5.0,
            Rustic::Reeds => 4.0,
            Rustic::Jetty => 5.0,
            Rustic::Washing => 3.0,
            Rustic::Well | Rustic::Beehives => 1.6,
            Rustic::Lamp | Rustic::Signpost | Rustic::Chimney => 0.6,
        }
    }
}

/// The greater of `a` and `b`, rounded where they are within `k` of one
/// another, so that two surfaces meet without a crease.
fn smooth_max(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k / 4.0
}

/// From one down to nought as `t` goes from nought to one.
fn fall(t: f32) -> f32 {
    1.0 - smoothstep(0.0, 1.0, t)
}

/// A hobbit hole in its hillside. In its own frame its front faces +Z, its
/// foot at the origin.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bank {
    pub base: Vec3,
    pub rotation: Quat,
    /// How far the front reaches either side of its middle (m).
    pub half_width: f32,
    /// Where the turf ends over the eaves (z, m), and how high the top of
    /// the front is (m).
    pub brow: f32,
    pub top: f32,
}

impl Bank {
    /// The bank of a hole whose front's box goes from `low` to `high`
    /// (scaled).
    pub fn of(low: Vec3, high: Vec3, base: Vec3, rotation: Quat) -> Self {
        Self {
            base,
            rotation,
            half_width: high.x.max(-low.x),
            brow: low.z.lerp(high.z, 0.6),
            top: high.y,
        }
    }

    fn local(&self, at: Vec2) -> Vec2 {
        let p = self.rotation.inverse() * Vec3::new(at.x - self.base.x, 0.0, at.y - self.base.z);
        Vec2::new(p.x, p.z)
    }

    pub fn world(&self, at: Vec2) -> Vec2 {
        let p = self.base + self.rotation * Vec3::new(at.x, 0.0, at.y);
        Vec2::new(p.x, p.z)
    }

    /// The height of its turf over its foot (m) where it is whole, and how
    /// much of it there is at `at` (0 to 1), in its frame.
    fn turf(&self, at: Vec2) -> (f32, f32) {
        let across = (at.x.abs() / self.half_width).min(1.0);
        let height = self.top * (1.0 - DROOP * across * across) + OVER;
        let out = (at.x.abs() - self.half_width).max(0.0) / SIDE;
        let before = (at.y - self.brow).max(0.0) / WING;
        let behind = (self.brow - ROOF_DEEP - at.y).max(0.0) / BEHIND;
        // (Before the front it drops at once, as a bank left to slump.)
        let slump = (1.0 - before.min(1.0)).powf(1.6);
        (height, fall(out) * slump * fall(behind))
    }

    /// How far from its middle the walls beside the front stand, `before`
    /// metres in front of its eaves.
    fn wall(&self, before: f32) -> f32 {
        let t = (before / WING).clamp(0.0, 1.0);
        self.half_width + 0.1 + FLARE * t * t
    }

    /// Whether `at` is in the open before its front, between the walls.
    fn in_court(&self, at: Vec2) -> bool {
        let before = at.y - self.brow;
        (0.0..=WING).contains(&before) && at.x.abs() < self.wall(before)
    }

    /// Whether `at` is there or as near it as a piece of another's turf.
    fn by_court(&self, at: Vec2) -> bool {
        let before = at.y - self.brow;
        (-TURF_STEP..=WING + TURF_STEP).contains(&before)
            && at.x.abs() < self.wall(before) + TURF_STEP
    }

    /// The ground it takes, for the trees to keep off.
    pub fn takes(&self) -> [Footprint; 2] {
        [ROOF_CLEAR, GARDEN_CLEAR].map(|(z, reach)| (self.world(Vec2::new(0.0, z)), reach))
    }
}

/// The ground of the hamlets: the terrain, and the turf of their holes.
pub(super) struct Village<'a> {
    pub terrain: &'a Terrain,
    pub banks: Vec<Bank>,
}

impl Village<'_> {
    /// The turf of the holes at a place (m), just under the terrain where
    /// there is none.
    fn turf(&self, at: Vec2) -> f32 {
        let ground = self.terrain.height(at) - UNDER;
        self.banks.iter().fold(ground, |height, bank| {
            let (up, much) = bank.turf(bank.local(at));
            if much <= 0.0 {
                return height;
            }
            smooth_max(height, ground.lerp(bank.base.y + up, much), BLEND * much)
        })
    }

    /// The height of the ground at a place (m).
    pub fn height(&self, at: Vec2) -> f32 {
        let ground = self.terrain.height(at);
        let open = (self.banks.iter()).any(|bank| bank.in_court(bank.local(at)));
        if open {
            ground
        } else {
            ground.max(self.turf(at))
        }
    }

    pub fn on(&self, at: Vec2, up: f32) -> Vec3 {
        Vec3::new(at.x, self.height(at) + up, at.y)
    }
}

/// The turf of all the holes, as one mesh: positions, normals, colours (the
/// grass's, as the ground's there) and texture coordinates (the ground's).
#[derive(Default)]
pub(super) struct Turf {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Turf {
    fn point(&mut self, village: &Village, at: Vec2) {
        let height = |at: Vec2| village.turf(at);
        let p = Vec3::new(at.x, height(at), at.y);
        let e = 0.15;
        let slope = |way: Vec2| (height(at + way * e) - height(at - way * e)) / (2.0 * e);
        let n = Vec3::new(-slope(Vec2::X), 1.0, -slope(Vec2::Y)).normalize();
        self.positions.push(p.to_array());
        self.normals.push(n.to_array());
        self.colors.push(village.terrain.grass_color(p, n));
        // The grass laid along its slopes as well as over its top.
        self.uvs.push([p.x / GRASS_TILE, (p.z - p.y) / GRASS_TILE]);
    }

    /// A sheet of it through `rows` of places, all as long, those of a row
    /// from left to right seen from before the hole, the rows going back.
    fn sheet(&mut self, village: &Village, bank: &Bank, rows: &[Vec<Vec2>]) {
        let start = self.positions.len() as u32;
        let columns = rows[0].len() as u32;
        // Not over the front of another hole, up or down the hill.
        let others: Vec<&Bank> = (village.banks.iter())
            .filter(|other| other.base != bank.base)
            .collect();
        let covers: Vec<bool> = (rows.iter().flatten())
            .map(|at| bank.world(*at))
            .map(|at| !(others.iter()).any(|other| other.by_court(other.local(at))))
            .collect();
        for at in rows.iter().flatten() {
            self.point(village, bank.world(*at));
        }
        for row in 0..rows.len() as u32 - 1 {
            for column in 0..columns - 1 {
                let a = start + row * columns + column;
                let (b, c, d) = (a + 1, a + columns, a + columns + 1);
                if [a, b, c, d].iter().all(|k| covers[(k - start) as usize]) {
                    self.indices.extend([a, b, c, b, d, c]);
                }
            }
        }
    }

    /// The turf of `bank`: over the hole and back into the hill, and either
    /// side before it down to the ends of its walls.
    fn add(&mut self, village: &Village, bank: &Bank) {
        let steps = |length: f32| (length / TURF_STEP).ceil() as usize;
        let outs: Vec<f32> = (0..=steps(SIDE))
            .map(|k| SIDE * k as f32 / steps(SIDE) as f32)
            .collect();
        let wall = bank.wall(0.0);
        let within = steps(2.0 * wall);
        let mut across: Vec<f32> = outs.iter().rev().map(|out| -wall - out).collect();
        across.extend((1..within).map(|k| wall * (2.0 * k as f32 / within as f32 - 1.0)));
        across.extend(outs.iter().map(|out| wall + out));
        let deep = ROOF_DEEP + BEHIND;
        let rows: Vec<Vec<Vec2>> = (0..=steps(deep))
            .map(|k| bank.brow - deep * k as f32 / steps(deep) as f32)
            .map(|z| across.iter().map(|&x| Vec2::new(x, z)).collect())
            .collect();
        self.sheet(village, bank, &rows);
        for side in [-1.0, 1.0] {
            let rows: Vec<Vec<Vec2>> = (0..=steps(WING))
                .rev()
                .map(|k| WING * k as f32 / steps(WING) as f32)
                .map(|before| {
                    let mut row: Vec<Vec2> = (outs.iter())
                        .map(|out| Vec2::new(side * (bank.wall(before) + out), bank.brow + before))
                        .collect();
                    if side < 0.0 {
                        row.reverse();
                    }
                    row
                })
                .collect();
            self.sheet(village, bank, &rows);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// What the hamlets are drawn with, each part in one mesh for all of them.
#[derive(Default)]
pub(super) struct Hamlets {
    pub turf: Turf,
    /// Stone, straw and timber (see [`kit`]).
    pub works: MeshBuilder,
    /// The leaves of the bushes and the hedges, under the grass's photo.
    pub leaves: MeshBuilder,
    /// Plain colours, seen from either side: pickets, cloth, flags, flowers
    /// and vegetables.
    pub dressing: MeshBuilder,
}

impl Hamlets {
    /// The `count`-th hole's bank and garden.
    pub fn hole(&mut self, village: &Village, bank: &Bank, count: usize) {
        self.turf.add(village, bank);
        self.eaves(village, bank, count);
        self.walls(village, bank);
        self.garden(village, bank, count);
        self.line(village, bank, count);
        self.shrubs(village, bank, count);
    }

    /// Shrubs on the hillside over the hole and down either side of it, thick
    /// by the ends of its front and few up the hill, long grass among them.
    fn shrubs(&mut self, village: &Village, bank: &Bank, count: usize) {
        for k in 0..SHRUBS {
            let seed = (count * 173 + k * 5) as u32;
            let [a, b, c] = [0, 1, 2].map(|n| random01(seed * 3 + n));
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let at = if k < SHRUBS / 2 {
                // By the walls, coming down with them.
                let before = WING * (1.2 * a - 0.1);
                let out = 0.5 + 4.0 * b * b;
                Vec2::new(side * (bank.wall(before) + out), bank.brow + before)
            } else {
                let x = side * (bank.half_width + 9.0) * a;
                Vec2::new(x, bank.brow - 4.5 - 13.0 * b)
            };
            let foot = village.on(bank.world(at), 0.0);
            let width = 1.0 + 1.5 * c;
            bush(&mut self.leaves, &mut self.dressing, foot, width, seed);
        }
        let grass = Color::srgb(0.3, 0.42, 0.13);
        for k in 0..70 {
            let seed = (count * 263 + k * 7) as u32;
            let [a, b] = [0, 1].map(|n| random01(seed * 2 + n));
            let x = (bank.half_width + 8.0) * (2.0 * a - 1.0);
            let at = Vec2::new(x, bank.brow - 0.3 - 9.0 * b * b);
            let foot = bank.world(at);
            let foot = Vec3::new(foot.x, village.height(foot), foot.y);
            for blade in 0..4 {
                let turn = TAU * random01(seed * 5 + blade);
                let way = Vec3::new(turn.cos(), 0.0, turn.sin());
                let across = Vec3::new(-way.z, 0.0, way.x) * 0.05;
                let tip = foot + way * 0.28 + Vec3::Y * (0.4 + 0.3 * random01(seed + blade));
                self.dressing.triangle(
                    [foot - across, foot + across, tip].map(|p| (p, Vec2::ZERO)),
                    Vec3::Y,
                    grass,
                );
            }
        }
    }

    /// The edge of the turf over the front: its thickness, and grass and a
    /// flower or two hanging over the eaves.
    fn eaves(&mut self, village: &Village, bank: &Bank, count: usize) {
        let out = bank.rotation * Vec3::Z;
        let edge = |x: f32| {
            let at = bank.world(Vec2::new(x, bank.brow));
            Vec3::new(at.x, village.turf(at), at.y)
        };
        let wall = bank.wall(0.0);
        let pieces = (2.0 * wall / 0.28) as usize;
        let green = |k: usize, up: f32| {
            let tint = 0.75 + 0.35 * random01((count * 211 + k) as u32);
            let [r, g, b, _] = village
                .terrain
                .grass_color(edge(0.0), Vec3::Y)
                .map(|c| c * tint * up);
            Color::linear_rgb(r * 0.35, g * 0.42, b * 0.22)
        };
        for k in 0..pieces {
            let x = |t: f32| wall * (2.0 * (k as f32 + t) / pieces as f32 - 1.0);
            let (a, b) = (edge(x(0.0)), edge(x(1.0)));
            let down = Vec3::Y * 0.45;
            self.dressing.quad(
                [a, b, b - down, a - down].map(|p| (p, Vec2::ZERO)),
                out,
                green(k, 0.6),
            );
            for blade in 0..3 {
                let seed = (count * 997 + k * 3 + blade) as u32;
                let t = (blade as f32 + random01(seed)) / 3.0;
                let root = a.lerp(b, t) + Vec3::Y * 0.05;
                let long = 0.25 + 0.3 * random01(seed + 5000);
                let side = (b - a) * 0.22;
                let tip = root + out * 0.22 - Vec3::Y * long;
                self.dressing.triangle(
                    [root - side, root + side, tip].map(|p| (p, Vec2::ZERO)),
                    out + Vec3::Y,
                    green(k + blade, 1.15),
                );
            }
        }
        // Flowers growing in the turf over the door.
        for k in 0..14 {
            let seed = (count * 71 + k) as u32;
            let x = bank.half_width * (2.0 * random01(seed * 3) - 1.0);
            let z = bank.brow - 0.4 - 3.5 * random01(seed * 3 + 1);
            let at = bank.world(Vec2::new(x, z));
            let foot = Vec3::new(at.x, village.turf(at), at.y);
            self.flower(foot, 0.35, seed, BLOOMS[1 + seed as usize % 2]);
        }
    }

    /// The walls of dry stone that hold the turf back either side.
    fn walls(&mut self, village: &Village, bank: &Bank) {
        const PIECES: usize = 8;
        for side in [-1.0, 1.0] {
            let at = |k: usize, off: f32| {
                let before = WING * k as f32 / PIECES as f32;
                bank.world(Vec2::new(
                    side * (bank.wall(before) + off),
                    bank.brow + before,
                ))
            };
            let foot = |at: Vec2| village.terrain.height(at) - 0.3;
            let tops: Vec<f32> = (0..=PIECES)
                .map(|k| {
                    let (inner, outer) = (at(k, 0.0), at(k, WALL_THICK));
                    let turf = village.turf(outer).max(village.turf(inner));
                    (turf + WALL_OVER).max(village.terrain.height(inner) + 0.35)
                })
                .collect();
            for k in 0..PIECES {
                let ends = |off: f32| {
                    [k, k + 1].map(|k| {
                        let p = at(k, off);
                        (Vec3::new(p.x, foot(p), p.y), Vec3::new(p.x, tops[k], p.y))
                    })
                };
                let inside = bank.rotation * Vec3::X * -side;
                let [near, far] = [ends(0.0), ends(WALL_THICK)];
                let face = |[(a, up_a), (b, up_b)]: [(Vec3, Vec3); 2]| [a, b, up_b, up_a];
                flat(&mut self.works, face(near), inside, kit::STONE);
                flat(&mut self.works, face(far), -inside, kit::STONE);
                let top = [near[0].1, near[1].1, far[1].1, far[0].1];
                flat(&mut self.works, top, Vec3::Y, kit::PALE_STONE);
            }
            let [a, b] = [0.0, WALL_THICK].map(|off| at(PIECES, off));
            let end = |p: Vec2, up: f32| Vec3::new(p.x, up, p.y);
            let up = tops[PIECES];
            let corners = [end(a, foot(a)), end(b, foot(b)), end(b, up), end(a, up)];
            flat(
                &mut self.works,
                corners,
                bank.rotation * Vec3::Z,
                kit::STONE,
            );
        }
    }

    /// The garden before the hole: round it from the ends of its walls a
    /// fence of pickets, a low wall or a hedge; its gate; the path from the
    /// door to it; vegetables on one side, flowers on the other.
    fn garden(&mut self, village: &Village, bank: &Bank, count: usize) {
        let front = bank.brow + GARDEN_DEEP;
        let (from, wide) = (bank.brow + WING, bank.half_width + GARDEN_SIDE);
        // Its edge: a rounded corner between the wall's end and the gate.
        let edge = |t: f32| {
            let (sin, cos) = (t * FRAC_PI_2).sin_cos();
            Vec2::new(
                bank.wall(WING) + (wide - bank.wall(WING)) * (2.0 * t).min(1.0),
                from,
            )
            .lerp(
                Vec2::new(
                    GATE + (wide - GATE) * cos.abs().powf(0.6),
                    from + (front - from) * sin.powf(0.6),
                ),
                (3.0 * t).min(1.0),
            )
        };
        for side in [-1.0, 1.0] {
            let line: Vec<Vec2> = (0..=60)
                .map(|k| edge(k as f32 / 60.0))
                .map(|p| bank.world(Vec2::new(side * p.x, p.y)))
                .collect();
            let line = spaced(&line, 0.5);
            match count % 3 {
                0 => self.pickets(village, &line),
                1 => self.low_wall(village, &line),
                _ => self.hedge(village, &line, (count * 2 + (side > 0.0) as usize) as u32),
            }
            // The gate's post, and its leaf, standing open.
            let post = bank.world(Vec2::new(side * GATE, front));
            let foot = village.on(post, -0.3);
            self.dressing
                .beam(foot, foot + Vec3::Y * 1.75, 0.16, 0.16, WOOD);
        }
        let hinge = village.on(bank.world(Vec2::new(GATE, front)), 0.0);
        let way = bank.rotation * Vec3::new(0.45, 0.0, -1.0).normalize();
        for up in [0.3, 0.8] {
            let a = hinge + Vec3::Y * up;
            self.dressing
                .beam(a, a + way * 1.4, 0.05, 0.08, PICKET_WOOD);
        }
        for k in 0..6 {
            let a = hinge + way * (0.12 + 0.25 * k as f32) + Vec3::Y * 0.12;
            self.dressing
                .beam(a, a + Vec3::Y * 0.9, 0.08, 0.04, PICKET_WOOD);
        }
        if count.is_multiple_of(2) {
            self.arch(village, bank, front, count as u32);
        }
        // Flagstones to the door.
        let mut z = bank.brow + 1.0;
        let mut k = 0;
        while z < front - 0.2 {
            let seed = (count * 83 + k) as u32;
            let x = 0.35 * (random01(seed) - 0.5) + 0.25 * (z * 0.9).sin();
            let on = village.on(bank.world(Vec2::new(x, z)), 0.03);
            let turn = bank.rotation * Quat::from_rotation_y(0.5 * (random01(seed + 40) - 0.5));
            let size = Vec3::new(1.15 + 0.35 * random01(seed + 80), 0.14, 0.72);
            let at = Transform::from_translation(on).with_rotation(turn);
            slab(&mut self.works, at, size, kit::PALE_STONE);
            z += 0.86;
            k += 1;
        }
        // Vegetables on the left (the right, every other one), in two beds.
        let side = if count.is_multiple_of(2) { -1.0 } else { 1.0 };
        for (k, z) in [bank.brow + 4.4, bank.brow + 7.5].into_iter().enumerate() {
            let middle = Vec2::new(side * (bank.half_width * 0.5 + 1.4), z);
            self.bed(
                village,
                bank,
                middle,
                Vec2::new(4.2, 2.3),
                (count * 5 + k) as u32,
            );
        }
        // Flowers on the other, along the fence, and by the walls.
        for k in 0..64 {
            let seed = (count * 401 + k * 3) as u32;
            let along = random01(seed);
            let p = edge(0.12 + 0.8 * along);
            let into = 0.5 + 1.5 * random01(seed + 1);
            let at = Vec2::new(-side * (p.x - into * 0.8), p.y - into * 0.8);
            if at.x.abs() < 1.2 {
                continue;
            }
            // In drifts of a colour.
            let color = BLOOMS[(count + (along * 7.0) as usize) % BLOOMS.len()];
            let foot = village.on(bank.world(at), 0.0);
            self.flower(foot, 0.55 + 0.4 * random01(seed + 2), seed, color);
        }
        for k in 0..26 {
            let seed = (count * 577 + k * 3) as u32;
            let end = if k % 2 == 0 { 1.0 } else { -1.0 };
            let before = 1.0 + (WING - 1.2) * random01(seed);
            let x = end * (bank.wall(before) - 0.45 - 0.4 * random01(seed + 1));
            let foot = village.on(bank.world(Vec2::new(x, bank.brow + before)), 0.0);
            let color = BLOOMS[(count + 2 + k % 2) % BLOOMS.len()];
            self.flower(foot, 0.5 + 0.35 * random01(seed + 2), seed, color);
        }
        // And a bench, beehives or a pile of logs among them.
        let spot = Vec2::new(-side * (bank.half_width * 0.62), bank.brow + 3.2);
        let on = Transform::from_translation(village.on(bank.world(spot), 0.0))
            .with_rotation(bank.rotation);
        match count % 3 {
            0 => bench(&mut self.works, on),
            1 => beehives(&mut self.works, on),
            _ => logs(&mut self.works, on),
        }
        // Bushes at the corners of the garden, outside it.
        for (k, t) in [0.1, 0.3, 0.42].into_iter().enumerate() {
            for side in [-1.0, 1.0] {
                let p = edge(t) + Vec2::new(1.3, 0.5);
                let foot = village.on(bank.world(Vec2::new(side * p.x, p.y)), 0.0);
                let seed = (count * 12 + k * 2 + (side > 0.0) as usize) as u32;
                let width = BUSH_WIDTH.0.lerp(BUSH_WIDTH.1, random01(seed * 7 + 1));
                bush(&mut self.leaves, &mut self.dressing, foot, width, seed);
            }
        }
    }

    /// An arch over the gate, roses climbing it.
    fn arch(&mut self, village: &Village, bank: &Bank, front: f32, seed: u32) {
        let foot = village.on(bank.world(Vec2::new(0.0, front)), 0.0);
        let point = |t: f32, deep: f32| {
            let (sin, cos) = (PI * t).sin_cos();
            foot + bank.rotation * Vec3::new(-cos * (GATE + 0.15), 1.6 + 1.05 * sin, deep)
        };
        for deep in [-0.35, 0.35] {
            for k in 0..8 {
                let (a, b) = (
                    point(k as f32 / 8.0, deep),
                    point((k + 1) as f32 / 8.0, deep),
                );
                self.dressing.beam(a, b, 0.07, 0.07, PICKET_WOOD);
            }
            for t in [0.0, 1.0] {
                let top = point(t, deep);
                self.dressing
                    .beam(top - Vec3::Y * 1.9, top, 0.07, 0.07, PICKET_WOOD);
            }
        }
        for k in 0..34 {
            let seed = seed * 131 + k;
            let t = random01(seed) * 1.5 - 0.25;
            let deep = 0.8 * (random01(seed + 700) - 0.5);
            let at = if (0.0..1.0).contains(&t) {
                point(t, deep)
            } else {
                point(t.clamp(0.0, 1.0), deep) - Vec3::Y * 1.4 * random01(seed + 900)
            };
            let color = if k % 3 == 0 { BLOOMS[0] } else { STEM };
            self.tuft(at, 0.2, seed, color);
        }
    }

    /// A few leaves or petals about `at`, `size` metres across.
    fn tuft(&mut self, at: Vec3, size: f32, seed: u32, color: Color) {
        for k in 0..3 {
            let turn = TAU * random01(seed * 5 + k) + k as f32;
            let across = Vec3::new(turn.cos(), 0.25, turn.sin()) * size;
            let up = Vec3::new(-turn.sin() * 0.4, 1.0, turn.cos() * 0.4) * size;
            self.dressing.quad(
                [at - across, at + up, at + across, at - up].map(|p| (p, Vec2::ZERO)),
                Vec3::Y,
                color,
            );
        }
    }

    /// A flower `tall` metres high: its leaves and its heads.
    fn flower(&mut self, foot: Vec3, tall: f32, seed: u32, color: Color) {
        for k in 0..3 {
            let turn = TAU * (random01(seed * 9 + 1) + k as f32 / 3.0);
            let way = Vec3::new(turn.cos(), 0.0, turn.sin());
            let across = Vec3::new(-way.z, 0.0, way.x) * 0.07;
            let tip = foot + way * tall * 0.35 + Vec3::Y * tall * 0.75;
            self.dressing.triangle(
                [foot - across, foot + across, tip].map(|p| (p, Vec2::ZERO)),
                Vec3::Y,
                STEM,
            );
            let head = foot + way * tall * 0.22 + Vec3::Y * tall * (0.8 + 0.1 * k as f32);
            let size = 0.13;
            let side = Vec3::new(-way.z, 0.0, way.x) * size;
            let up = (Vec3::Y * 0.7 - way * 0.7) * size;
            self.dressing.quad(
                [head - side, head + up, head + side, head - up].map(|p| (p, Vec2::ZERO)),
                Vec3::Y,
                color,
            );
        }
    }

    /// A bed of vegetables, `size` metres, its `middle` in the hole's frame:
    /// its soil in ridges, a board round it, and a row of one kind on each.
    fn bed(&mut self, village: &Village, bank: &Bank, middle: Vec2, size: Vec2, seed: u32) {
        let frame = |p: Vec2| bank.world(middle + p);
        self.plot(village, &frame, size, seed);
        let half = size / 2.0;
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        for k in 0..4 {
            let [a, b] = [corners[k], corners[(k + 1) % 4]]
                .map(|(x, z)| village.on(frame(Vec2::new(x, z) * half), 0.08));
            self.dressing.beam(a, b, 0.07, 0.24, WOOD);
        }
    }

    fn plot(&mut self, village: &Village, frame: &dyn Fn(Vec2) -> Vec2, size: Vec2, seed: u32) {
        const ROW: f32 = 0.76;
        let rows = (size.y / ROW).round() as usize;
        let row = size.y / rows as f32;
        for r in 0..rows {
            let z = (r as f32 + 0.5) * row - size.y / 2.0;
            let pieces = (size.x / 2.5).ceil() as usize;
            for k in 0..pieces {
                let x = |t: f32| size.x * ((k as f32 + t) / pieces as f32 - 0.5);
                let p = |t: f32, off: f32, up: f32| village.on(frame(Vec2::new(x(t), z + off)), up);
                let out = p(0.0, 1.0, 0.0) - p(0.0, 0.0, 0.0);
                for (off, facing) in [(-row / 2.0, -out), (row / 2.0, out)] {
                    let corners = [
                        p(0.0, off, 0.03),
                        p(1.0, off, 0.03),
                        p(1.0, 0.0, 0.2),
                        p(0.0, 0.0, 0.2),
                    ];
                    self.dressing.quad(
                        corners.map(|p| (p, Vec2::ZERO)),
                        facing + Vec3::Y * 2.0,
                        SOIL,
                    );
                }
            }
            let kind = (seed as usize + r) % 4;
            let apart = [0.7, 0.4, 1.1, 0.55][kind];
            let count = (size.x / apart) as usize;
            for k in 0..count {
                let seed = seed * 389 + (r * 53 + k) as u32;
                let x = (k as f32 + 0.5 + 0.2 * (random01(seed) - 0.5)) * apart - size.x / 2.0;
                let foot = village.on(frame(Vec2::new(x, z)), 0.18);
                self.vegetable(foot, kind, seed);
            }
        }
    }

    /// A cabbage, a carrot's top, a pumpkin or beans up their cane.
    fn vegetable(&mut self, foot: Vec3, kind: usize, seed: u32) {
        let on = Transform::from_translation(foot);
        let tint = 0.85 + 0.3 * random01(seed + 3);
        let of = |r: f32, g: f32, b: f32| Color::srgb(r * tint, g * tint, b * tint);
        match kind {
            0 => {
                let profile = [(0.0, 0.0), (0.3, 0.14), (0.16, 0.32), (0.0, 0.34)];
                drum(&mut self.dressing, on, &profile, 6, |ring| {
                    [of(0.3, 0.5, 0.3), of(0.45, 0.65, 0.38), of(0.6, 0.76, 0.46)][ring.min(2)]
                });
            }
            1 => self.tuft(foot + Vec3::Y * 0.12, 0.2, seed, of(0.36, 0.6, 0.18)),
            2 => {
                let profile = [
                    (0.0, 0.0),
                    (0.26, 0.05),
                    (0.3, 0.2),
                    (0.14, 0.36),
                    (0.0, 0.34),
                ];
                drum(&mut self.dressing, on, &profile, 7, |_| of(0.92, 0.45, 0.1));
                self.tuft(
                    foot + Vec3::new(0.4, 0.1, 0.1),
                    0.22,
                    seed,
                    of(0.26, 0.45, 0.15),
                );
            }
            _ => {
                self.dressing.beam(
                    foot,
                    foot + Vec3::Y * 1.5,
                    0.035,
                    0.035,
                    Color::srgb(0.6, 0.48, 0.3),
                );
                for k in 0..3 {
                    let up = 0.3 + 0.42 * k as f32;
                    self.tuft(foot + Vec3::Y * up, 0.2, seed + k, of(0.26, 0.48, 0.15));
                }
            }
        }
    }

    /// A fence of weathered pickets along a line of places half a metre apart.
    fn pickets(&mut self, village: &Village, line: &[Vec2]) {
        for (k, at) in line.iter().enumerate() {
            let foot = village.on(*at, -0.2);
            let tall = 1.1 + 0.08 * random01(k as u32);
            self.dressing
                .beam(foot, foot + Vec3::Y * tall, 0.1, 0.06, PICKET_WOOD);
        }
        for pair in line.windows(2) {
            for up in [0.28, 0.68] {
                let [a, b] = [pair[0], pair[1]].map(|at| village.on(at, up));
                self.dressing.beam(a, b, 0.04, 0.07, PICKET_WOOD);
            }
        }
    }

    /// A low wall of dry stone along a line of places.
    fn low_wall(&mut self, village: &Village, line: &[Vec2]) {
        for pair in line.windows(2) {
            let across = (pair[1] - pair[0]).normalize_or_zero().perp() * 0.22;
            let out = Vec3::new(across.x, 0.0, across.y);
            let up = |at: Vec2| 0.78 + 0.12 * fbm(at / 1.7, 2);
            for side in [-1.0, 1.0] {
                let [a, b] = [pair[0], pair[1]].map(|at| at + across * side);
                let corners = [
                    village.on(a, -0.35),
                    village.on(b, -0.35),
                    village.on(b, up(pair[1])),
                    village.on(a, up(pair[0])),
                ];
                flat(&mut self.works, corners, out * side, kit::STONE);
            }
            let top = [
                (pair[0], -1.0),
                (pair[1], -1.0),
                (pair[1], 1.0),
                (pair[0], 1.0),
            ]
            .map(|(at, side)| village.on(at + across * side, up(at)));
            flat(&mut self.works, top, Vec3::Y, kit::PALE_STONE);
        }
        let ends = [(line.first(), 1), (line.last(), 0)];
        for (end, _) in ends {
            if let Some(at) = end {
                let foot = Transform::from_translation(village.on(*at, 0.3));
                slab(
                    &mut self.works,
                    foot,
                    Vec3::new(0.52, 1.3, 0.52),
                    kit::STONE,
                );
            }
        }
    }

    /// A clipped hedge along a line of places.
    fn hedge(&mut self, village: &Village, line: &[Vec2], seed: u32) {
        for (k, at) in line.iter().enumerate().step_by(2) {
            let foot = village.on(*at, 0.0);
            let seed = seed * 97 + k as u32;
            let width = 1.15 + 0.25 * random01(seed);
            bush(&mut self.leaves, &mut self.dressing, foot, width, seed);
        }
    }

    /// Behind the turf's edge, washing on a line between two posts, or, on
    /// every other hole, bunting between two poles over its garden.
    fn line(&mut self, village: &Village, bank: &Bank, count: usize) {
        let washing = count.is_multiple_of(2);
        let (from, to, tall, sag) = if washing {
            let z = bank.brow - 7.0;
            (Vec2::new(-1.0, z), Vec2::new(4.6, z + 0.6), 2.0, 0.18)
        } else {
            let wide = bank.half_width + 2.4;
            let z = bank.brow + 8.6;
            (Vec2::new(-wide, z), Vec2::new(wide, z), 3.6, 0.6)
        };
        let feet = [from, to].map(|at| village.on(bank.world(at), -0.3));
        let tops = feet.map(|foot| foot + Vec3::Y * (tall + 0.3));
        for (foot, top) in feet.into_iter().zip(tops) {
            self.dressing.beam(foot, top, 0.1, 0.1, WOOD);
        }
        let facing = bank.rotation * Vec3::Z;
        self.hung(tops, sag, facing, washing, count);
    }

    /// A line between two places, sagging, washing pegged to it or flags.
    fn hung(&mut self, tops: [Vec3; 2], sag: f32, facing: Vec3, washing: bool, count: usize) {
        const PIECES: usize = 8;
        let line = |t: f32| tops[0].lerp(tops[1], t) - Vec3::Y * (sag * 4.0 * t * (1.0 - t) + 0.05);
        for k in 0..PIECES {
            let [a, b] = [k, k + 1].map(|k| line(k as f32 / PIECES as f32));
            self.dressing
                .beam(a, b, 0.03, 0.03, Color::srgb(0.85, 0.82, 0.75));
        }
        let along = (tops[1] - tops[0]).normalize_or_zero();
        if washing {
            let sizes = [(0.55, 0.7), (0.9, 1.0), (0.45, 0.55), (0.7, 0.8)];
            for (k, (wide, long)) in sizes.into_iter().enumerate() {
                let at = line(0.2 + 0.2 * k as f32);
                let half = along * wide / 2.0;
                let down = Vec3::Y * long;
                self.dressing.quad(
                    [at - half, at + half, at + half - down, at - half - down]
                        .map(|p| (p, Vec2::ZERO)),
                    facing,
                    CLOTHES[k],
                );
            }
        } else {
            const COUNT: usize = 17;
            for k in 0..COUNT {
                let at = line((k as f32 + 0.5) / COUNT as f32);
                let half = along * 0.2;
                self.dressing.triangle(
                    [at - half, at + half, at - Vec3::Y * 0.45].map(|p| (p, Vec2::ZERO)),
                    facing,
                    FLAGS[(k + count) % FLAGS.len()],
                );
            }
        }
    }

    /// Low bushes along the lanes, out of what is `taken`, and walls or
    /// fences along stretches of them.
    pub fn along_lanes(&mut self, village: &Village, paths: &[&[Vec2]], taken: &[Footprint]) {
        for (at, seed) in path_bush_spots(paths, taken) {
            let ground = village.height(at);
            if ground > village.terrain.water_level(at) + 0.3 {
                let width = BUSH_WIDTH.0.lerp(BUSH_WIDTH.1, random01(seed * 7 + 1));
                let foot = Vec3::new(at.x, ground, at.y);
                bush(&mut self.leaves, &mut self.dressing, foot, width, seed);
            }
        }
    }

    /// What stands about the hamlet.
    pub fn thing(&mut self, village: &Village, thing: &Thing, seed: u32) {
        let turn = Quat::from_rotation_y(thing.turn);
        let on = Transform::from_translation(village.on(thing.at, 0.0)).with_rotation(turn);
        let put = |x: f32, y: f32, z: f32| on.transform_point(Vec3::new(x, y, z));
        let works = &mut self.works;
        match thing.kind {
            Rustic::Well => {
                let profile = [
                    (1.1, -0.4),
                    (1.1, 0.9),
                    (1.15, 1.0),
                    (0.75, 1.0),
                    (0.75, 0.2),
                    (0.0, 0.2),
                ];
                drum(works, on, &profile, 12, |ring| {
                    [
                        kit::STONE,
                        kit::PALE_STONE,
                        kit::PALE_STONE,
                        kit::STONE,
                        kit::DARK,
                    ][ring.min(4)]
                });
                for x in [-1.0, 1.0] {
                    bar(works, put(x, 0.0, 0.0), put(x, 2.7, 0.0), 0.14, kit::TIMBER);
                }
                bar(
                    works,
                    put(-1.1, 2.0, 0.0),
                    put(1.1, 2.0, 0.0),
                    0.12,
                    kit::TIMBER,
                );
                for z in [-1.0, 1.0] {
                    let corners = [
                        put(-1.4, 2.4, z),
                        put(1.4, 2.4, z),
                        put(1.4, 3.2, 0.0),
                        put(-1.4, 3.2, 0.0),
                    ];
                    let out = turn * Vec3::new(0.0, 1.0, z);
                    flat(works, corners, out, kit::SHINGLES[1]);
                    let under = corners.map(|p| p - Vec3::Y * 0.06);
                    flat(works, under, -out, kit::TIMBER);
                }
            }
            Rustic::Haystack => {
                let profile = [
                    (1.45, -0.3),
                    (1.75, 1.0),
                    (1.9, 1.5),
                    (1.1, 2.6),
                    (0.0, 3.5),
                ];
                drum(works, on, &profile, 11, |_| kit::HAY);
                bar(
                    works,
                    put(0.0, 3.0, 0.0),
                    put(0.0, 4.0, 0.0),
                    0.12,
                    kit::TIMBER,
                );
            }
            Rustic::Lamp => {
                bar(
                    works,
                    put(0.0, -0.3, 0.0),
                    put(0.0, 2.6, 0.0),
                    0.14,
                    kit::TIMBER,
                );
                bar(
                    works,
                    put(0.0, 2.5, 0.0),
                    put(0.65, 2.5, 0.0),
                    0.09,
                    kit::TIMBER,
                );
                let lamp = Transform::from_translation(put(0.6, 2.0, 0.0)).with_rotation(turn);
                slab(works, lamp, Vec3::new(0.26, 0.36, 0.26), kit::YELLOW);
                let cap = Transform::from_translation(put(0.6, 2.23, 0.0)).with_rotation(turn);
                slab(works, cap, Vec3::new(0.36, 0.08, 0.36), kit::DARK);
            }
            Rustic::Signpost => {
                bar(
                    works,
                    put(0.0, -0.3, 0.0),
                    put(0.0, 3.0, 0.0),
                    0.16,
                    kit::TIMBER,
                );
                for (k, way) in [0.3_f32, 2.4, 4.3].into_iter().enumerate() {
                    let up = 2.7 - 0.36 * k as f32;
                    let (sin, cos) = way.sin_cos();
                    let (a, b) = (put(0.0, up, 0.0), put(1.3 * cos, up, 1.3 * sin));
                    works.beam(a, b, 0.05, 0.26, kit::WOODS[2]);
                }
            }
            Rustic::Beehives => beehives(works, on),
            Rustic::Reeds => {
                let greens = [
                    Color::srgb(0.36, 0.44, 0.16),
                    Color::srgb(0.52, 0.5, 0.24),
                    Color::srgb(0.27, 0.4, 0.15),
                ];
                for k in 0..11 {
                    let seed = seed * 59 + k;
                    let [a, b, c] = [0, 1, 2].map(|n| random01(seed * 3 + n));
                    let p = put(7.0 * (a - 0.5), 0.0, 3.6 * (b - 0.5));
                    let foot = village.on(Vec2::new(p.x, p.z), -0.1);
                    let tall = 0.8 + 0.9 * c;
                    for blade in 0..11 {
                        let turn = TAU * (blade as f32 / 11.0 + 0.1 * random01(seed + blade));
                        let way = Vec3::new(turn.cos(), 0.0, turn.sin());
                        let lean = 0.25 + 0.5 * random01(seed * 7 + blade);
                        let across = Vec3::new(-way.z, 0.0, way.x) * 0.07;
                        let tip = foot + (way * lean * 0.7 + Vec3::Y) * tall;
                        self.dressing.triangle(
                            [foot - across, foot + across, tip].map(|p| (p, Vec2::ZERO)),
                            Vec3::Y,
                            greens[(k + blade) as usize % 3],
                        );
                    }
                }
            }
            Rustic::Jetty => {
                let up = on.translation.y.max(village.terrain.water_level(thing.at)) + 0.55;
                let place = |x: f32, y: f32, z: f32| {
                    let p = put(x, 0.0, z);
                    Vec3::new(p.x, up + y, p.z)
                };
                for k in 0..22 {
                    let z = -0.5 + 0.43 * k as f32;
                    let tilt = 0.03 * (random01(seed * 31 + k) - 0.5);
                    works.beam(
                        place(-0.95, tilt, z),
                        place(0.95, -tilt, z),
                        0.38,
                        0.07,
                        kit::WOODS[(k % 3) as usize],
                    );
                }
                for z in [0.5, 3.2, 6.0, 8.6] {
                    for x in [-0.95, 0.95] {
                        bar(
                            works,
                            place(x, -3.0, z),
                            place(x, 0.7, z),
                            0.16,
                            kit::TIMBER,
                        );
                    }
                }
            }
            Rustic::Shrubs => {
                for k in 0..11 {
                    let seed = seed * 41 + k;
                    let [a, b, c] = [0, 1, 2].map(|n| random01(seed * 3 + n));
                    let p = put(0.86 * (k as f32 - 5.0), 0.0, 0.5 * (a - 0.5));
                    let foot = village.on(Vec2::new(p.x, p.z), 0.0);
                    // Two lumps, one over the other: taller than wide.
                    for up in [0.0, 0.75 + 0.4 * b] {
                        let foot = foot + Vec3::Y * up;
                        let width = 1.35 + 0.4 * c - 0.3 * up;
                        bush(&mut self.leaves, &mut self.dressing, foot, width, seed);
                    }
                }
            }
            Rustic::Washing => {
                let tops = [-2.8, 2.8].map(|x| {
                    let p = put(x, 0.0, 0.0);
                    let foot = village.on(Vec2::new(p.x, p.z), -0.3);
                    let top = foot + Vec3::Y * 2.3;
                    self.dressing.beam(foot, top, 0.1, 0.1, WOOD);
                    top
                });
                self.hung(tops, 0.18, turn * Vec3::Z, true, seed as usize);
            }
            Rustic::Chimney => {
                let brick = Color::srgb(0.42, 0.2, 0.13);
                let block = |y: f32, size: Vec3, color: Color| {
                    let at = Transform::from_translation(put(0.0, y, 0.0)).with_rotation(turn);
                    (at, size, color)
                };
                for (at, size, color) in [
                    block(0.7, Vec3::new(1.0, 2.6, 0.75), brick),
                    block(
                        2.05,
                        Vec3::new(1.2, 0.16, 0.95),
                        Color::srgb(0.5, 0.45, 0.4),
                    ),
                    block(
                        2.35,
                        Vec3::new(0.34, 0.5, 0.34),
                        Color::srgb(0.55, 0.28, 0.16),
                    ),
                ] {
                    slab(&mut self.dressing, at, size, color);
                }
            }
            Rustic::Field => {
                let frame = |p: Vec2| {
                    let p = on.transform_point(Vec3::new(p.x, 0.0, p.y));
                    Vec2::new(p.x, p.z)
                };
                let half = Vec2::new(6.0, 4.0);
                self.plot(village, &frame, 2.0 * half - 1.4, seed);
                // Its fence, a way in at the near side.
                let corners = [
                    (-0.9, half.y),
                    (-half.x, half.y),
                    (-half.x, -half.y),
                    (half.x, -half.y),
                    (half.x, half.y),
                    (0.9, half.y),
                ];
                let line: Vec<Vec2> = corners.map(|p| frame(p.into())).to_vec();
                self.rails(village, &spaced(&line, 1.9));
            }
            Rustic::AppleTree => {
                let lean = 0.3 * (random01(seed) - 0.5);
                let crotch = put(lean, 1.5, 0.0);
                let bark = kit::WOODS[3];
                bar(works, put(0.0, -0.3, 0.0), crotch, 0.3, bark);
                for (x, z) in [(0.9, 0.3), (-0.8, 0.5), (0.1, -0.9)] {
                    bar(works, crotch, put(x, 2.4, z), 0.14, bark);
                }
                for (k, (x, y, z)) in [
                    (0.0, 1.9, 0.0),
                    (1.0, 1.6, 0.4),
                    (-0.9, 1.7, 0.6),
                    (0.1, 1.6, -1.0),
                ]
                .into_iter()
                .enumerate()
                {
                    let seed = seed * 17 + k as u32;
                    let at = put(x, y, z);
                    bush(&mut self.leaves, &mut self.dressing, at, 2.5, seed);
                    for apple in 0..5 {
                        let turn = TAU * random01(seed * 11 + apple);
                        let off = Vec3::new(1.15 * turn.cos(), 0.55, 1.15 * turn.sin());
                        self.tuft(
                            at + off,
                            0.1,
                            seed + apple,
                            BLOOMS[4 - 2 * (apple as usize % 2)],
                        );
                    }
                }
            }
        }
    }

    /// A fence of posts and two rails through places a rail apart.
    fn rails(&mut self, village: &Village, line: &[Vec2]) {
        for at in line {
            let foot = village.on(*at, -0.3);
            self.dressing
                .beam(foot, foot + Vec3::Y * 1.45, 0.13, 0.13, WOOD);
        }
        for pair in line.windows(2) {
            for up in [0.45, 0.95] {
                let [a, b] = [pair[0], pair[1]].map(|at| village.on(at, up));
                self.dressing.beam(a, b, 0.05, 0.11, WOOD);
            }
        }
    }
}

fn bench(works: &mut MeshBuilder, on: Transform) {
    let put = |x: f32, y: f32, z: f32| Transform {
        translation: on.transform_point(Vec3::new(x, y, z)),
        ..on
    };
    slab(
        works,
        put(0.0, 0.48, 0.0),
        Vec3::new(1.9, 0.08, 0.45),
        kit::WOODS[2],
    );
    slab(
        works,
        put(0.0, 0.85, -0.24),
        Vec3::new(1.9, 0.4, 0.07),
        kit::WOODS[2],
    );
    for x in [-0.8, 0.8] {
        slab(
            works,
            put(x, 0.2, 0.0),
            Vec3::new(0.1, 0.5, 0.4),
            kit::TIMBER,
        );
    }
}

/// Three hives of coiled straw on a bench.
fn beehives(works: &mut MeshBuilder, on: Transform) {
    let put = |x: f32, y: f32, z: f32| Transform {
        translation: on.transform_point(Vec3::new(x, y, z)),
        ..on
    };
    slab(
        works,
        put(0.0, 0.5, 0.0),
        Vec3::new(2.5, 0.09, 0.65),
        kit::WOODS[1],
    );
    for x in [-1.1, 1.1] {
        slab(
            works,
            put(x, 0.2, 0.0),
            Vec3::new(0.12, 0.55, 0.5),
            kit::TIMBER,
        );
    }
    let profile = [
        (0.33, 0.0),
        (0.36, 0.14),
        (0.32, 0.32),
        (0.2, 0.48),
        (0.0, 0.56),
    ];
    for x in [-0.8, 0.0, 0.8] {
        lathe(works, put(x, 0.55, 0.0), &profile, (10, 6), |_| STRAW);
        let door = put(x, 0.63, 0.35);
        slab(works, door, Vec3::new(0.12, 0.1, 0.04), kit::DARK);
    }
}

/// Logs stacked for the winter.
fn logs(works: &mut MeshBuilder, on: Transform) {
    for row in 0..4 {
        for k in 0..6 - row {
            let x = (k as f32 - (5 - row) as f32 / 2.0) * 0.32;
            let up = 0.16 + 0.28 * row as f32;
            let [a, b] = [-0.55, 0.55].map(|z| on.transform_point(Vec3::new(x, up, z)));
            bar(
                works,
                a,
                b,
                0.27,
                kit::WOODS[((row * 7 + k * 3) % 4) as usize],
            );
        }
    }
}

/// The places every `step` metres along a line (its ends among them).
fn spaced(line: &[Vec2], step: f32) -> Vec<Vec2> {
    let mut out = vec![line[0]];
    let mut left = step;
    for pair in line.windows(2) {
        let long = pair[0].distance(pair[1]);
        let mut at = left;
        while at < long {
            out.push(pair[0].lerp(pair[1], at / long));
            at += step;
        }
        left = at - long;
    }
    let last = line[line.len() - 1];
    if out[out.len() - 1].distance(last) > 0.3 * step {
        out.push(last);
    }
    out
}

/// The points of a footpath every `PATH_STEP` along it, from point to point.
pub(super) fn path_samples(path: &[Vec2]) -> Vec<Vec2> {
    let mut samples = Vec::new();
    for pair in path.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let steps = (a.distance(b) / PATH_STEP).ceil().max(1.0) as usize;
        samples.extend((0..steps).map(|k| a.lerp(b, k as f32 / steps as f32)));
    }
    samples.extend(path.last().copied());
    samples
}

/// The lanes as one mesh: a strip of earth along each, in slices across it
/// of five points on the ground there: its middle a little over it, rounded,
/// its edges under it, so that the grass comes up to it unevenly; its colour
/// varying along it as bare earth does, greener by the edges.
pub(super) fn path_mesh(paths: &[&[Vec2]], village: &Village) -> Option<Mesh> {
    const ACROSS: [(f32, f32); 5] = [
        (-1.0, -PATH_EDGE),
        (-0.55, PATH_OVER * 0.8),
        (0.0, PATH_OVER),
        (0.55, PATH_OVER * 0.8),
        (1.0, -PATH_EDGE),
    ];
    let mut mesh = MeshBuilder::default();
    for path in paths {
        let samples = path_samples(path);
        let last = samples.len() - 1;
        let mut along = 0.0;
        let slices: Vec<[(Vec3, Vec2, Color); 5]> = (0..=last)
            .map(|k| {
                let (before, after) = (samples[k.saturating_sub(1)], samples[(k + 1).min(last)]);
                along += before.distance(samples[k]);
                let way = (after - before).normalize_or_zero().perp();
                // As wide as feet and carts have worn it there.
                let wide = PATH_WIDTH / 2.0 * (0.85 + 0.3 * fbm(samples[k] / 4.0, 2));
                let shade = 0.86 + 0.2 * fbm(samples[k] / 6.0, 2);
                ACROSS.map(|(side, up)| {
                    let earth = if side.abs() > 0.9 {
                        PATH_VERGE
                    } else {
                        PATH_EARTH
                    };
                    let at = samples[k] + way * side * wide;
                    let uv = Vec2::new(side * wide, along) / 4.0;
                    let color = Color::LinearRgba(earth.to_linear() * shade);
                    (village.on(at, up), uv, color)
                })
            })
            .collect();
        for pair in slices.windows(2) {
            for i in 0..4 {
                mesh.shaded_quad(
                    [pair[0][i], pair[0][i + 1], pair[1][i + 1], pair[1][i]],
                    Vec3::Y,
                );
            }
        }
    }
    (!mesh.is_empty()).then(|| mesh.build())
}

/// Where low bushes stand along the footpaths, with a number each to pick
/// its shape: one every [`BUSH_EVERY`] metres or so, to either side by
/// turns, [`BUSH_BESIDE`] from the middle of the path, none within
/// [`BUSH_PATH_ENDS`] of its ends (a hole's gate, the road), nor on another
/// path, nor in `taken` ground (the props').
pub(super) fn path_bush_spots(paths: &[&[Vec2]], taken: &[Footprint]) -> Vec<(Vec2, u32)> {
    let lines: Vec<Vec<Vec2>> = paths.iter().map(|path| path_samples(path)).collect();
    let mut spots = Vec::new();
    for (number, samples) in lines.iter().enumerate() {
        let length: f32 = samples.windows(2).map(|w| w[0].distance(w[1])).sum();
        let (mut along, mut next, mut side) = (0.0, BUSH_PATH_ENDS, 1.0);
        for k in 1..samples.len() - 1 {
            along += samples[k - 1].distance(samples[k]);
            if along < next || along > length - BUSH_PATH_ENDS {
                continue;
            }
            let seed = (number * 1000 + k) as u32;
            next = along + BUSH_EVERY * (0.75 + 0.5 * random01(seed * 5 + 2));
            side = -side;
            let across = (samples[k + 1] - samples[k - 1]).normalize_or_zero().perp();
            let at = samples[k] + across * BUSH_BESIDE * side;
            let on_a_path = lines
                .iter()
                .flatten()
                .any(|p| p.distance(at) < BUSH_BESIDE - 0.1);
            let on_taken = taken
                .iter()
                .any(|(center, radius)| center.distance(at) < radius + 1.0);
            if !on_a_path && !on_taken {
                spots.push((at, seed));
            }
        }
    }
    spots
}

/// A low bush standing on the ground at `foot`, about `width` across: three
/// round lumps of leaves together (into `leaves`, the grass's photo laid
/// over them), a little uneven, flat-shaded, a deeper or a fresher green,
/// darker low down; `seed` picks its shape and its green, and whether it is
/// in flower, specks of colour over its top (into `flowers`).
pub(super) fn bush(
    leaves: &mut MeshBuilder,
    flowers: &mut MeshBuilder,
    foot: Vec3,
    width: f32,
    seed: u32,
) {
    const AROUND: usize = 7;
    const UP: [f32; 4] = [-0.2, 0.45, 0.95, 1.35];
    let random = |k: u32| random01(seed * 31 + k);
    let green = BUSH_LEAVES[seed as usize % BUSH_LEAVES.len()];
    let flower = (random(0) < 0.35).then(|| BUSH_FLOWERS[(random(1) * 3.0) as usize % 3]);
    // The photo laid over the leaves as over the banks' slopes.
    let uv = |p: Vec3| Vec2::new(p.x + p.z, p.y * 2.0) / (GRASS_TILE * 0.25);
    for lump in 0..3u32 {
        let (offset, radius) = if lump == 0 {
            (Vec2::ZERO, width * 0.5)
        } else {
            let turn = std::f32::consts::TAU * random(lump * 2);
            (
                Vec2::from_angle(turn) * width * 0.25,
                width * (0.3 + 0.08 * random(lump * 2 + 1)),
            )
        };
        let middle = foot + Vec3::new(offset.x, -BUSH_SINK, offset.y);
        let point = |ring: usize, around: usize| {
            let (lat, lon) = (
                UP[ring],
                std::f32::consts::TAU * around as f32 / AROUND as f32,
            );
            let uneven = 0.85 + 0.3 * random(10 + lump * 40 + (ring * AROUND + around) as u32);
            middle
                + Vec3::new(
                    radius * uneven * lat.cos() * lon.cos(),
                    radius * BUSH_TALL * lat.sin().max(0.0),
                    radius * uneven * lat.cos() * lon.sin(),
                )
        };
        let top = middle + Vec3::Y * radius * BUSH_TALL;
        let shade = |ring: usize, k: u32| {
            let dark = 0.72 + 0.12 * ring as f32 + 0.12 * random(200 + lump * 40 + k);
            Color::LinearRgba(green.to_linear() * dark)
        };
        for around in 0..AROUND {
            let next = (around + 1) % AROUND;
            for ring in 0..UP.len() - 1 {
                let [a, b, c, d] = [
                    point(ring, around),
                    point(ring, next),
                    point(ring + 1, next),
                    point(ring + 1, around),
                ];
                let out = (a + c) / 2.0 - middle;
                let color = shade(ring, (ring * AROUND + around) as u32);
                leaves.triangle([(a, uv(a)), (b, uv(b)), (c, uv(c))], out, color);
                leaves.triangle([(a, uv(a)), (c, uv(c)), (d, uv(d))], out, color);
            }
            let (a, b) = (point(UP.len() - 1, around), point(UP.len() - 1, next));
            let out = (a + b + top) / 3.0 - middle;
            leaves.triangle(
                [(a, uv(a)), (b, uv(b)), (top, uv(top))],
                out,
                shade(UP.len() - 1, 99 + around as u32),
            );
            // A flower or two over its top.
            if let Some(flower) = flower {
                let at =
                    point(2, around).lerp(top, 0.3 + 0.4 * random(300 + lump * 9 + around as u32));
                let out = (at - middle).normalize_or_zero();
                let across = out.cross(Vec3::Y).normalize_or_zero() * 0.09;
                let up = across.cross(out).normalize_or_zero() * 0.09;
                let at = at + out * 0.04;
                flowers.triangle(
                    [
                        (at - across - up, Vec2::ZERO),
                        (at + across - up, Vec2::ZERO),
                        (at + up * 1.4, Vec2::ZERO),
                    ],
                    out,
                    flower,
                );
            }
        }
    }
}

/// The ground the footpaths take, for the trees and the flowers to keep
/// off: circles along them.
pub(super) fn path_footprints(paths: &[&[Vec2]]) -> Vec<Footprint> {
    paths
        .iter()
        .flat_map(|path| path_samples(path).into_iter().step_by(2))
        .map(|at| (at, PATH_CLEAR))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::MiddleEarth;
    use super::*;

    #[test]
    fn a_bush_is_low_and_round_on_the_ground() {
        crate::game::register();
        let foot = Vec3::new(10.0, 3.0, -4.0);
        for seed in 0..40 {
            let width = BUSH_WIDTH.0.lerp(BUSH_WIDTH.1, random01(seed * 7 + 1));
            let (mut mesh, mut flowers) = (MeshBuilder::default(), MeshBuilder::default());
            bush(&mut mesh, &mut flowers, foot, width, seed);
            let mesh = mesh.build();
            let points = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|points| points.as_float3())
                .unwrap();
            let top = points.iter().map(|p| p[1]).fold(f32::MIN, f32::max) - foot.y;
            // Low: about half as high as it is wide, under a man's waist.
            assert!(
                top > 0.35 * width && top < 0.75 * width && top < 1.3,
                "{top} {width}"
            );
            for p in points {
                // Round its foot, and into the ground no deeper than it sinks.
                let out = Vec2::new(p[0] - foot.x, p[2] - foot.z).length();
                assert!(out < 0.75 * width, "{out} {width}");
                assert!(p[1] > foot.y - BUSH_SINK - 0.25, "{p:?}");
            }
        }
    }

    #[test]
    fn bushes_line_the_footpaths_beside_them_out_of_the_props_way() {
        crate::game::register();
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(middle_earth) = circuit.scenery.themes.get::<MiddleEarth>() else {
                continue;
            };
            let taken = [(middle_earth.paths[0][10], 6.0)];
            let spots = path_bush_spots(middle_earth.paths, &taken);
            let length: f32 = middle_earth
                .paths
                .iter()
                .flat_map(|path| path.windows(2).map(|w| w[0].distance(w[1])))
                .sum();
            // Many: one every few paces along them.
            assert!(
                spots.len() as f32 > 0.6 * length / BUSH_EVERY,
                "{} bushes along {length} m",
                spots.len()
            );
            for (at, _) in &spots {
                for path in middle_earth.paths {
                    for p in path_samples(path) {
                        assert!(
                            p.distance(*at) > BUSH_BESIDE - 0.2,
                            "a bush on a path at {at}"
                        );
                    }
                    // None at its ends: by a gate or the road.
                    for end in [path[0], path[path.len() - 1]] {
                        assert!(
                            end.distance(*at) > PATH_WIDTH,
                            "a bush at a path's end, {at}"
                        );
                    }
                }
                assert!(taken.iter().all(|(c, r)| c.distance(*at) > *r));
            }
        }
    }
}
