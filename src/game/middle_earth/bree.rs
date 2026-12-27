//! The houses of Bree: timber-framed, no two alike, wall to wall along the
//! street as a village grows, with a lane or a yard's wall between some; and
//! others behind them in their gardens.
//!
//! Each is made about the middle of its front, on the ground, its front to
//! +Z, of the stuffs Puerto Alpino's village is ([`crate::game::alpine`]).

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::game::alpine::kit::*;
use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Side, Span};
use motorust_engine::world::terrain::Terrain;

/// A row of houses along one side of the road, their fronts `lateral` metres
/// from the middle of it or a little more; with others `behind` them, or not.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub span: Span,
    pub side: Side,
    pub lateral: f32,
    #[serde(default)]
    pub behind: bool,
}

/// How far down their walls go, for the ground to slope under them (m), and
/// how much it may under one.
const FOOT: f32 = 3.0;
const STEEP: f32 = 2.2;
/// How far back from the row the ones behind begin (m).
const BEHIND: f32 = 17.0;

/// A house to be built: the middle of its front, on the ground, and how it is.
#[derive(Clone, Copy, Debug)]
pub struct Plot {
    pub at: Transform,
    pub wide: f32,
    pub deep: f32,
    floors: u32,
    /// Its ridge along the street, rather than its gable on it.
    eaves: bool,
    seed: u32,
    /// How far to the next house along the row, for a wall across it, and
    /// which way that is (1 to its +X, -1 to its -X).
    gap: f32,
    next: f32,
}

impl Plot {
    /// The middle of its ground.
    pub fn middle(&self) -> Vec2 {
        (self.at * Vec3::new(0.0, 0.0, -self.deep / 2.0)).xz()
    }

    /// Its corners, on the ground's plan.
    pub fn corners(&self) -> [Vec2; 4] {
        [(-0.5, 0.0), (0.5, 0.0), (0.5, -1.0), (-0.5, -1.0)]
            .map(|(x, z)| (self.at * Vec3::new(x * self.wide, 0.0, z * self.deep)).xz())
    }

    pub fn takes(&self) -> Footprint {
        (self.middle(), 0.5 * self.wide.max(self.deep) + 1.6)
    }

    /// Whether it may stand there: on ground level enough, away from every
    /// road and from what is `taken`.
    fn stands(&self, track: &Track, terrain: &Terrain, taken: &[Footprint]) -> bool {
        let corners = self.corners();
        let heights = corners.map(|at| terrain.height(at));
        let low = heights.into_iter().fold(f32::MAX, f32::min);
        let high = heights.into_iter().fold(f32::MIN, f32::max);
        high - low < STEEP
            && (corners.into_iter().chain([self.middle()])).all(|at| {
                track.nearest(at).distance > track.wall() + 1.2
                    && terrain.height(at) > terrain.water_level(at) + 0.6
            })
            && !(taken.iter()).any(|(at, reach)| {
                at.distance(self.middle()) < reach + 0.42 * (self.wide + self.deep)
            })
    }
}

/// The houses of a row and those behind it, clear of the road and of `taken`.
pub fn plots(row: &Row, track: &Track, terrain: &Terrain, taken: &[Footprint]) -> Vec<Plot> {
    let lap = track.lap_length();
    let long = row.span.length(lap);
    let side = row.side.sign();
    let mut plots = Vec::new();
    let lines = if row.behind { 2 } else { 1 };
    for line in 0..lines {
        let mut along = row.span.from + 9.0 * line as f32;
        let mut k = 0;
        while along - row.span.from < long {
            let seed = row.span.from as u32 * 2
                + (row.side == Side::Left) as u32 * 977
                + 4001 * line
                + 37 * k;
            k += 1;
            let random = |n: u32| random01(seed * 9 + n + 700);
            let wide = 5.6 + 4.2 * random(0);
            let eaves = wide > 7.4 || random(1) < 0.25;
            let back = match line {
                0 => 1.6 * random(2) * random(2),
                _ => BEHIND + 7.0 * random(2),
            };
            let index = track.index_at((along + 0.5 * wide).rem_euclid(lap));
            let front = track.offset_point(index, side * (row.lateral + back));
            let street = track.offset_point(index, 0.0) - front;
            let askew = if line == 0 { 0.1 } else { 0.7 };
            let turn = street.x.atan2(street.y) + askew * (random(3) - 0.5);
            // Wall to wall with the next, or a lane between.
            let gap = match line {
                0 if random(4) < 0.6 => 0.05,
                0 => 2.2 + 3.4 * random(5),
                _ => 6.0 + 9.0 * random(5),
            };
            let mut plot = Plot {
                at: Transform::from_xyz(front.x, 0.0, front.y)
                    .with_rotation(Quat::from_rotation_y(turn)),
                wide,
                deep: 7.6 + 2.6 * random(6),
                floors: if line == 0 && random(7) < 0.62 { 2 } else { 1 },
                eaves,
                seed,
                gap,
                next: side,
            };
            // (The road is as wide out there as in the middle, or more.)
            along += (wide + gap) * lap_share(track, index, side * (row.lateral + back + 4.0));
            let near = |other: &Plot| {
                let apart = other.middle().distance(plot.middle());
                let both = other.wide + plot.wide;
                // (Side by side in a row, but not into one another where it
                // bends.)
                let least = if line == 0 {
                    0.43 * both
                } else {
                    0.5 * both + 4.0
                };
                apart < least
            };
            if !plot.stands(track, terrain, taken) || plots.iter().any(near) {
                continue;
            }
            // Its floor over the highest of the ground at its front.
            let sill = plot.corners()[..2]
                .iter()
                .chain([&front])
                .map(|&at| terrain.height(at))
                .fold(f32::MIN, f32::max);
            plot.at.translation.y = sill;
            plots.push(plot);
        }
    }
    plots
}

/// The paving before a row, from the foot of the road's wall to the houses:
/// worn flags, over the ground as it lies.
pub fn paving(row: &Row, track: &Track, terrain: &Terrain) -> MeshBuilder {
    const LONG: f32 = 2.0;
    const ACROSS: usize = 3;
    const OVER: f32 = 0.05;
    let mut mesh = MeshBuilder::default();
    let side = row.side.sign();
    let lap = track.lap_length();
    let from = track.wall() + 0.35;
    let line = |along: f32| {
        let index = track.index_at(along.rem_euclid(lap));
        std::array::from_fn::<Vec3, { ACROSS + 1 }, _>(|k| {
            // (Its edge under the houses, ragged where there are none.)
            let ragged = if k == ACROSS {
                random01(index as u32 * 3 + 5)
            } else {
                0.0
            };
            let out = from.lerp(row.lateral + 0.9 + 0.8 * ragged, k as f32 / ACROSS as f32);
            let at = track.offset_point(index, side * out);
            Vec3::new(at.x, terrain.height(at) + OVER, at.y)
        })
    };
    let long = row.span.length(lap);
    let parts = (long / LONG) as usize;
    let mut before = line(row.span.from);
    for part in 1..=parts {
        let along = LONG * part as f32;
        let now = line(row.span.from + along);
        for k in 0..ACROSS {
            let corners = [before[k], now[k], now[k + 1], before[k + 1]];
            let clear =
                (corners.iter()).all(|at| track.nearest(at.xz()).distance > track.wall() + 0.2);
            if !clear {
                continue;
            }
            let across = (row.lateral - from) / ACROSS as f32;
            let on = [
                Vec2::new(along - LONG, k as f32 * across),
                Vec2::new(along, k as f32 * across),
                Vec2::new(along, (k + 1) as f32 * across),
                Vec2::new(along - LONG, (k + 1) as f32 * across),
            ];
            let out = terrain.normal(corners[0].xz());
            let quad = [0, 1, 2, 3].map(|c| (corners[c], on[c]));
            mesh.quad(quad, out, FLAGS);
        }
        before = now;
    }
    mesh
}

/// How long the middle of the road is for a metre along a line so far out
/// from it: on the outside of a bend, less than one.
fn lap_share(track: &Track, index: usize, out: f32) -> f32 {
    let step = 4;
    let count = track.sample_count();
    let [a, b] = [(index + count - step) % count, (index + step) % count];
    let across = |out: f32| {
        track
            .offset_point(a, out)
            .distance(track.offset_point(b, out))
    };
    (across(0.0) / across(out).max(0.1)).clamp(0.4, 2.5)
}

/// Its oak, tarred or grey with the weather; its walls limewashed.
const OAK: [Color; 4] = [
    Color::srgba(0.16, 0.115, 0.08, 0.2),
    Color::srgba(0.24, 0.18, 0.125, 0.2),
    Color::srgba(0.34, 0.29, 0.235, 0.2),
    Color::srgba(0.2, 0.15, 0.115, 0.2),
];
const LIMEWASH: [Color; 6] = [
    Color::srgba(0.74, 0.7, 0.61, 1.0),
    Color::srgba(0.68, 0.61, 0.48, 1.0),
    Color::srgba(0.7, 0.55, 0.41, 1.0),
    Color::srgba(0.77, 0.75, 0.69, 1.0),
    Color::srgba(0.61, 0.55, 0.46, 1.0),
    Color::srgba(0.63, 0.44, 0.34, 1.0),
];
/// Stone slates, clay tiles browned with age, oak shingles.
const TILES: [Color; 6] = [
    Color::srgba(0.33, 0.31, 0.28, 0.6),
    Color::srgba(0.4, 0.25, 0.18, 0.6),
    Color::srgba(0.36, 0.29, 0.22, 0.6),
    Color::srgba(0.28, 0.28, 0.28, 0.6),
    Color::srgba(0.44, 0.29, 0.21, 0.6),
    Color::srgba(0.31, 0.27, 0.21, 0.6),
];
const RUBBLE: Color = Color::srgba(0.5, 0.47, 0.42, 0.4);
const FLAGS: Color = Color::srgba(0.42, 0.375, 0.315, 0.4);
const CLAY: Color = Color::srgba(0.52, 0.27, 0.18, 0.2);
const DOORS: [Color; 5] = [
    Color::srgba(0.16, 0.25, 0.17, 0.2),
    Color::srgba(0.3, 0.12, 0.09, 0.2),
    Color::srgba(0.22, 0.15, 0.1, 0.2),
    Color::srgba(0.15, 0.2, 0.27, 0.2),
    Color::srgba(0.33, 0.25, 0.15, 0.2),
];

/// How high its ground floor is and each over it (m), how far each stands out
/// over the one below at the front, and how thick its beams are.
const GROUND: f32 = 2.7;
const STOREY: f32 = 2.45;
const JETTY: f32 = 0.42;
const BEAM: f32 = 0.2;

/// A wall: `on` puts the middle of its foot in the house, looking along +Z.
#[derive(Clone, Copy)]
struct Wall {
    on: Transform,
    wide: f32,
    high: f32,
}

impl Wall {
    fn slab(&self, mesh: &mut MeshBuilder, at: Vec3, size: Vec3, color: Color) {
        slab(mesh, self.on * Transform::from_translation(at), size, color);
    }

    /// A beam from `a` to `b` on it (across, up), a hand's breadth proud.
    fn beam(&self, mesh: &mut MeshBuilder, a: Vec2, b: Vec2, thick: f32, color: Color) {
        let way = b - a;
        let on = Transform::from_translation(((a + b) / 2.0).extend(0.025))
            .with_rotation(Quat::from_rotation_z(way.y.atan2(way.x)));
        let size = Vec3::new(way.length(), thick, 0.11);
        slab(mesh, self.on * on, size, color);
    }

    /// Its frame: a sill and a plate, posts between its windows, a rail, and
    /// braces in its corners.
    fn framed(&self, mesh: &mut MeshBuilder, bays: u32, oak: Color, seed: u32) {
        let half = 0.5 * self.wide - 0.5 * BEAM;
        let top = self.high - 0.5 * BEAM;
        for y in [0.5 * BEAM, top] {
            let (a, b) = (Vec2::new(-half, y), Vec2::new(half, y));
            self.beam(mesh, a, b, 1.15 * BEAM, oak);
        }
        let bay = 2.0 * half / bays as f32;
        for k in 0..=bays {
            let x = -half + bay * k as f32;
            // (No beam hewn by hand is quite plumb.)
            let lean = 0.05 * (random01(seed + 7 * k) - 0.5);
            let (a, b) = (Vec2::new(x, 0.0), Vec2::new(x + lean, top));
            self.beam(mesh, a, b, BEAM, oak);
        }
        let rail = 0.36 * self.high;
        let (a, b) = (Vec2::new(-half, rail), Vec2::new(half, rail));
        self.beam(mesh, a, b, 0.7 * BEAM, oak);
        for (k, end) in [(0, -1.0), (bays - 1, 1.0)] {
            if bays < 2 && k > 0 {
                break;
            }
            let (a, b) = (
                Vec2::new(end * half, 0.95 * top),
                Vec2::new(end * (half - 0.8 * bay), 0.1),
            );
            self.beam(mesh, a, b, 0.8 * BEAM, oak);
        }
        // Crossed under some of its windows.
        for k in 1..bays.max(1) - 1 {
            if random01(seed + 31 * k) < 0.5 {
                let x = -half + bay * k as f32;
                for (a, b) in [((0.0, 0.1), (bay, rail)), ((bay, 0.1), (0.0, rail))] {
                    let (a, b) = (Vec2::from(a) + x * Vec2::X, Vec2::from(b) + x * Vec2::X);
                    self.beam(mesh, a, b, 0.55 * BEAM, oak);
                }
            }
        }
    }

    /// A window of small panes, with its shutters or without.
    fn window(
        &self,
        mesh: &mut MeshBuilder,
        at: Vec2,
        size: Vec2,
        oak: Color,
        shutters: Option<Color>,
    ) {
        self.slab(mesh, at.extend(0.01), size.extend(0.06), GLASS);
        for side in [-1.0, 1.0] {
            let jamb = at + Vec2::new(0.5 * size.x * side, 0.0);
            let head = at + Vec2::new(0.0, 0.5 * size.y * side);
            self.slab(
                mesh,
                jamb.extend(0.05),
                Vec3::new(0.09, size.y + 0.09, 0.14),
                oak,
            );
            self.slab(mesh, head.extend(0.05), Vec3::new(size.x, 0.09, 0.14), oak);
            if let Some(color) = shutters {
                let leaf = at + Vec2::new(0.79 * size.x * side, 0.0);
                self.slab(
                    mesh,
                    leaf.extend(0.07),
                    Vec3::new(0.5 * size.x, size.y + 0.05, 0.05),
                    color,
                );
            }
        }
        let lights = (size.x / 0.42).round().max(1.0) as u32;
        for k in 1..lights {
            let x = size.x * (k as f32 / lights as f32 - 0.5);
            self.slab(
                mesh,
                (at + x * Vec2::X).extend(0.04),
                Vec3::new(0.05, size.y, 0.07),
                oak,
            );
        }
        for up in [-0.17, 0.17] {
            let bar = at + Vec2::new(0.0, up * size.y);
            self.slab(mesh, bar.extend(0.035), Vec3::new(size.x, 0.03, 0.05), oak);
        }
        // Its sill.
        let sill = at - Vec2::new(0.0, 0.5 * size.y + 0.07);
        self.slab(
            mesh,
            sill.extend(0.1),
            Vec3::new(size.x + 0.24, 0.07, 0.24),
            oak,
        );
    }

    /// A gable over it, `rise` high, its frame on it.
    fn gable(&self, mesh: &mut MeshBuilder, rise: f32, lime: Color, oak: Color, seed: u32) {
        let half = 0.5 * self.wide;
        let corner = |x: f32, y: f32| {
            (
                self.on * Vec3::new(x, self.high + y, 0.0),
                Vec2::new(x, self.high + y),
            )
        };
        mesh.triangle(
            [corner(-half, 0.0), corner(half, 0.0), corner(0.0, rise)],
            self.on.rotation * Vec3::Z,
            lime,
        );
        let at = |x: f32, y: f32| Vec2::new(x, self.high + y);
        for side in [-1.0, 1.0] {
            self.beam(
                mesh,
                at(side * (half - 0.1), 0.02),
                at(0.0, rise - 0.12),
                BEAM,
                oak,
            );
            self.beam(
                mesh,
                at(side * 0.42 * half, 0.0),
                at(side * 0.42 * half, 0.56 * rise),
                0.8 * BEAM,
                oak,
            );
        }
        let collar = 0.48 * rise;
        let reach = half * (1.0 - collar / rise) - 0.1;
        self.beam(mesh, at(-reach, collar), at(reach, collar), 0.9 * BEAM, oak);
        self.beam(mesh, at(0.0, collar), at(0.0, rise - 0.2), 0.8 * BEAM, oak);
        if half > 2.4 {
            let size = Vec2::new(0.78, (0.3 * rise).min(0.95));
            let middle = at(0.0, 0.24 * rise);
            self.window(mesh, middle, size, oak, None);
        } else if random01(seed) < 0.5 {
            self.beam(mesh, at(0.0, 0.0), at(0.0, collar), 0.8 * BEAM, oak);
        }
    }
}

/// A steep roof, its ridge along `on`'s Z at `top` from `-half_long` to
/// `half_long`, its eaves `half` metres out and `down` lower: a little sunk
/// along its middle, as an old one is, its tiles thick at the edges.
fn roof(
    mesh: &mut MeshBuilder,
    on: Transform,
    (half, half_long): (f32, f32),
    (top, down): (f32, f32),
    (tiles, oak): (Color, Color),
    seed: u32,
) {
    const THICK: f32 = 0.2;
    const PARTS: usize = 6;
    let slope = Vec2::new(half, down).length();
    let sunk = |v: f32| -> f32 {
        let across = 1.0 - (2.0 * v - 1.0).powi(2);
        let k = (v * PARTS as f32).round() as u32;
        0.035 * half_long * across + 0.05 * random01(seed + 5 * k)
    };
    for side in [-1.0, 1.0] {
        let place = |u: f32, v: f32, up: f32| {
            // (Its foot kicked out a little, as they are.)
            let y = top - down * u.powf(0.94) - sunk(v) * (1.0 - 0.5 * u) + up;
            on * Vec3::new(side * half * u, y, (2.0 * v - 1.0) * half_long)
        };
        let out = on.rotation * Vec3::new(side * down, half, 0.0).normalize();
        for k in 0..PARTS {
            let [v0, v1] = [k, k + 1].map(|k| k as f32 / PARTS as f32);
            for (u0, u1) in [(0.0, 0.5), (0.5, 1.0)] {
                let corner = |u: f32, v: f32, up: f32| {
                    let coordinates = Vec2::new(2.0 * v * half_long, (1.0 - u) * slope);
                    (place(u, v, up), coordinates)
                };
                mesh.quad(
                    [
                        corner(u0, v0, THICK),
                        corner(u0, v1, THICK),
                        corner(u1, v1, THICK),
                        corner(u1, v0, THICK),
                    ],
                    out,
                    tiles,
                );
                mesh.quad(
                    [
                        corner(u0, v0, 0.0),
                        corner(u0, v1, 0.0),
                        corner(u1, v1, 0.0),
                        corner(u1, v0, 0.0),
                    ],
                    -out,
                    oak,
                );
            }
            // The edge of the eaves.
            let eaves = [
                place(1.0, v0, -0.04),
                place(1.0, v1, -0.04),
                place(1.0, v1, THICK),
                place(1.0, v0, THICK),
            ];
            flat(mesh, eaves, on.rotation * (side * Vec3::X), tiles);
        }
        // Its bargeboards.
        for (v, way) in [(0.0, -1.0), (1.0, 1.0)] {
            for (u0, u1) in [(0.0, 0.5), (0.5, 1.0)] {
                let board = [
                    place(u0, v, -0.1),
                    place(u1, v, -0.1),
                    place(u1, v, THICK + 0.02),
                    place(u0, v, THICK + 0.02),
                ];
                flat(mesh, board, on.rotation * (way * Vec3::Z), oak);
            }
        }
    }
    // The tiles along its ridge.
    for k in 0..PARTS {
        let [a, b] = [k, k + 1].map(|k| {
            let v = k as f32 / PARTS as f32;
            on * Vec3::new(0.0, top - sunk(v) + THICK, (2.0 * v - 1.0) * half_long)
        });
        mesh.beam(a, b, 0.3, 0.16, tiles);
    }
}

/// A chimney up to `top`, its pots on it.
fn chimney(mesh: &mut MeshBuilder, at: Vec3, top: f32, pots: u32) {
    let half = Vec3::new(0.32 + 0.2 * pots as f32, 0.0, 0.38);
    boxed(mesh, at - half, (at + half).with_y(top), RUBBLE);
    let cap = half + Vec3::new(0.09, 0.0, 0.09);
    let (low, high) = ((at - cap).with_y(top - 0.32), (at + cap).with_y(top - 0.12));
    boxed(mesh, low, high, STONE);
    for k in 0..pots {
        let x = 0.42 * (k as f32 - 0.5 * (pots - 1) as f32);
        let foot = Transform::from_xyz(at.x + x, top, at.z);
        let profile = [(0.15, -0.05), (0.12, 0.45), (0.0, 0.45)];
        drum(mesh, foot, &profile, 8, |_| CLAY);
    }
}

/// A house of Bree on its plot.
pub fn house(plot: &Plot) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let mesh = &mut mesh;
    let seed = plot.seed;
    let random = |n: u32| random01(seed * 13 + n);
    let any = |n: u32, of: usize| (random(n) * of as f32) as usize % of;
    let oak = OAK[any(1, OAK.len())];
    let lime = LIMEWASH[any(2, LIMEWASH.len())];
    let tiles = TILES[any(3, TILES.len())];
    let door_color = DOORS[any(4, DOORS.len())];
    let shutters = (random(5) < 0.4).then_some(door_color);
    // Its ground floor of stone, or framed as the ones over it.
    let stone = random(6) < 0.42;
    let (half, deep) = (0.5 * plot.wide, plot.deep);
    // Its foot, down into the ground.
    boxed(
        mesh,
        Vec3::new(-half - 0.06, -FOOT, -deep - 0.06),
        Vec3::new(half + 0.06, 0.38, 0.06),
        RUBBLE,
    );
    let bays = ((plot.wide - 0.4) / 1.45).round().max(3.0) as u32;
    let side_bays = (deep / 1.9).round() as u32;
    let mut front = 0.0;
    let mut foot = 0.0;
    for floor in 0..=plot.floors {
        let high = if floor == 0 { GROUND } else { STOREY };
        let jetty = if floor == 0 { 0.0 } else { JETTY };
        if floor > 0 {
            // What it stands out on: the ends of its joists.
            let joists = (plot.wide / 0.62) as u32;
            for k in 0..=joists {
                let x = -half + 0.12 + (plot.wide - 0.24) * k as f32 / joists as f32;
                boxed(
                    mesh,
                    Vec3::new(x - 0.07, foot - 0.17, front - 0.3),
                    Vec3::new(x + 0.07, foot + 0.01, front + jetty + 0.04),
                    oak,
                );
            }
        }
        front += jetty;
        let solid = stone && floor == 0;
        let color = if solid { RUBBLE } else { lime };
        boxed(
            mesh,
            Vec3::new(-half, foot, -deep),
            Vec3::new(half, foot + high, front),
            color,
        );
        let long = deep + front;
        let walls = [
            (Vec3::new(0.0, foot, front), 0.0, plot.wide, bays),
            (
                Vec3::new(half, foot, 0.5 * (front - deep)),
                FRAC_PI_2,
                long,
                side_bays,
            ),
            (
                Vec3::new(-half, foot, 0.5 * (front - deep)),
                -FRAC_PI_2,
                long,
                side_bays,
            ),
            (Vec3::new(0.0, foot, -deep), PI, plot.wide, bays),
        ];
        // The bay its door is in: not in the middle.
        let door = if random(7) < 0.5 { 0 } else { bays - 1 };
        for (which, (at, yaw, wide, bays)) in walls.into_iter().enumerate() {
            let wall = Wall {
                on: Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)),
                wide,
                high,
            };
            let salt = seed + 97 * floor + 389 * which as u32;
            if !solid {
                wall.framed(mesh, bays, oak, salt);
            }
            let bay = (wide - BEAM) / bays as f32;
            for k in 0..bays {
                let x = bay * (k as f32 + 0.5 - 0.5 * bays as f32);
                if which == 0 && floor == 0 && k == door {
                    let size = Vec3::new(0.98, 2.0, 0.1);
                    wall.slab(mesh, Vec3::new(x, 1.12, 0.0), size, door_color);
                    for side in [-1.0, 1.0] {
                        let at = Vec3::new(x + 0.54 * side, 1.12, 0.05);
                        wall.slab(mesh, at, Vec3::new(0.13, 2.1, 0.2), oak);
                    }
                    let at = Vec3::new(x, 2.18, 0.06);
                    wall.slab(mesh, at, Vec3::new(1.3, 0.18, 0.24), oak);
                    // Its steps, down to the street.
                    for (k, deep) in [(0.0, 0.5), (1.0, 0.85), (2.0, 1.2)] {
                        let (low, high) = (
                            Vec3::new(x - 0.75, -FOOT, 0.0),
                            Vec3::new(x + 0.75, 0.12 - 0.17 * k, deep),
                        );
                        boxed(mesh, low, high, STONE);
                    }
                    if random(8) < 0.55 {
                        // A little roof over it.
                        let hood = Transform::from_xyz(x, 2.72, 0.42)
                            .with_rotation(Quat::from_rotation_x(0.5));
                        slab(mesh, hood, Vec3::new(1.7, 0.09, 1.05), tiles);
                        for side in [-1.0, 1.0] {
                            let foot = Vec3::new(x + 0.72 * side, 1.95, 0.03);
                            let head = foot + Vec3::new(0.0, 0.52, 0.72);
                            bar(mesh, foot, head, 0.1, oak);
                        }
                    }
                    continue;
                }
                // Its other walls look on the neighbours': fewer there.
                let some = if which == 0 { 0.86 } else { 0.4 };
                if random01(salt + 11 * k) > some {
                    continue;
                }
                let size = Vec2::new((0.72 * bay).min(1.25), if floor == 0 { 1.0 } else { 1.12 });
                let shutters = shutters.filter(|_| bay > 1.6 && which == 0);
                wall.window(mesh, Vec2::new(x, 0.62 * high), size, oak, shutters);
            }
        }
        foot += high;
    }
    // Its roof, steep: its gable on the street, or its eaves.
    let middle = 0.5 * (front - deep);
    let long = deep + front;
    let (across, along, turn) = if plot.eaves {
        (long, plot.wide, FRAC_PI_2)
    } else {
        (plot.wide, long, 0.0)
    };
    let on = Transform::from_xyz(0.0, 0.0, middle).with_rotation(Quat::from_rotation_y(turn));
    let rise = across * (0.5 + 0.09 * random(9)).min(4.7 / across);
    for (way, yaw) in [(1.0, 0.0), (-1.0, PI)] {
        let end = Wall {
            on: on
                * Transform::from_xyz(0.0, 0.0, way * 0.5 * along)
                    .with_rotation(Quat::from_rotation_y(yaw)),
            wide: across,
            high: foot,
        };
        end.gable(mesh, rise, lime, oak, seed + yaw as u32);
    }
    let over = 0.36;
    let share = (0.5 * across + over) / (0.5 * across);
    // (Neighbours stand wall to wall: over their sides only a little.)
    let past = if plot.eaves { 0.05 } else { 0.42 };
    roof(
        mesh,
        on,
        (0.5 * across + over, 0.5 * along + past),
        (foot + rise + 0.04, rise * share),
        (tiles, oak),
        seed,
    );
    let ridge = foot + rise;
    let stack = if plot.eaves {
        let side = if random(10) < 0.5 { -1.0 } else { 1.0 };
        Vec3::new(side * (half - 0.7), foot, middle - 0.5)
    } else {
        Vec3::new(0.3 * half, foot, middle - 0.28 * long)
    };
    chimney(
        mesh,
        stack,
        ridge + 0.9 + 0.5 * random(11),
        1 + any(12, 3) as u32,
    );
    // A dormer or two in a roof whose eaves are on the street.
    if plot.eaves {
        let dormers = 1 + (plot.wide > 8.2) as u32;
        for k in 0..dormers {
            let x = plot.wide * ((k as f32 + 0.5) / dormers as f32 - 0.5);
            dormer(
                mesh,
                Vec3::new(x, foot, front),
                rise / (0.5 * across),
                (lime, oak, tiles),
            );
        }
    }
    yard(mesh, plot, (oak, random(13), random(14)));
    std::mem::take(mesh)
}

/// A window under a little gable, out of a roof that climbs `slope` a metre
/// back from its eaves at `eaves`.
fn dormer(
    mesh: &mut MeshBuilder,
    eaves: Vec3,
    slope: f32,
    (lime, oak, tiles): (Color, Color, Color),
) {
    let (wide, high) = (1.3, 1.25);
    let face = eaves + Vec3::new(0.0, 0.62 * slope, -0.62);
    let back = (high + 0.6) / slope;
    boxed(
        mesh,
        face + Vec3::new(-0.5 * wide, -0.3, -back),
        face + Vec3::new(0.5 * wide, high, 0.0),
        lime,
    );
    let wall = Wall {
        on: Transform::from_translation(face),
        wide,
        high,
    };
    let half = 0.5 * wide;
    for side in [-1.0, 1.0] {
        let x = side * (half - 0.07);
        wall.beam(mesh, Vec2::new(x, 0.0), Vec2::new(x, high), 0.14, oak);
    }
    wall.window(mesh, Vec2::new(0.0, 0.66), Vec2::new(0.8, 0.86), oak, None);
    let rise = 0.62;
    let on = [(-half, high), (half, high), (0.0, high + rise)]
        .map(|(x, y)| (face + Vec3::new(x, y, 0.0), Vec2::new(x, y)));
    mesh.triangle(on, Vec3::Z, lime);
    let top = face.y + high + rise + 0.1;
    let long = back + rise / slope + 0.3;
    for side in [-1.0, 1.0] {
        let (low, foot) = (side * (half + 0.2), top - rise * (half + 0.2) / half);
        let (z0, z1) = (face.z + 0.22, face.z - long);
        let corners = [
            Vec3::new(face.x + low, foot, z0),
            Vec3::new(face.x, top, z0),
            Vec3::new(face.x, top, z1),
            Vec3::new(face.x + low, foot, z1),
        ];
        let out = Vec3::new(side * rise, half, 0.0).normalize();
        flat(mesh, corners, out, tiles);
        flat(mesh, corners.map(|at| at - 0.07 * Vec3::Y), -out, oak);
        let edge = [corners[0], corners[1]].map(|at| at - 0.05 * Vec3::Y);
        bar(mesh, edge[0], edge[1], 0.12, oak);
    }
}

/// What stands before it and beside it: a wall across the gap to the next
/// house, with its gate; barrels, logs, a bench.
fn yard(mesh: &mut MeshBuilder, plot: &Plot, (oak, what, where_): (Color, f32, f32)) {
    let half = 0.5 * plot.wide;
    let gap = plot.gap;
    if (1.0..7.0).contains(&gap) {
        let back = -0.9;
        let across = |from: f32, to: f32| {
            let [from, to] = [from, to].map(|x| plot.next * (half + x));
            (from.min(to), from.max(to))
        };
        let gate = 1.3;
        let long = gap - gate;
        for (from, to) in [(0.0, 0.62 * long), (0.62 * long + gate, gap + 0.3)] {
            let (x0, x1) = across(from, to);
            let (low, high) = (Vec3::new(x0, -FOOT, back - 0.45), Vec3::new(x1, 1.55, back));
            boxed(mesh, low, high, RUBBLE);
            let coping = Vec3::new(0.0, 0.0, 0.07);
            boxed(
                mesh,
                (low - coping).with_y(1.55),
                (high + coping).with_y(1.66),
                STONE,
            );
        }
        let x = plot.next * (half + 0.62 * long + 0.5 * gate);
        let at = Vec3::new(x, 0.75, back - 0.2);
        slab(
            mesh,
            Transform::from_translation(at),
            Vec3::new(gate, 1.5, 0.08),
            oak,
        );
    }
    let x = (where_ - 0.5) * 0.7 * plot.wide;
    if what < 0.34 {
        for (k, (dx, dz)) in [(0.0, 0.0), (0.78, 0.1), (0.36, 0.68)]
            .into_iter()
            .enumerate()
        {
            let foot = Transform::from_xyz(x + dx, -0.12, 0.5 + dz);
            let profile = [
                (0.27, 0.0),
                (0.35, 0.3),
                (0.36, 0.5),
                (0.28, 0.86),
                (0.0, 0.84),
            ];
            if k < 2 || where_ < 0.5 {
                drum(mesh, foot, &profile, 10, |_| WOODS[2]);
                for y in [0.2, 0.66] {
                    let hoop = [(0.355, y), (0.355, y + 0.06)];
                    drum(mesh, foot, &hoop, 10, |_| DARK);
                }
            }
        }
    } else if what < 0.6 {
        // The winter's wood, under the window.
        for row in 0..4 {
            for k in 0..9 - row {
                let at = Vec3::new(
                    x + 0.22 * (k as f32 + 0.5 * row as f32 - 4.0),
                    0.02 + 0.19 * row as f32,
                    0.42,
                );
                let on =
                    Transform::from_translation(at).with_rotation(Quat::from_rotation_x(FRAC_PI_2));
                let end = [(0.0, -0.36), (0.105, -0.36), (0.105, 0.36), (0.0, 0.36)];
                drum(mesh, on, &end, 7, |k| if k == 1 { WOODS[3] } else { HAY });
            }
        }
    } else if what < 0.8 {
        let seat = Vec3::new(x, 0.4, 0.45);
        slab(
            mesh,
            Transform::from_translation(seat),
            Vec3::new(1.7, 0.08, 0.38),
            oak,
        );
        for side in [-1.0, 1.0] {
            let leg = seat + Vec3::new(0.7 * side, -0.4, 0.0);
            slab(
                mesh,
                Transform::from_translation(leg),
                Vec3::new(0.09, 0.8, 0.34),
                oak,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::middle_earth::MiddleEarth;

    /// Every circuit's rows of houses, built.
    fn each(check: impl Fn(&Track, &Terrain, &[Plot])) {
        let mut checked = 0;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(land) = circuit.scenery.themes.get::<MiddleEarth>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            let plots: Vec<Plot> = (land.houses.iter())
                .flat_map(|row| plots(row, &track, &terrain, &[]))
                .collect();
            check(&track, &terrain, &plots);
            checked += 1;
        }
        assert!(checked > 0);
    }

    #[test]
    fn its_houses_stand_on_the_ground_clear_of_every_road() {
        each(|track, terrain, plots| {
            assert!(plots.len() > 24, "{}", plots.len());
            for plot in plots {
                for at in plot.corners() {
                    assert!(track.nearest(at).distance > track.wall() + 1.0, "{at}");
                    let foot = plot.at.translation.y - FOOT;
                    assert!(terrain.height(at) > foot + 0.3, "{at}: hanging");
                    // (No ground in at the windows.)
                    let sill = plot.at.translation.y + 1.2;
                    assert!(terrain.height(at) < sill, "{at}: buried");
                }
            }
        });
    }

    #[test]
    fn neighbours_do_not_stand_in_one_another() {
        each(|_, _, plots| {
            for (k, plot) in plots.iter().enumerate() {
                for other in &plots[k + 1..] {
                    let apart = plot.middle().distance(other.middle());
                    let least = 0.42 * (plot.wide + other.wide);
                    assert!(apart > least, "{}: {apart} < {least}", plot.middle());
                }
            }
        });
    }

    #[test]
    fn no_two_are_alike_and_none_is_dear() {
        each(|_, _, plots| {
            let mut sizes = std::collections::HashSet::new();
            for plot in plots {
                let mesh = house(plot).build();
                let triangles = mesh.indices().map_or(0, |i| i.len() / 3);
                assert!((900..9000).contains(&triangles), "{triangles}");
                sizes.insert(((plot.wide * 100.0) as i32, triangles));
            }
            assert!(2 * sizes.len() > plots.len());
        });
    }
}
