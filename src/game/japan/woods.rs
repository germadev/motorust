//! The woods of an island of Japan in autumn, made in code (see
//! [`crate::game::forest`]): the dark evergreens its coasts are covered in,
//! red pines and black ones bent by the wind, cedars, bamboo, and among them
//! the maples, the ginkgos and a few late cherries; and what there is at
//! their feet, shrubs, dwarf bamboo, ferns, saplings and mossy rock.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::game::forest::{Flora, Growth, Leaves};
use crate::game::jungle::kit::{
    BARK, FROND, PALE_BARK, RED_BARK, ROCK, cane_of, crown_of, lances_of, needles_of, sheet,
    spray_of, stars_of,
};
use crate::game::shapes::curve;
use motorust_engine::geometry::{fbm, random01, smoothstep};

/// What grows, each in a few shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Plant {
    /// A maple, turned; and one that has only begun to.
    Maple,
    TurningMaple,
    Ginkgo,
    Cherry,
    /// An evergreen oak, dark and round.
    Oak,
    Pine,
    Cedar,
    Bamboo,
    /// Several trees as one, for the hills and what is far off: evergreens,
    /// some turned among them; and cedars.
    Grove,
    CedarGrove,
    /// What closes a wood's edge.
    Thicket,
    Shrub,
    /// Dwarf bamboo, knee-high.
    Sasa,
    Fern,
    /// Not a plant, but a rock with moss on it.
    Boulder,
}

impl Flora for Plant {
    const ALL: &'static [Plant] = &[
        Plant::Maple,
        Plant::TurningMaple,
        Plant::Ginkgo,
        Plant::Cherry,
        Plant::Oak,
        Plant::Pine,
        Plant::Cedar,
        Plant::Bamboo,
        Plant::Grove,
        Plant::CedarGrove,
        Plant::Thicket,
        Plant::Shrub,
        Plant::Sasa,
        Plant::Fern,
        Plant::Boulder,
    ];

    fn room(self) -> f32 {
        match self {
            Plant::Oak => 2.6,
            Plant::Maple | Plant::TurningMaple | Plant::Ginkgo | Plant::Cherry => 2.2,
            Plant::Pine => 2.1,
            Plant::Cedar => 1.7,
            Plant::Bamboo => 1.5,
            Plant::Grove | Plant::CedarGrove => 6.0,
            Plant::Thicket => 1.7,
            Plant::Boulder => 1.6,
            Plant::Shrub | Plant::Sasa | Plant::Fern => 0.6,
        }
    }

    fn seen(self) -> Option<f32> {
        match self {
            Plant::Thicket | Plant::Boulder => Some(320.0),
            Plant::Shrub => Some(170.0),
            Plant::Sasa | Plant::Fern => Some(130.0),
            _ => None,
        }
    }

    fn shades(self) -> bool {
        !matches!(
            self,
            Plant::Grove | Plant::CedarGrove | Plant::Shrub | Plant::Sasa | Plant::Fern
        )
    }

    fn lightens(self) -> bool {
        self.seen().is_none()
    }

    fn stone(self) -> bool {
        self == Plant::Boulder
    }

    fn grow(self, grow: &mut Growth, seed: u32) {
        match self {
            Plant::Maple => maple(grow, &TURNED, seed),
            Plant::TurningMaple => maple(grow, &TURNING, seed),
            Plant::Ginkgo => ginkgo(grow, seed),
            Plant::Cherry => cherry(grow, seed),
            Plant::Oak => oak(grow, seed),
            Plant::Pine => pine(grow, seed),
            Plant::Cedar => cedar(grow, seed),
            Plant::Bamboo => bamboo(grow, seed),
            Plant::Grove => grove(grow, seed),
            Plant::CedarGrove => cedar_grove(grow, seed),
            Plant::Thicket => thicket(grow, seed),
            Plant::Shrub => shrub(grow, seed),
            Plant::Sasa => sasa(grow, seed),
            Plant::Fern => fern(grow, seed),
            Plant::Boulder => boulder(grow, seed),
        }
    }
}

/// The colours of their leaves. (Those of a photograph: an autumn is mostly
/// brown and dark green, and its reds are deep.)
const TURNED: [Color; 6] = [
    crown_of(0.42, 0.1, 0.07),
    crown_of(0.52, 0.16, 0.08),
    crown_of(0.36, 0.09, 0.07),
    crown_of(0.58, 0.26, 0.1),
    crown_of(0.47, 0.13, 0.07),
    crown_of(0.6, 0.36, 0.13),
];
const TURNING: [Color; 5] = [
    crown_of(0.4, 0.37, 0.14),
    crown_of(0.55, 0.38, 0.14),
    crown_of(0.27, 0.33, 0.12),
    crown_of(0.56, 0.29, 0.11),
    crown_of(0.47, 0.42, 0.16),
];
const GOLD: [Color; 3] = [
    crown_of(0.58, 0.5, 0.07),
    crown_of(0.5, 0.46, 0.09),
    crown_of(0.63, 0.55, 0.1),
];
const BLOSSOM: [Color; 3] = [
    crown_of(0.74, 0.6, 0.6),
    crown_of(0.8, 0.69, 0.68),
    crown_of(0.68, 0.52, 0.54),
];
const EVERGREEN: [Color; 5] = [
    crown_of(0.15, 0.22, 0.09),
    crown_of(0.2, 0.27, 0.11),
    crown_of(0.12, 0.19, 0.09),
    crown_of(0.27, 0.3, 0.13),
    crown_of(0.17, 0.25, 0.09),
];
const PINE: [Color; 3] = [
    crown_of(0.13, 0.21, 0.1),
    crown_of(0.17, 0.25, 0.12),
    crown_of(0.1, 0.18, 0.1),
];
const CEDAR: [Color; 3] = [
    crown_of(0.12, 0.18, 0.08),
    crown_of(0.16, 0.2, 0.09),
    crown_of(0.18, 0.19, 0.09),
];
const LANCES: [Color; 3] = [
    crown_of(0.29, 0.38, 0.14),
    crown_of(0.36, 0.43, 0.17),
    crown_of(0.22, 0.32, 0.12),
];
const CANES: [Color; 3] = [
    cane_of(0.3, 0.38, 0.17),
    cane_of(0.39, 0.42, 0.21),
    cane_of(0.25, 0.34, 0.15),
];

fn one_of(colors: &[Color], random: f32) -> Color {
    colors[(random * colors.len() as f32) as usize % colors.len()]
}

fn around(turn: f32) -> Vec3 {
    Vec3::new(turn.cos(), 0.0, turn.sin())
}

/// A short trunk that forks near the ground, and the branches out of it, a
/// flat layer of leaves on each, one over another with air between them.
fn maple(grow: &mut Growth, colors: &[Color], seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 5.4 + 2.6 * random(0);
    let fork = Vec3::new(random(1) - 0.5, 1.5 + 0.5 * random(2), random(3) - 0.5);
    grow.wood(
        &curve(&[Vec3::Y * -0.6, 0.5 * fork, fork], 4),
        7,
        (0.3, 0.2),
        BARK,
    );
    let whole = (random(4) * colors.len() as f32) as usize;
    for k in 0..4 {
        let turn = TAU * (k as f32 + 0.5 * random(10 + k)) / 4.0;
        let out = (1.5 + 1.3 * random(20 + k)) * if k == 3 { 0.35 } else { 1.0 };
        let top =
            fork + around(turn) * out + Vec3::Y * (tall - 1.8) * (0.72 + 0.28 * random(30 + k));
        let middle = fork.lerp(top, 0.5) + around(turn) * 0.35;
        let bough = curve(&[fork, middle, top], 6);
        grow.wood(&bough, 5, (0.17, 0.05), BARK);
        for layer in 0..3 {
            let random = |n: u32| random01(seed + 100 + 37 * k + 7 * layer + n);
            let on = bough[2 + 2 * layer as usize];
            let aside = around(turn + 2.4 * (random(0) - 0.5)) * (0.9 - 0.2 * layer as f32);
            let wide = 1.75 - 0.28 * layer as f32 + 0.4 * random(1);
            // (Its outermost leaves turn first: the colours next to its own.)
            let mass = colors[(whole + (random(2) * 2.4) as usize) % colors.len()];
            let leaves = Leaves {
                mass,
                sprays: stars_of(mass),
            };
            let size = Vec3::new(wide, 0.52 + 0.14 * random(3), wide);
            grow.leaves(on + aside, size, leaves, 17, seed + 300 + 11 * k + layer);
        }
    }
}

fn ginkgo(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 9.0 + 3.5 * random(0);
    grow.wood(
        &[Vec3::Y * -0.7, Vec3::Y * tall],
        7,
        (0.34, 0.06),
        PALE_BARK,
    );
    for k in 0..12 {
        let up = k as f32 / 11.0;
        let turn = TAU * (0.382 * k as f32 + 0.12 * random(10 + k));
        let out = (0.7 + 1.5 * (PI * (0.18 + 0.72 * up)).sin()) * (0.8 + 0.4 * random(30 + k));
        let from = Vec3::Y * tall * (0.26 + 0.58 * up);
        let end = from + around(turn) * out + Vec3::Y * (0.8 + 0.5 * random(50 + k));
        grow.wood(&[from, end], 4, (0.1, 0.03), PALE_BARK);
        let mass = one_of(&GOLD, random(70 + k));
        let leaves = Leaves {
            mass,
            sprays: spray_of(mass),
        };
        let size = Vec3::new(1.0, 1.1, 1.0) * (1.2 + 0.4 * random(90 + k) - 0.45 * up);
        grow.leaves(end, size, leaves, 26, seed + 200 + k);
    }
}

/// A black trunk, and boughs that go out wide and hang.
fn cherry(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let fork = Vec3::new(
        0.6 * random(1) - 0.3,
        1.8 + 0.5 * random(2),
        0.6 * random(3) - 0.3,
    );
    grow.wood(&[Vec3::Y * -0.6, fork], 7, (0.36, 0.27), BARK);
    for k in 0..6 {
        let turn = TAU * (k as f32 + 0.6 * random(10 + k)) / 6.0;
        let out = 2.0 + 1.7 * random(20 + k);
        let rise = 1.6 + 2.0 * random(30 + k);
        let end = fork + around(turn) * out + Vec3::Y * rise;
        let bough = curve(&[fork, fork.lerp(end, 0.5) + Vec3::Y * 0.4, end], 6);
        grow.wood(&bough, 5, (0.18, 0.05), BARK);
        for piece in 0..2 {
            let random = |n: u32| random01(seed + 100 + 31 * k + 7 * piece + n);
            let mass = one_of(&BLOSSOM, random(0));
            let leaves = Leaves {
                mass,
                sprays: spray_of(mass),
            };
            let on = bough[3 + 3 * piece as usize] + Vec3::Y * 0.3 + (random(1) - 0.5) * Vec3::X;
            let size = Vec3::new(1.0, 0.72, 1.0) * (1.25 + 0.4 * random(2));
            grow.leaves(on, size, leaves, 17, seed + 200 + 5 * k + piece);
        }
    }
}

/// The tree most of the island's woods are of: a low, broad, dark crown, its
/// boughs each a mound of it.
fn oak(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 6.2 + 3.2 * random(0);
    let fork = Vec3::new(0.8 * random(1) - 0.4, 0.36 * tall, 0.8 * random(2) - 0.4);
    grow.wood(&[Vec3::Y * -0.8, 0.5 * fork, fork], 7, (0.44, 0.3), BARK);
    let whole = random(3);
    for k in 0..10 {
        let share = k as f32 / 9.0;
        let turn = TAU * (0.382 * k as f32 + 0.1 * random(10 + k));
        let out = (2.7 - 2.1 * share * share) * (0.75 + 0.45 * random(20 + k));
        let up = tall * (0.46 + 0.42 * share) + 0.6 * random(30 + k);
        let end = fork + around(turn) * out + Vec3::Y * (up - fork.y);
        if k < 6 {
            grow.wood(&[fork, end], 4, (0.18, 0.07), BARK);
        }
        let mass = one_of(&EVERGREEN, whole + 0.35 * random(40 + k));
        let leaves = Leaves {
            mass,
            sprays: spray_of(mass),
        };
        let size = Vec3::new(1.0, 0.78, 1.0) * (1.75 + 0.7 * random(50 + k));
        grow.leaves(end, size, leaves, 16, seed + 100 + k);
    }
}

/// A trunk the wind has bent, red where it is young, bare up to where flat
/// clouds of needles stand out of it, most on one side.
fn pine(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 7.5 + 5.0 * random(0);
    let wind = around(TAU * random(1));
    let bent = 0.16 * tall * (0.5 + random(2));
    let aside = wind.cross(Vec3::Y) * bent * 0.6 * (random(3) - 0.5);
    let line = curve(
        &[
            Vec3::Y * -0.7,
            Vec3::Y * 0.28 * tall - 0.3 * bent * wind,
            Vec3::Y * 0.62 * tall + 0.5 * bent * wind + aside,
            Vec3::Y * tall + bent * wind,
        ],
        12,
    );
    grow.wood(&line, 7, (0.33, 0.08), RED_BARK);
    for k in 0..8 {
        let share = k as f32 / 7.0;
        let from = line[((0.42 + 0.56 * share) * (line.len() - 1) as f32) as usize];
        // (More of them down the wind.)
        let turn = TAU * (0.382 * k as f32 + 0.1 * random(10 + k));
        let way = (around(turn) + 0.5 * wind).normalize_or(Vec3::X);
        let out = (2.6 - 1.7 * share) * (0.7 + 0.5 * random(20 + k));
        let end = from + way * out + Vec3::Y * (0.35 + 0.4 * random(30 + k));
        let bow = from.lerp(end, 0.6) - Vec3::Y * 0.25;
        grow.wood(&curve(&[from, bow, end], 4), 4, (0.11, 0.04), RED_BARK);
        let mass = one_of(&PINE, random(40 + k));
        let wide = 1.55 + 0.6 * random(50 + k) - 0.5 * share;
        for piece in 0..2 {
            let random = |n: u32| random01(seed + 100 + 19 * k + 7 * piece + n);
            let off = around(TAU * random(0)) * 0.55 * wide * piece as f32;
            let at = end + off + Vec3::Y * 0.25 * random(1);
            let size = Vec3::new(wide, 0.36 * wide, wide) * (1.0 - 0.25 * piece as f32);
            grow.clump(at, 0.86 * size, (8, 4), mass, seed + 200 + 2 * k + piece);
            grow.sprays(
                at + 0.08 * Vec3::Y,
                size,
                16,
                needles_of(mass),
                seed + 300 + 2 * k + piece,
            );
        }
    }
}

/// A tall straight trunk under a narrow crown, in tufts that hang.
fn cedar(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    let tall = 13.0 + 6.0 * random(0);
    grow.wood(
        &[Vec3::Y * -0.8, Vec3::Y * 0.96 * tall],
        7,
        (0.42, 0.06),
        RED_BARK,
    );
    let mass = one_of(&CEDAR, random(1));
    let bare = 0.24 + 0.14 * random(2);
    // (From afar, fewer and wider.)
    let count = if grow.far { 11 } else { 15 };
    for k in 0..count {
        let up = k as f32 / (count - 1) as f32;
        let turn = TAU * (0.382 * k as f32 + 0.15 * random(10 + k));
        let wide = 2.0 * (1.0 - up).powf(0.7) + 0.35;
        let at = Vec3::Y * tall * bare.lerp(0.97, up) + around(turn) * 0.42 * wide;
        let size = Vec3::new(wide, 0.95 + 0.35 * wide, wide) * (0.72 + 0.24 * random(30 + k));
        grow.clump(at, 0.9 * size, (7, 4), mass, seed + 100 + k);
        grow.sprays(
            at - 0.1 * size.y * Vec3::Y,
            size,
            10,
            needles_of(mass),
            seed + 200 + k,
        );
    }
}

/// A clump of canes, each bowing out at its top under its leaves.
fn bamboo(grow: &mut Growth, seed: u32) {
    let count = if grow.far { 6 } else { 11 };
    for k in 0..count {
        let random = |n: u32| random01(seed + 41 * k + n);
        let out = around(TAU * (0.382 * k as f32 + 0.1 * random(0)));
        let foot = out * 1.5 * (k as f32 / count as f32).sqrt();
        let tall = 8.5 + 4.5 * random(1);
        let bow = out + 0.6 * around(TAU * random(2));
        let line = curve(
            &[
                foot - 0.5 * Vec3::Y,
                foot + Vec3::Y * 0.5 * tall + 0.25 * bow,
                foot + Vec3::Y * 0.86 * tall + 1.1 * bow,
                foot + Vec3::Y * 0.97 * tall + 2.7 * bow,
            ],
            9,
        );
        let thick = if grow.far { 0.2 } else { 0.065 };
        // (From afar one is as thick as several.)
        let thin = if grow.far { 0.05 } else { 0.016 };
        let cane = one_of(&CANES, random(3));
        if grow.far {
            grow.wood(&[line[0], line[4], line[8]], 3, (thick, thin), cane);
        } else {
            grow.wood(&line, 5, (thick, thin), cane);
        }
        let mass = one_of(&LANCES, random(4));
        if grow.far {
            for piece in 0..2 {
                let at = line[5 + 2 * piece];
                let size = Vec3::new(1.5, 1.35, 1.5);
                grow.clump(at, size, (5, 3), mass, seed + 500 + 3 * k + piece as u32);
            }
            continue;
        }
        for spray in 0..6 {
            let random = |n: u32| random01(seed + 700 + 97 * k + 7 * spray + n);
            let along = 0.42 + 0.58 * (spray as f32 + random(0)) / 6.0;
            let on = along * (line.len() - 1) as f32;
            let on =
                line[on as usize].lerp(line[(on as usize + 1).min(line.len() - 1)], on.fract());
            let way = around(TAU * random(1));
            let at = on + way * (0.35 + 0.55 * random(2)) - 0.1 * Vec3::Y;
            let facing = (way + Vec3::Y * (random(3) - 0.1)).normalize_or(Vec3::Y);
            let lit = way + 0.8 * Vec3::Y;
            let wide = 0.95 + 0.4 * random(4);
            grow.spray(
                at,
                facing,
                lit,
                wide,
                lances_of(mass),
                seed + 13 * k + spray,
            );
        }
    }
}

/// A wood's trees, seven of them, in few pieces, their crowns down to one
/// another.
fn grove(grow: &mut Growth, seed: u32) {
    let parts = if grow.far { (5, 3) } else { (7, 4) };
    for k in 0..7 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let out = if k == 6 { 0.0 } else { 4.6 + 2.8 * random(0) };
        let foot = around(TAU * k as f32 / 6.0) * out;
        let tall = 4.6 + 4.2 * random(1);
        let trunk = [foot - Vec3::Y * 2.5, foot + Vec3::Y * tall];
        grow.wood(&trunk, 4, (0.3, 0.2), BARK);
        // One in five has turned.
        let mass = match random(4) {
            much if much < 0.09 => one_of(&TURNED, random(5)),
            much if much < 0.22 => one_of(&TURNING, random(5)),
            _ => one_of(&EVERGREEN, random(5)),
        };
        for piece in 0..if grow.far { 2 } else { 3 } {
            let random = |n: u32| random01(seed + 200 + 29 * k + 7 * piece + n);
            let aside = around(TAU * (piece as f32 / 3.0 + random(0))) * 1.25;
            let at = foot + aside + Vec3::Y * tall * (0.62 + 0.36 * random(1));
            let size = Vec3::new(1.0, 0.92, 1.0) * (2.3 + 0.9 * random(2));
            grow.clump(at, size, parts, mass, seed + 300 + 7 * k + piece);
            if piece == 2 {
                grow.sprays(at, size, 14, spray_of(mass), seed + 350 + k);
            }
        }
        if grow.far {
            continue;
        }
        let low = foot * 1.1 + Vec3::Y * 0.24 * tall;
        let shade = one_of(&EVERGREEN, random(6));
        let size = Vec3::new(2.7, 2.1, 2.7) * (0.8 + 0.4 * random(3));
        grow.clump(low, size, (6, 3), shade, seed + 400 + k);
    }
}

/// The same, of cedars.
fn cedar_grove(grow: &mut Growth, seed: u32) {
    let (parts, pieces) = if grow.far { ((5, 3), 3) } else { ((7, 4), 5) };
    for k in 0..8 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let out = if k == 7 { 0.0 } else { 3.4 + 2.8 * random(0) };
        let foot = around(TAU * k as f32 / 7.0) * out;
        let tall = 11.0 + 7.0 * random(1);
        let trunk = [foot - Vec3::Y * 2.5, foot + Vec3::Y * 0.9 * tall];
        let sides = if grow.far { 3 } else { 4 };
        grow.wood(&trunk, sides, (0.34, 0.12), RED_BARK);
        let mass = one_of(&CEDAR, random(2));
        for piece in 0..pieces {
            let up = piece as f32 / (pieces - 1) as f32;
            let wide = 2.35 - 1.65 * up;
            let at = foot + Vec3::Y * tall * (0.2 + 0.74 * up);
            let size = Vec3::new(wide, 0.62 * tall / pieces as f32, wide);
            grow.clump(at, size, parts, mass, seed + 200 + 5 * k + piece);
            if piece % 2 == 1 {
                grow.sprays(at, size, 8, needles_of(mass), seed + 260 + 5 * k + piece);
            }
        }
    }
}

fn thicket(grow: &mut Growth, seed: u32) {
    for k in 0..5 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let at = around(TAU * (k as f32 + random(0)) / 5.0) * (0.6 + 1.0 * random(1));
        let mass = if random(2) < 0.22 {
            one_of(&TURNING, random(3))
        } else {
            one_of(&EVERGREEN, random(3))
        };
        let leaves = Leaves {
            mass,
            sprays: spray_of(mass),
        };
        let size = Vec3::new(1.2, 1.0, 1.2) * (0.7 + 0.5 * random(4));
        let up = Vec3::Y * (0.5 + 1.0 * random(5));
        grow.leaves(at + up, size, leaves, 15, seed + 90 + k);
    }
    grow.crown(0.3 * Vec3::Y, 8, (1.5, 0.28), 0.62, &FROND, 4, seed + 60);
}

fn shrub(grow: &mut Growth, seed: u32) {
    for k in 0..3 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let at = around(TAU * (k as f32 + random(0)) / 3.0) * 0.55 + Vec3::Y * 0.35;
        let mass = if random(1) < 0.3 {
            one_of(&TURNING, random(2))
        } else {
            one_of(&EVERGREEN, random(2))
        };
        let leaves = Leaves {
            mass,
            sprays: spray_of(mass),
        };
        let size = Vec3::new(0.75, 0.55, 0.75) * (0.75 + 0.5 * random(3));
        grow.leaves(at, size, leaves, 9, seed + 90 + k);
    }
}

fn sasa(grow: &mut Growth, seed: u32) {
    for k in 0..8 {
        let random = |n: u32| random01(seed + 17 * k + n);
        let way = around(TAU * (0.382 * k as f32));
        let at = way * 1.4 * (k as f32 / 8.0).sqrt() + Vec3::Y * (0.3 + 0.35 * random(0));
        let mass = one_of(&LANCES, random(1));
        let facing = (Vec3::Y + 0.8 * around(TAU * random(2))).normalize();
        grow.spray(
            at,
            facing,
            Vec3::Y,
            0.72 + 0.25 * random(3),
            lances_of(mass),
            seed + k,
        );
    }
}

fn fern(grow: &mut Growth, seed: u32) {
    grow.crown(0.04 * Vec3::Y, 9, (0.95, 0.19), 0.66, &FROND, 4, seed);
}

fn boulder(grow: &mut Growth, seed: u32) {
    let random = |n: u32| random01(seed + n);
    for k in 0..3 {
        let size = Vec3::new(1.5, 1.05 + 0.5 * random(k), 1.2 + 0.5 * random(5 + k))
            * [1.0, 0.55, 0.36][k as usize];
        let turn = TAU * random(10 + k);
        let at = around(turn) * [0.0, 1.45, 1.6][k as usize] + 0.12 * size.y * Vec3::Y;
        let salt = seed as f32 * 0.37 + 9.0 * k as f32;
        sheet(
            &mut grow.mesh,
            (12, 8),
            Vec2::new(TAU * size.x, PI * size.y),
            |u, v| {
                let (round, up) = (TAU * u, PI * v);
                let out = Vec3::new(up.sin() * round.cos(), -up.cos(), up.sin() * round.sin());
                // Broken flat here and there.
                let on = Vec2::new(out.x * 1.5 + out.y, out.z * 1.5 - 0.7 * out.y) + salt;
                let lump = 0.72 + 0.6 * smoothstep(0.32, 0.62, fbm(on, 3));
                let at_out = Quat::from_rotation_y(turn) * (out * size * lump);
                at + at_out
            },
            |_, _| ROCK,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::japan::Japan;
    use motorust_engine::track::Track;
    use motorust_engine::world::terrain::Terrain;

    #[test]
    fn a_wood_s_plants_are_no_heavier_than_a_wood_of_them_can_bear() {
        crate::game::forest::tests::assert_light(|_: Plant| 3300);
    }

    #[test]
    fn the_woods_are_thick_and_keep_off_the_track_and_the_water() {
        let circuit = (crate::game::CIRCUITS.iter())
            .find(|circuit| circuit.name == "Ghost Island")
            .expect("the island of Japan");
        let japan: &Japan = circuit.scenery.themes.get().expect("its theme");
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let mut count = 0;
        let mut kinds = Vec::new();
        for grove in japan.groves {
            for grown in grove.grown(&track, &terrain, |_, _| true) {
                let at = grown.at.translation.xz();
                assert!(track.nearest(at).distance > track.wall() + 0.7, "{at}");
                assert!(terrain.height(at) > terrain.water_level(at), "{at}");
                count += 1;
                if !kinds.contains(&grown.plant) {
                    kinds.push(grown.plant);
                }
            }
        }
        assert!((4000..9000).contains(&count), "{count}");
        assert_eq!(kinds.len(), Plant::ALL.len(), "{kinds:?}");
    }
}
