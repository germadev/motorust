//! What grows in Selva del Jaguar: ceibas over everything else, the trees of
//! the canopy, palms, tree ferns, bananas and what there is under them, and
//! the fig whose roots make a gate over the track.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::kit::*;
use crate::game::shapes::{Paint, ball, curve, rope};
use motorust_engine::geometry::{fbm, random01};
use motorust_engine::track::Track;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::terrain::Terrain;

/// What grows, each in a few shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Plant {
    Ceiba,
    Canopy,
    /// Several of them as one, for the hills and what is far off.
    Grove,
    /// What closes the forest's edge: shrubs, big leaves and lianas.
    Thicket,
    Palm,
    TreeFern,
    Banana,
    Bush,
    Fern,
}

/// How many shapes each has.
pub const SHAPES: u32 = 3;

impl Plant {
    pub const ALL: [Plant; 9] = [
        Plant::Ceiba,
        Plant::Canopy,
        Plant::Grove,
        Plant::Thicket,
        Plant::Palm,
        Plant::TreeFern,
        Plant::Banana,
        Plant::Bush,
        Plant::Fern,
    ];

    /// How far from its stem nothing else may stand (m).
    pub fn room(self) -> f32 {
        match self {
            Plant::Ceiba => 4.6,
            Plant::Canopy => 2.2,
            Plant::Grove => 6.0,
            Plant::Thicket => 1.8,
            Plant::Palm | Plant::TreeFern | Plant::Banana => 1.2,
            Plant::Bush | Plant::Fern => 0.6,
        }
    }

    /// How far off it is still drawn (m), if not all the way.
    pub fn seen(self) -> Option<f32> {
        match self {
            Plant::Ceiba | Plant::Canopy | Plant::Grove => None,
            Plant::Palm | Plant::Thicket => Some(420.0),
            Plant::TreeFern | Plant::Banana => Some(260.0),
            Plant::Bush | Plant::Fern => Some(150.0),
        }
    }

    pub fn grown(self, shape: u32) -> MeshBuilder {
        let seed = 1000 * self as u32 + 131 * shape + 17;
        match self {
            Plant::Ceiba => ceiba(seed),
            Plant::Canopy => canopy(seed),
            Plant::Grove => grove(seed),
            Plant::Thicket => thicket(seed),
            Plant::Palm => palm(seed),
            Plant::TreeFern => tree_fern(seed),
            Plant::Banana => banana(seed),
            Plant::Bush => bush(seed),
            Plant::Fern => fern(seed),
        }
    }
}

/// A mass of leaves about `middle`, `size` metres out each way, uneven.
fn leaves(mesh: &mut MeshBuilder, middle: Vec3, size: Vec3, seed: u32) {
    clump(mesh, middle, size, (9, 6), seed);
    sprays(mesh, middle, size, 24, seed);
}

/// `count` sprays of leaves out of the mass about `middle`: it is they that
/// are seen against the sky, and close by.
fn sprays(mesh: &mut MeshBuilder, middle: Vec3, size: Vec3, count: u32, seed: u32) {
    let crown = CROWN[(random01(seed) * 3.99) as usize];
    for k in 0..count {
        let random = |n: u32| random01(seed * 3 + 23 * k + n);
        // Evenly round it, but for its underside.
        let up = 1.0 - 1.45 * (k as f32 + 0.5) / count as f32;
        let round = 2.4 * k as f32 + 0.8 * random(0);
        let flat = (1.0 - up * up).max(0.0).sqrt();
        let out = Vec3::new(flat * round.cos(), up, flat * round.sin());
        let under = if up < 0.0 { 0.62 } else { 1.0 };
        let at = middle + out * size * (0.86 + 0.24 * random(1)) * Vec3::new(1.0, under, 1.0);
        // Half open to who looks at it from outside, turned any way.
        let facing = (out + 0.9 * Vec3::new(random(2) - 0.5, random(3) - 0.2, random(4) - 0.5))
            .normalize_or(Vec3::Y);
        let twist = Quat::from_axis_angle(facing, TAU * random(5));
        let across = twist * facing.any_orthonormal_vector();
        let along = facing.cross(across);
        let wide = 0.5 + 0.35 * random(6);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, t)| {
            // (Each its own, by which its leaves are told apart.)
            let on = Vec2::new(s + 4.0 * (k % 16) as f32, t);
            (at + (across * s + along * t) * wide, on)
        });
        mesh.quad(corners, out, spray_of(crown));
    }
}

/// The same, in so many sides and rings.
fn clump(
    mesh: &mut MeshBuilder,
    middle: Vec3,
    size: Vec3,
    (sides, rings): (usize, usize),
    seed: u32,
) {
    let color = CROWN[(random01(seed) * 3.99) as usize];
    sheet(
        mesh,
        (sides, rings),
        Vec2::new(TAU * size.x, PI * size.y),
        |u, v| {
            let (round, up) = (TAU * u, PI * v);
            let out = Vec3::new(up.sin() * round.cos(), -up.cos(), up.sin() * round.sin());
            let bulge = fbm(
                Vec2::new(out.x * 1.6 + out.y, out.z * 1.6 - out.y) + seed as f32 * 0.37,
                2,
            );
            // Flatter under than over.
            let flat = if out.y < 0.0 { 0.62 } else { 1.0 };
            middle + out * size * (0.68 + 0.64 * bulge) * Vec3::new(1.0, flat, 1.0)
        },
        |_, _| color,
    );
}

/// A trunk or a branch through `points`, on coordinates in metres.
fn wood(mesh: &mut MeshBuilder, points: &[Vec3], sides: usize, thick: (f32, f32), color: Color) {
    let long: f32 = points
        .windows(2)
        .map(|ends| ends[0].distance(ends[1]))
        .sum();
    rope(
        mesh,
        points,
        sides,
        |along| thick.0.lerp(thick.1, along.powf(0.7)),
        |along| Paint::new(color, Vec2::new(3.0 * thick.0, along * long)),
    );
}

/// Lianas hanging from `from`, `long` metres.
fn liana(mesh: &mut MeshBuilder, from: Vec3, long: f32, seed: u32) {
    let sway = |n: u32| 1.1 * (random01(seed + n) - 0.5);
    let points = [
        from,
        from + Vec3::new(sway(0), -0.35 * long, sway(1)),
        from + Vec3::new(sway(2), -0.7 * long, sway(3)),
        from + Vec3::new(sway(4), -long, sway(5)),
    ];
    rope(
        mesh,
        &curve(&points, 6),
        3,
        |_| 0.055,
        |along| Paint::new(LIANA, Vec2::new(0.1, along * long)),
    );
}

/// The tree the world stands on: a grey trunk on buttresses, bare to its
/// crown, that opens flat over all the others.
fn ceiba(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let random = |n: u32| random01(seed + n);
    let tall = 21.0 + 5.0 * random(0);
    let lean = Vec3::new(random(1) - 0.5, 0.0, random(2) - 0.5) * 2.0;
    let trunk = [
        Vec3::Y * -1.0,
        Vec3::Y * 0.3 * tall + 0.3 * lean,
        Vec3::Y * 0.7 * tall + 0.8 * lean,
        Vec3::Y * tall + lean,
    ];
    wood(&mut mesh, &curve(&trunk, 8), 9, (1.35, 0.62), PALE_BARK);
    for k in 0..6 {
        let way = Quat::from_rotation_y(TAU * (k as f32 + 0.5 * random(10 + k)) / 6.0) * Vec3::X;
        let (out, up) = (2.6 + 1.7 * random(20 + k), 3.4 + 2.6 * random(30 + k));
        let side = Vec3::Y.cross(way);
        // A fin: thin, curving in to the trunk.
        let edge =
            |t: f32| way * (0.9 + out * (1.0 - t).powi(2)) + Vec3::Y * (up * t - 0.8 * (1.0 - t));
        for piece in 0..5 {
            let t = [piece, piece + 1].map(|p| p as f32 / 5.0);
            for face in [-1.0, 1.0] {
                let thick = side * face * 0.13;
                let inner = |t: f32| Vec3::Y * (edge(t).y - 0.1) + way * 0.5 + side * face * 0.5;
                let corners = [
                    edge(t[0]) + thick,
                    edge(t[1]) + thick,
                    inner(t[1]),
                    inner(t[0]),
                ];
                let corners = corners.map(|p| (p, Vec2::new(p.xz().length(), p.y)));
                mesh.quad(corners, side * face + 0.3 * Vec3::Y, PALE_BARK);
            }
        }
    }
    let top = trunk[3];
    for k in 0..7 {
        let turn = TAU * (k as f32 + 0.6 * random(40 + k)) / 7.0;
        let way = Vec3::new(turn.cos(), 0.0, turn.sin());
        let out = 4.6 + 3.6 * random(50 + k);
        let from = top - Vec3::Y * (0.6 + 3.2 * random(60 + k));
        let end = top + way * out + Vec3::Y * (1.6 + 1.6 * random(70 + k));
        let points = [from, from.lerp(end, 0.5) + Vec3::Y * 0.3, end];
        wood(&mut mesh, &curve(&points, 5), 5, (0.36, 0.13), PALE_BARK);
        let size = Vec3::new(1.0, 0.46, 1.0) * (3.3 + 1.5 * random(80 + k));
        leaves(&mut mesh, end + Vec3::Y * 0.7, size, seed + 90 + k);
        for hang in 0..2 {
            let share = 0.55 + 0.4 * random(100 + 2 * k + hang);
            let long = 5.0 + 9.0 * random(120 + 2 * k + hang);
            liana(
                &mut mesh,
                from.lerp(end, share),
                long,
                seed + 140 + 9 * k + hang,
            );
        }
    }
    leaves(
        &mut mesh,
        top + Vec3::Y * 3.0,
        Vec3::new(4.6, 2.0, 4.6),
        seed + 300,
    );
    mesh
}

/// A tree of the canopy: tall, its crown deep, in tiers from halfway up.
fn canopy(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let random = |n: u32| random01(seed + n);
    let tall = 10.0 + 4.5 * random(0);
    let lean = Vec3::new(random(1) - 0.5, 0.0, random(2) - 0.5) * 2.4;
    let trunk = [
        Vec3::Y * -0.8,
        Vec3::Y * 0.4 * tall + 0.6 * lean,
        Vec3::Y * tall + lean,
    ];
    let line = curve(&trunk, 6);
    wood(&mut mesh, &line, 7, (0.5, 0.2), BARK);
    for k in 0..8 {
        let turn = TAU * (k as f32 * 0.382 + 0.1 * random(10 + k));
        let way = Vec3::new(turn.cos(), 0.0, turn.sin());
        // Widest halfway up the crown.
        let up = k as f32 / 7.0;
        let out = (1.4 + 2.2 * (PI * (0.2 + 0.6 * up)).sin()) * (0.75 + 0.4 * random(20 + k));
        let from = Vec3::Y * tall * (0.42 + 0.5 * up) + lean * (0.42 + 0.5 * up);
        let end = from + way * out + Vec3::Y * (0.5 + 0.9 * random(30 + k));
        if k % 2 == 0 {
            wood(&mut mesh, &[from, end], 4, (0.17, 0.08), BARK);
        }
        let size = Vec3::new(1.0, 0.78, 1.0) * (1.9 + 0.8 * random(40 + k) - 0.4 * up);
        leaves(&mut mesh, end, size, seed + 50 + k);
        if k < 4 {
            let hung = end - Vec3::Y * 1.2;
            liana(
                &mut mesh,
                hung,
                1.5 + 3.0 * random(60 + k),
                seed + 70 + 9 * k,
            );
        }
    }
    let top = trunk[2] + Vec3::Y * 0.9;
    leaves(&mut mesh, top, Vec3::new(2.4, 1.9, 2.4), seed + 200);
    mesh
}

/// A stand of the canopy's trees, in fewer pieces.
fn grove(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    for k in 0..7 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let turn = TAU * k as f32 / 6.0;
        let out = if k == 6 { 0.0 } else { 5.0 + 2.6 * random(0) };
        let foot = Vec3::new(turn.cos(), 0.0, turn.sin()) * out;
        let tall = 6.0 + 5.0 * random(1);
        let top = foot + Vec3::Y * tall;
        wood(
            &mut mesh,
            &[foot - Vec3::Y * 2.5, top],
            4,
            (0.34, 0.22),
            BARK,
        );
        let size = Vec3::new(1.0, 0.95, 1.0) * (3.0 + 1.2 * random(2));
        clump(&mut mesh, top, size, (8, 5), seed + 90 + k);
        let low = foot * 1.15 + Vec3::Y * (0.38 * tall);
        let size = Vec3::new(2.6, 2.2, 2.6) * (0.8 + 0.5 * random(3));
        clump(&mut mesh, low, size, (7, 4), seed + 120 + k);
    }
    mesh
}

/// What grows where the forest is cut open: a bank of leaves as high as two
/// riders, with fronds and blades out of it.
fn thicket(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    for k in 0..4 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let turn = TAU * (k as f32 + random(0)) / 4.0;
        let at = Vec3::new(turn.cos(), 0.0, turn.sin()) * (0.7 + 0.9 * random(1));
        let up = 0.8 + 1.7 * random(2);
        let size = Vec3::new(1.5, 1.35, 1.5) * (0.75 + 0.45 * random(3));
        leaves(&mut mesh, at + Vec3::Y * up, size, seed + 90 + k);
    }
    let (blades, fronds) = (Vec3::new(0.6, 1.2, 0.4), Vec3::new(-0.5, 1.9, -0.3));
    crown(&mut mesh, blades, 7, (1.9, 0.34), 0.7, &BLADE, 4, seed + 40);
    crown(&mut mesh, fronds, 7, (1.9, 0.38), 0.6, &FROND, 4, seed + 60);
    mesh
}

/// A frond from `from`, going out `way` and up at first by `rise` (its
/// slope), `long` metres long and `wide` either side, hanging at its end.
struct Frond {
    from: Vec3,
    way: Vec3,
    rise: f32,
    long: f32,
    wide: f32,
    droop: f32,
    color: Color,
}

impl Frond {
    /// Two rows of quads, folded along its rib.
    fn put(&self, mesh: &mut MeshBuilder, pieces: usize) {
        let across = self.way.cross(Vec3::Y);
        let rib = |t: f32| {
            let out = self.long * t * (1.0 - 0.22 * self.droop * t);
            let up = self.long * (self.rise * t - self.droop * t * t);
            self.from + self.way * out + Vec3::Y * up
        };
        let half = |t: f32| self.wide * (0.25 + 3.0 * t).min(1.0) * (1.0 - t.powi(4)).max(0.04);
        for piece in 0..pieces {
            let t = [piece, piece + 1].map(|p| p as f32 / pieces as f32);
            for side in [-1.0, 1.0] {
                let edge =
                    |t: f32| rib(t) + across * side * half(t) * 0.92 - Vec3::Y * half(t) * 0.42;
                mesh.quad(
                    [
                        (rib(t[0]), Vec2::new(self.long * t[0], 0.0)),
                        (rib(t[1]), Vec2::new(self.long * t[1], 0.0)),
                        (edge(t[1]), Vec2::new(self.long * t[1], side)),
                        (edge(t[0]), Vec2::new(self.long * t[0], side)),
                    ],
                    Vec3::Y,
                    self.color,
                );
            }
        }
    }
}

/// `count` fronds in a crown at `top`.
#[allow(clippy::too_many_arguments)]
fn crown(
    mesh: &mut MeshBuilder,
    top: Vec3,
    count: u32,
    (long, wide): (f32, f32),
    droop: f32,
    colors: &[Color],
    pieces: usize,
    seed: u32,
) {
    for k in 0..count {
        let random = |n: u32| random01(seed + 11 * k + n);
        let turn = TAU * (k as f32 * 0.382 + 0.05 * random(0));
        // The young ones upright, in the middle.
        let young = k as f32 / count as f32;
        Frond {
            from: top,
            way: Vec3::new(turn.cos(), 0.0, turn.sin()),
            rise: 0.18 + 1.0 * young + 0.15 * random(1),
            long: long * (0.8 + 0.3 * random(2)),
            wide,
            droop: droop * (0.8 + 0.4 * random(3)),
            color: colors[(random(4) * colors.len() as f32) as usize % colors.len()],
        }
        .put(mesh, pieces);
    }
}

fn palm(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let random = |n: u32| random01(seed + n);
    let tall = 6.0 + 4.5 * random(0);
    let lean = Vec3::new(random(1) - 0.5, 0.0, random(2) - 0.5) * 3.0;
    let trunk = [
        Vec3::Y * -0.6,
        Vec3::Y * 0.5 * tall + 0.3 * lean,
        Vec3::Y * tall + lean,
    ];
    wood(&mut mesh, &curve(&trunk, 6), 6, (0.2, 0.14), PALE_BARK);
    crown(
        &mut mesh,
        trunk[2],
        13,
        (3.9, 0.62),
        0.78,
        &FROND,
        6,
        seed + 40,
    );
    for k in 0..3 {
        let turn = TAU * k as f32 / 3.0 + random(5);
        let out = Vec3::new(turn.cos() * 0.3, -0.35, turn.sin() * 0.3);
        ball(&mut mesh, trunk[2] + out, Vec3::splat(0.2), 6, FRUIT);
    }
    mesh
}

fn tree_fern(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let tall = 1.8 + 1.8 * random01(seed);
    let trunk = [Vec3::Y * -0.4, Vec3::Y * tall * 0.5, Vec3::Y * tall];
    wood(&mut mesh, &trunk, 6, (0.19, 0.13), BARK);
    crown(
        &mut mesh,
        trunk[2],
        12,
        (2.3, 0.46),
        0.62,
        &FROND,
        5,
        seed + 40,
    );
    mesh
}

fn fern(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    crown(
        &mut mesh,
        Vec3::Y * 0.05,
        9,
        (1.25, 0.24),
        0.66,
        &FROND,
        4,
        seed,
    );
    mesh
}

fn banana(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let tall = 1.5 + 0.9 * random01(seed);
    let trunk = [Vec3::Y * -0.4, Vec3::Y * tall * 0.5, Vec3::Y * tall];
    wood(&mut mesh, &trunk, 6, (0.17, 0.11), LIANA);
    crown(
        &mut mesh,
        trunk[2],
        8,
        (2.5, 0.42),
        0.7,
        &BLADE,
        5,
        seed + 40,
    );
    mesh
}

/// Big leaves on their stalks, each turned to the light.
fn bush(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    crown(
        &mut mesh,
        Vec3::Y * 0.1,
        8,
        (1.5, 0.36),
        0.75,
        &BLADE,
        4,
        seed,
    );
    crown(
        &mut mesh,
        Vec3::Y * 0.5,
        5,
        (1.1, 0.3),
        0.6,
        &BLADE,
        4,
        seed + 70,
    );
    mesh
}

/// How high the roots of the fig that straddles the track pass over the
/// middle of it (m), and how far out they come down.
const OVER: f32 = 9.0;
const FEET: (f32, f32) = (3.6, 9.5);

/// A fig that has grown over the track at `along`: its roots down either
/// side, its crown over them.
pub fn root_gate(track: &Track, terrain: &Terrain, along: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let index = track.index_at(along);
    let middle = track.surface_point(index, 0.0);
    let across = track.offset_point(index, 1.0) - track.offset_point(index, 0.0);
    let across = Vec3::new(across.x, 0.0, across.y).normalize();
    let ahead = Vec3::Y.cross(across);
    let seed = along as u32 + 5000;
    let foot = |side: f32, out: f32, on: f32| {
        let at = middle + across * side * (track.wall() + out) + ahead * on;
        at.with_y(terrain.height(at.xz()) - 0.8)
    };
    for k in 0..20 {
        let random = |n: u32| random01(seed + 31 * k + n);
        let on = 8.5 * (random(0) - 0.5);
        let a = foot(1.0, FEET.0.lerp(FEET.1, random(1)), 1.3 * on);
        let b = foot(
            -1.0,
            FEET.0.lerp(FEET.1, random(2)),
            4.0 * (random(3) - 0.5) - on,
        );
        let high = OVER + 4.4 * random(4);
        let top = |side: f32, out: f32, up: f32| {
            middle + across * side * out + ahead * on * 0.75 * side + Vec3::Y * up
        };
        let reach = track.wall() + 2.6;
        let points = [
            a,
            top(1.0, reach + 1.4 * random(5), 0.55 * high),
            top(1.0, 0.62 * track.wall(), high),
            top(-1.0, 0.62 * track.wall(), high + 0.8 * random(6)),
            top(-1.0, reach + 1.4 * random(7), 0.55 * high),
            b,
        ];
        let thick = 0.12 + 0.52 * random(8).powi(3);
        wood(
            &mut mesh,
            &curve(&points, 22),
            6,
            (thick, thick * 0.8),
            PALE_BARK,
        );
    }
    // Two trunks, where most of them come together.
    for side in [-1.0, 1.0] {
        let low = foot(side, 5.4, 0.0);
        let high = middle + across * side * (track.wall() + 2.0) + Vec3::Y * (OVER + 2.5);
        let points = [low, low.lerp(high, 0.5) + across * side * 0.5, high];
        wood(&mut mesh, &curve(&points, 8), 8, (1.7, 0.9), PALE_BARK);
    }
    for k in 0..9 {
        let random = |n: u32| random01(seed + 900 + 13 * k + n);
        let out = (k as f32 / 8.0 * 2.0 - 1.0) * (track.wall() + 6.0);
        let at = middle
            + across * out
            + ahead * 5.0 * (random(0) - 0.5)
            + Vec3::Y * (OVER + 4.8 + 2.0 * random(1) - 0.012 * out * out);
        let size = Vec3::new(1.0, 0.62, 1.0) * (3.0 + 1.1 * random(2));
        leaves(&mut mesh, at, size, seed + 1200 + k);
        // (Those over the track hang clear of who rides under them.)
        let free = if out.abs() < track.wall() + 1.0 {
            2.2
        } else {
            7.0
        };
        liana(
            &mut mesh,
            at - Vec3::Y * 1.0,
            1.0 + free * random(3),
            seed + 1300 + 7 * k,
        );
    }
    mesh
}

/// What takes root in a crack of old stone at `at`: a tuft of leaves, or a
/// fern.
pub fn tuft(mesh: &mut MeshBuilder, at: Vec3, size: f32, seed: u32) {
    if random01(seed + 3) < 0.4 {
        let long = 1.1 * size;
        crown(mesh, at, 6, (long, 0.2 * long), 0.7, &FROND, 3, seed);
    } else {
        let out = Vec3::new(0.7, 0.42, 0.7) * size;
        sprays(mesh, at + Vec3::Y * 0.25 * size, out, 7, seed);
    }
}

/// What hangs `long` metres down a wall from `from`.
pub fn creeper(mesh: &mut MeshBuilder, from: Vec3, long: f32, seed: u32) {
    let count = (long / 0.55) as u32;
    for k in 0..count {
        let aside = 0.4 * (random01(seed + 5 * k) - 0.5);
        let at = from - Vec3::Y * long * k as f32 / count as f32 + Vec3::new(aside, 0.0, aside);
        sprays(mesh, at, Vec3::splat(0.16), 2, seed + 9 * k);
    }
}
