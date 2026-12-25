//! What grows in Selva del Jaguar: ceibas over everything else, the trees of
//! the canopy, palms, tree ferns, bananas and what there is under them, and
//! the fig whose roots make a gate over the track.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::kit::*;
use crate::game::forest::{Flora, Growth, Leaves};
use crate::game::shapes::{ball, curve};
use motorust_engine::geometry::random01;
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

impl Flora for Plant {
    const ALL: &'static [Plant] = &[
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

    fn room(self) -> f32 {
        match self {
            Plant::Ceiba => 4.6,
            Plant::Canopy => 2.2,
            Plant::Grove => 6.0,
            Plant::Thicket => 1.8,
            Plant::Palm | Plant::TreeFern | Plant::Banana => 1.2,
            Plant::Bush | Plant::Fern => 0.6,
        }
    }

    fn seen(self) -> Option<f32> {
        match self {
            Plant::Ceiba | Plant::Canopy | Plant::Grove => None,
            Plant::Palm | Plant::Thicket => Some(420.0),
            Plant::TreeFern | Plant::Banana => Some(260.0),
            Plant::Bush | Plant::Fern => Some(150.0),
        }
    }

    fn shades(self) -> bool {
        !matches!(self, Plant::Bush | Plant::Fern | Plant::Grove)
    }

    fn lightens(self) -> bool {
        self.seen().is_none()
    }

    fn grow(self, growth: &mut Growth, seed: u32) {
        match self {
            Plant::Ceiba => ceiba(growth, seed),
            Plant::Canopy => canopy(growth, seed),
            Plant::Grove => grove(growth, seed),
            Plant::Thicket => thicket(growth, seed),
            Plant::Palm => palm(growth, seed),
            Plant::TreeFern => tree_fern(growth, seed),
            Plant::Banana => banana(growth, seed),
            Plant::Bush => bush(growth, seed),
            Plant::Fern => fern(growth, seed),
        }
    }
}

/// The green of a tree of the forest's, one of a few.
fn green(seed: u32) -> Leaves {
    let mass = CROWN[(random01(seed) * 3.99) as usize];
    Leaves {
        mass,
        sprays: spray_of(mass),
    }
}

/// A mass of leaves about `middle`, `size` metres out each way, uneven.
fn leaves(grow: &mut Growth, middle: Vec3, size: Vec3, seed: u32) {
    grow.leaves(middle, size, green(seed), 24, seed);
}

/// The same, in so many sides and rings and none standing out.
fn clump(grow: &mut Growth, middle: Vec3, size: Vec3, parts: (usize, usize), seed: u32) {
    grow.clump(middle, size, parts, green(seed).mass, seed);
}

/// The tree the world stands on: a grey trunk on buttresses, bare to its
/// crown, that opens flat over all the others.
fn ceiba(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 21.0 + 5.0 * random(0);
    let lean = Vec3::new(random(1) - 0.5, 0.0, random(2) - 0.5) * 2.0;
    let trunk = [
        Vec3::Y * -1.0,
        Vec3::Y * 0.3 * tall + 0.3 * lean,
        Vec3::Y * 0.7 * tall + 0.8 * lean,
        Vec3::Y * tall + lean,
    ];
    grow.wood(&curve(&trunk, 8), 9, (1.35, 0.62), PALE_BARK);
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
                grow.mesh
                    .quad(corners, side * face + 0.3 * Vec3::Y, PALE_BARK);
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
        grow.wood(&curve(&points, 5), 5, (0.36, 0.13), PALE_BARK);
        let size = Vec3::new(1.0, 0.46, 1.0) * (3.3 + 1.5 * random(80 + k));
        leaves(grow, end + Vec3::Y * 0.7, size, seed + 90 + k);
        for hang in 0..2 {
            let share = 0.55 + 0.4 * random(100 + 2 * k + hang);
            let long = 5.0 + 9.0 * random(120 + 2 * k + hang);
            grow.liana(from.lerp(end, share), long, seed + 140 + 9 * k + hang);
        }
    }
    leaves(
        grow,
        top + Vec3::Y * 3.0,
        Vec3::new(4.6, 2.0, 4.6),
        seed + 300,
    );
}

/// A tree of the canopy: tall, its crown deep, in tiers from halfway up.
fn canopy(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 10.0 + 4.5 * random(0);
    let lean = Vec3::new(random(1) - 0.5, 0.0, random(2) - 0.5) * 2.4;
    let trunk = [
        Vec3::Y * -0.8,
        Vec3::Y * 0.4 * tall + 0.6 * lean,
        Vec3::Y * tall + lean,
    ];
    let line = curve(&trunk, 6);
    grow.wood(&line, 7, (0.5, 0.2), BARK);
    for k in 0..8 {
        let turn = TAU * (k as f32 * 0.382 + 0.1 * random(10 + k));
        let way = Vec3::new(turn.cos(), 0.0, turn.sin());
        // Widest halfway up the crown.
        let up = k as f32 / 7.0;
        let out = (1.4 + 2.2 * (PI * (0.2 + 0.6 * up)).sin()) * (0.75 + 0.4 * random(20 + k));
        let from = Vec3::Y * tall * (0.42 + 0.5 * up) + lean * (0.42 + 0.5 * up);
        let end = from + way * out + Vec3::Y * (0.5 + 0.9 * random(30 + k));
        if k % 2 == 0 {
            grow.wood(&[from, end], 4, (0.17, 0.08), BARK);
        }
        let size = Vec3::new(1.0, 0.78, 1.0) * (1.9 + 0.8 * random(40 + k) - 0.4 * up);
        leaves(grow, end, size, seed + 50 + k);
        if k < 4 {
            let hung = end - Vec3::Y * 1.2;
            grow.liana(hung, 1.5 + 3.0 * random(60 + k), seed + 70 + 9 * k);
        }
    }
    let top = trunk[2] + Vec3::Y * 0.9;
    leaves(grow, top, Vec3::new(2.4, 1.9, 2.4), seed + 200);
}

/// A stand of the canopy's trees, in fewer pieces.
fn grove(grow: &mut Growth, seed: u32) {
    let far = grow.far;
    for k in 0..7 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let turn = TAU * k as f32 / 6.0;
        let out = if k == 6 { 0.0 } else { 5.0 + 2.6 * random(0) };
        let foot = Vec3::new(turn.cos(), 0.0, turn.sin()) * out;
        let tall = 6.0 + 5.0 * random(1);
        let top = foot + Vec3::Y * tall;
        grow.wood(&[foot - Vec3::Y * 2.5, top], 4, (0.34, 0.22), BARK);
        let size = Vec3::new(1.0, 0.95, 1.0) * (3.0 + 1.2 * random(2));
        let parts = if far { (5, 4) } else { (8, 5) };
        clump(grow, top, size, parts, seed + 90 + k);
        grow.sprays(top, size, 14, green(seed + 90 + k).sprays, seed + 60 + k);
        if far {
            continue;
        }
        let low = foot * 1.15 + Vec3::Y * (0.38 * tall);
        let size = Vec3::new(2.6, 2.2, 2.6) * (0.8 + 0.5 * random(3));
        clump(grow, low, size, (7, 4), seed + 120 + k);
    }
}

/// What grows where the forest is cut open: a bank of leaves as high as two
/// riders, with fronds and blades out of it.
fn thicket(grow: &mut Growth, seed: u32) {
    for k in 0..4 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let turn = TAU * (k as f32 + random(0)) / 4.0;
        let at = Vec3::new(turn.cos(), 0.0, turn.sin()) * (0.7 + 0.9 * random(1));
        let up = 0.8 + 1.7 * random(2);
        let size = Vec3::new(1.5, 1.35, 1.5) * (0.75 + 0.45 * random(3));
        leaves(grow, at + Vec3::Y * up, size, seed + 90 + k);
    }
    let (blades, fronds) = (Vec3::new(0.6, 1.2, 0.4), Vec3::new(-0.5, 1.9, -0.3));
    grow.crown(blades, 7, (1.9, 0.34), 0.7, &BLADE, 4, seed + 40);
    grow.crown(fronds, 7, (1.9, 0.38), 0.6, &FROND, 4, seed + 60);
}

fn palm(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 6.0 + 4.5 * random(0);
    let lean = Vec3::new(random(1) - 0.5, 0.0, random(2) - 0.5) * 3.0;
    let trunk = [
        Vec3::Y * -0.6,
        Vec3::Y * 0.5 * tall + 0.3 * lean,
        Vec3::Y * tall + lean,
    ];
    grow.wood(&curve(&trunk, 6), 6, (0.2, 0.14), PALE_BARK);
    grow.crown(trunk[2], 13, (3.9, 0.62), 0.78, &FROND, 6, seed + 40);
    for k in 0..3 {
        let turn = TAU * k as f32 / 3.0 + random(5);
        let out = Vec3::new(turn.cos() * 0.3, -0.35, turn.sin() * 0.3);
        ball(&mut grow.mesh, trunk[2] + out, Vec3::splat(0.2), 6, FRUIT);
    }
}

fn tree_fern(grow: &mut Growth, seed: u32) {
    let tall = 1.8 + 1.8 * random01(seed);
    let trunk = [Vec3::Y * -0.4, Vec3::Y * tall * 0.5, Vec3::Y * tall];
    grow.wood(&trunk, 6, (0.19, 0.13), BARK);
    grow.crown(trunk[2], 12, (2.3, 0.46), 0.62, &FROND, 5, seed + 40);
}

fn fern(grow: &mut Growth, seed: u32) {
    grow.crown(Vec3::Y * 0.05, 9, (1.25, 0.24), 0.66, &FROND, 4, seed);
}

fn banana(grow: &mut Growth, seed: u32) {
    let tall = 1.5 + 0.9 * random01(seed);
    let trunk = [Vec3::Y * -0.4, Vec3::Y * tall * 0.5, Vec3::Y * tall];
    grow.wood(&trunk, 6, (0.17, 0.11), LIANA);
    grow.crown(trunk[2], 8, (2.5, 0.42), 0.7, &BLADE, 5, seed + 40);
}

/// Big leaves on their stalks, each turned to the light.
fn bush(grow: &mut Growth, seed: u32) {
    grow.crown(Vec3::Y * 0.1, 8, (1.5, 0.36), 0.75, &BLADE, 4, seed);
    grow.crown(Vec3::Y * 0.5, 5, (1.1, 0.3), 0.6, &BLADE, 4, seed + 70);
}

/// How high the roots of the fig that straddles the track pass over the
/// middle of it (m), and how far out they come down.
const OVER: f32 = 9.0;
const FEET: (f32, f32) = (3.6, 9.5);

/// A fig that has grown over the track at `along`: its roots down either
/// side, its crown over them.
pub fn root_gate(track: &Track, terrain: &Terrain, along: f32) -> MeshBuilder {
    let mut grow = Growth::default();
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
        grow.wood(&curve(&points, 22), 6, (thick, thick * 0.8), PALE_BARK);
    }
    // Two trunks, where most of them come together.
    for side in [-1.0, 1.0] {
        let low = foot(side, 5.4, 0.0);
        let high = middle + across * side * (track.wall() + 2.0) + Vec3::Y * (OVER + 2.5);
        let points = [low, low.lerp(high, 0.5) + across * side * 0.5, high];
        grow.wood(&curve(&points, 8), 8, (1.7, 0.9), PALE_BARK);
    }
    for k in 0..9 {
        let random = |n: u32| random01(seed + 900 + 13 * k + n);
        let out = (k as f32 / 8.0 * 2.0 - 1.0) * (track.wall() + 6.0);
        let at = middle
            + across * out
            + ahead * 5.0 * (random(0) - 0.5)
            + Vec3::Y * (OVER + 4.8 + 2.0 * random(1) - 0.012 * out * out);
        let size = Vec3::new(1.0, 0.62, 1.0) * (3.0 + 1.1 * random(2));
        leaves(&mut grow, at, size, seed + 1200 + k);
        // (Those over the track hang clear of who rides under them.)
        let free = if out.abs() < track.wall() + 1.0 {
            2.2
        } else {
            7.0
        };
        grow.liana(
            at - Vec3::Y * 1.0,
            1.0 + free * random(3),
            seed + 1300 + 7 * k,
        );
    }
    grow.mesh
}

/// Grows on `mesh`, as part of what it is of.
fn on(mesh: &mut MeshBuilder, grow: impl FnOnce(&mut Growth)) {
    let mut growth = Growth {
        mesh: std::mem::take(mesh),
        ..default()
    };
    grow(&mut growth);
    *mesh = growth.mesh;
}

/// What takes root in a crack of old stone at `at` (see [`Growth::tuft`]).
pub fn tuft(mesh: &mut MeshBuilder, at: Vec3, size: f32, seed: u32) {
    on(mesh, |grow| {
        grow.tuft(at, size, green(seed).sprays, seed);
    });
}

/// What hangs `long` metres down a wall from `from`.
pub fn creeper(mesh: &mut MeshBuilder, from: Vec3, long: f32, seed: u32) {
    let count = (long / 0.55) as u32;
    on(mesh, |grow| {
        for k in 0..count {
            let aside = 0.4 * (random01(seed + 5 * k) - 0.5);
            let down = Vec3::Y * long * k as f32 / count as f32;
            let at = from - down + Vec3::new(aside, 0.0, aside);
            let seed = seed + 9 * k;
            grow.sprays(at, Vec3::splat(0.16), 2, green(seed).sprays, seed);
        }
    });
}
