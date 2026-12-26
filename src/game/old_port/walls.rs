//! The walls of the old city on the bay: those the lap runs along the top
//! of, and those that only close it in; their towers, and the gates the road
//! goes through under them.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::kit::*;
use bevy::prelude::*;
use motorust_engine::geometry::{random01, smoothstep};
use motorust_engine::track::{Nearest, SURFACE_Y, Track};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Side, Span};
use motorust_engine::world::terrain::Terrain;

/// How thick the parapets are, and how high over the way along the top (m):
/// the one inside, no more than a kerb, for the city to be seen over it, and the one to the enemy's side, a plain thick wall; and
/// how high its merlons stand, where it has them.
const THICK: f32 = 0.8;
const INNER: f32 = 0.5;
const OUTER: f32 = 1.25;
const MERLON: f32 = 2.15;
/// A merlon and the gap after it (m), broad, for guns between them; and how
/// often there is a row of them, and how much of that it is long (m).
const MERLONS: (f32, f32) = (3.4, 1.0);
const ROWS: (f32, f32) = (128.0, 36.0);
/// How far apart the watchmen's boxes are (m), and where the first is.
const BOXES: (f32, f32) = (128.0, 78.0);
/// How high the parapet of a round tower is over its crown of corbels (m),
/// and how much higher it is on the side it was built to face.
const CROWN: f32 = 1.9;
const HIGHER: f32 = 1.5;
/// How much further out a wall stands for each metre down.
const BATTER: f32 = 0.07;
/// How far into the ground a wall goes (m).
const FOOTING: f32 = 3.0;
/// An opening for the road: how far past the road's own walls it is cut (m),
/// how high it is there, over the road, and how high its arch rises over
/// that, for each metre of its half.
const PAST: f32 = 1.4;
const SPRINGS: f32 = 5.6;
const RISES: f32 = 0.72;
/// Another road is under a wall, not beside it, this far under its top (m).
const UNDER: f32 = 9.0;
/// How far apart what is worked out along a wall is (m).
const STEP: f32 = 2.0;
/// How long each of its pieces is (m), to be left out where it isn't seen.
const PIECE: f32 = 64.0;

/// A place along the top of a wall: its middle, the way out to its left, and
/// how high the ways along its left and right edges are.
#[derive(Clone, Copy)]
struct Top {
    along: f32,
    middle: Vec2,
    left: Vec2,
    /// Half as wide as what lies between its parapets (m).
    half: f32,
    /// How high its edges are, the left one and the right one (m).
    high: [f32; 2],
}

impl Top {
    fn between(&self, other: &Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        Self {
            along: mix(self.along, other.along),
            middle: self.middle.lerp(other.middle, share),
            left: self.left.lerp(other.left, share).normalize_or(self.left),
            half: mix(self.half, other.half),
            high: [0, 1].map(|k| mix(self.high[k], other.high[k])),
        }
    }

    /// `lateral` metres to the left of its middle.
    fn at(&self, lateral: f32) -> Vec2 {
        self.middle + self.left * lateral
    }

    /// How high its top is there.
    fn high_at(&self, lateral: f32) -> f32 {
        let share = (0.5 + 0.5 * lateral / self.half).clamp(0.0, 1.0);
        self.high[1] + (self.high[0] - self.high[1]) * share
    }

    fn point(&self, lateral: f32, up: f32) -> Vec3 {
        let at = self.at(lateral);
        Vec3::new(at.x, self.high_at(lateral) + up, at.y)
    }
}

/// Where the road goes under a wall: the road there, half as wide as the
/// opening, how high the road is, and which way it runs.
struct Opening {
    road: Vec2,
    way: Vec2,
    high: f32,
    half: f32,
}

impl Opening {
    /// How high the opening is at `point`, or nothing out of it.
    fn over(&self, point: Vec2) -> Option<f32> {
        let out = (point - self.road).perp_dot(self.way).abs();
        let ahead = (point - self.road).dot(self.way).abs();
        (out < self.half && ahead < 40.0).then(|| {
            let share = (1.0 - (out / self.half).powi(2)).sqrt();
            self.high + SPRINGS + RISES * self.half * share
        })
    }
}

/// A wall, as it is built: its line, whether each side of it (the left one,
/// the right one) has merlons, and what goes under it.
pub struct Wall<'a> {
    line: Vec<Top>,
    merlons: [bool; 2],
    openings: Vec<Opening>,
    terrain: &'a Terrain,
    /// Its ends are left open where the road comes onto it.
    ridden: bool,
}

impl<'a> Wall<'a> {
    /// The wall whose top the lap runs along over `span`, `sea` the side the
    /// merlons are on.
    pub fn ridden(track: &'a Track, terrain: &'a Terrain, span: Span, sea: Side) -> Self {
        let lap = track.lap_length();
        let steps = (span.length(lap) / track.step_length()).round() as usize;
        let from = track.index_at(span.from);
        let line = (0..=steps)
            .map(|k| {
                let index = (from + k) % track.sample_count();
                let half = track.wall_at(index);
                let [left, right] = [half, -half].map(|out| track.surface_point(index, out));
                Top {
                    along: k as f32 * track.step_length(),
                    middle: track.offset_point(index, 0.0),
                    left: (left - right).xz().normalize_or(Vec2::X),
                    half,
                    high: [left.y, right.y],
                }
            })
            .collect();
        let merlons = [sea == Side::Left, sea == Side::Right];
        Self::new(track, terrain, line, merlons, true)
    }

    /// A wall nobody rides, through `points`, its top `high`, `wide` metres
    /// between its parapets.
    pub fn plain(
        track: &'a Track,
        terrain: &'a Terrain,
        points: &[Vec2],
        (wide, high): (f32, f32),
        sea: Side,
    ) -> Self {
        let mut line = Vec::new();
        let mut along = 0.0;
        for (k, ends) in points.windows(2).enumerate() {
            let way = (ends[1] - ends[0]).normalize_or(Vec2::X);
            let long = ends[0].distance(ends[1]);
            let steps = (long / STEP).ceil() as usize;
            for step in (k.min(1))..=steps {
                line.push(Top {
                    along: along + long * step as f32 / steps as f32,
                    middle: ends[0].lerp(ends[1], step as f32 / steps as f32),
                    // (On a map with z down, to the left of its way.)
                    left: Vec2::new(way.y, -way.x),
                    half: wide / 2.0,
                    high: [high; 2],
                });
            }
            along += long;
        }
        let merlons = [sea == Side::Left, sea == Side::Right];
        Self::new(track, terrain, line, merlons, false)
    }

    fn new(
        track: &'a Track,
        terrain: &'a Terrain,
        mut line: Vec<Top>,
        merlons: [bool; 2],
        ridden: bool,
    ) -> Self {
        // The stretches of the lap that go under it, one opening to each.
        let mut openings: Vec<Opening> = Vec::new();
        for top in &line {
            let high = top.high[0].min(top.high[1]);
            let under = |here: &Nearest| track.height_beside(here) < high - UNDER;
            let Some(road) = track.nearest_of(top.middle, under) else {
                continue;
            };
            if road.distance > 3.0
                || openings
                    .iter()
                    .any(|near| near.road.distance(top.middle) < 60.0)
            {
                continue;
            }
            let ahead = track.offset_point((road.index + 2) % track.sample_count(), 0.0);
            let behind = track.offset_point(
                (road.index + track.sample_count() - 2) % track.sample_count(),
                0.0,
            );
            openings.push(Opening {
                road: track.offset_point(road.index, 0.0),
                way: (ahead - behind).normalize_or(Vec2::X),
                high: track.surface_point(road.index, 0.0).y,
                half: track.wall_at(road.index) + PAST,
            });
        }
        // Finer where it is open, with a place at each end of the opening.
        let mut fine = Vec::with_capacity(line.len());
        for pair in line.windows(2) {
            fine.push(pair[0]);
            let near = |opening: &Opening| {
                opening.road.distance(pair[0].middle) < opening.half + 3.0 * STEP + pair[0].half
            };
            if openings.iter().any(near) {
                let parts = 8;
                fine.extend((1..parts).map(|k| pair[0].between(&pair[1], k as f32 / parts as f32)));
            }
        }
        fine.extend(line.pop());
        Self {
            line: fine,
            merlons,
            openings,
            terrain,
            ridden,
        }
    }

    /// How low its body goes at `point`, in an opening or in the ground, and
    /// whether that is an opening.
    fn foot(&self, point: Vec2) -> (f32, bool) {
        let open = (self.openings.iter()).filter_map(|opening| opening.over(point));
        match open.reduce(f32::max) {
            Some(high) => (high, true),
            None => (self.terrain.height(point) - FOOTING, false),
        }
    }

    /// Its pieces, each with where it is.
    pub fn built(&self) -> Vec<MeshBuilder> {
        let mut pieces: Vec<MeshBuilder> = Vec::new();
        for pair in self.line.windows(2) {
            let piece = (pair[0].along / PIECE) as usize;
            if pieces.len() <= piece {
                pieces.resize_with(piece + 1, MeshBuilder::default);
            }
            let mesh = &mut pieces[piece];
            self.way(mesh, &pair[0], &pair[1]);
            for side in [1.0, -1.0] {
                self.side(mesh, &pair[0], &pair[1], side);
            }
            self.soffit(mesh, &pair[0], &pair[1]);
        }
        let long = self.line.last().map_or(0.0, |top| top.along);
        for (k, side) in [1.0, -1.0].into_iter().enumerate() {
            if self.merlons[k] {
                let every = MERLONS.0 + MERLONS.1;
                for n in 0..(long / every) as usize {
                    let from = n as f32 * every + 0.4;
                    if from % ROWS.0 > ROWS.1 {
                        continue;
                    }
                    let piece = (from / PIECE) as usize;
                    self.merlon(&mut pieces[piece], from, side);
                }
                for n in 0..=(long / BOXES.0) as usize {
                    let along = BOXES.1 + n as f32 * BOXES.0;
                    if along < long - 10.0 {
                        let top = self.top(along);
                        let at = top.point(side * (top.half + THICK + 0.35), 0.0);
                        watch_box(&mut pieces[(along / PIECE) as usize], at);
                    }
                }
            }
        }
        if !self.ridden
            && let (Some(first), Some(last)) = (self.line.first(), self.line.last())
        {
            for (top, way) in [(first, -1.0), (last, 1.0)] {
                let out = top.left.perp() * -way;
                let foot = self.foot(top.middle).0;
                let half = top.half + THICK;
                let corners =
                    [(-half, 0.0), (half, 0.0), (half, 1.0), (-half, 1.0)].map(|(x, up)| {
                        let at = top.point(x, OUTER);
                        if up > 0.0 { at } else { at.with_y(foot) }
                    });
                flat(&mut pieces[0], corners, Vec3::new(out.x, 0.0, out.y), WALL);
            }
        }
        pieces
    }

    /// The place `along` it.
    fn top(&self, along: f32) -> Top {
        let k = self.line.partition_point(|top| top.along <= along);
        let k = k.clamp(1, self.line.len() - 1);
        let (a, b) = (&self.line[k - 1], &self.line[k]);
        let long = (b.along - a.along).max(1e-3);
        a.between(b, ((along - a.along) / long).clamp(0.0, 1.0))
    }

    /// The street along its top: slabs of stone, a white line either side of
    /// what is ridden.
    fn way(&self, mesh: &mut MeshBuilder, a: &Top, b: &Top) {
        const STRIPS: usize = 4;
        let up = if self.ridden { SURFACE_Y } else { 0.0 };
        let on = |top: &Top, share: f32| {
            let lateral = (2.0 * share - 1.0) * (top.half + 0.02);
            (top.point(lateral, up), Vec2::new(top.along, lateral))
        };
        for strip in 0..STRIPS {
            let [low, high] = [strip, strip + 1].map(|k| k as f32 / STRIPS as f32);
            let corners = [on(a, low), on(b, low), on(b, high), on(a, high)];
            mesh.quad(corners, Vec3::Y, WALKWAY);
        }
        if !self.ridden {
            return;
        }
        for side in [1.0, -1.0] {
            let on = |top: &Top, wide: f32| {
                let lateral = side * (top.half - 1.5 + wide);
                (top.point(lateral, up + 0.012), Vec2::new(top.along, wide))
            };
            mesh.quad(
                [on(a, 0.0), on(b, 0.0), on(b, 0.18), on(a, 0.18)],
                Vec3::Y,
                LINE,
            );
        }
    }

    /// Its parapet and its body on one side.
    fn side(&self, mesh: &mut MeshBuilder, a: &Top, b: &Top, side: f32) {
        let sea = self.merlons[if side > 0.0 { 0 } else { 1 }];
        let high = if sea { OUTER } else { INNER };
        let out = (a.left + b.left).normalize_or(a.left) * side;
        let out = Vec3::new(out.x, 0.0, out.y);
        let ends = [a, b];
        let line = |out: f32, up: f32| {
            ends.map(|top| {
                (
                    top.point(side * (top.half + out), up),
                    Vec2::new(top.along, top.high_at(side * top.half) + up),
                )
            })
        };
        let mut band = |low: [(Vec3, Vec2); 2], high: [(Vec3, Vec2); 2], facing: Vec3, color| {
            mesh.quad([low[0], low[1], high[1], high[0]], facing, color);
        };
        let across =
            |line: [(Vec3, Vec2); 2], by: f32| line.map(|(at, on)| (at, on + Vec2::Y * by));
        // The parapet: inside, over, and, down to the course that goes round
        // under it, outside.
        band(line(0.0, -0.1), line(0.0, high), -out, WALL);
        band(
            line(-0.05, high),
            across(line(THICK + 0.05, high - 0.12), THICK + 0.1),
            Vec3::Y,
            CAPPED,
        );
        band(line(THICK, -0.3), line(THICK, high - 0.12), out, WALL);
        band(
            line(THICK + 0.2, -0.62),
            line(THICK + 0.2, -0.3),
            out,
            FRAME,
        );
        band(
            line(THICK, -0.3),
            across(line(THICK + 0.2, -0.3), 0.2),
            Vec3::Y,
            FRAME,
        );
        band(
            line(THICK, -0.62),
            across(line(THICK + 0.2, -0.62), 0.2),
            Vec3::NEG_Y,
            SHADED,
        );
        // The body, leaning out down to the ground or to an opening's arch.
        let head = line(THICK, -0.62);
        let foot = ends.map(|top| self.outer_foot(top, side));
        mesh.quad(
            [foot[0], foot[1], head[1], head[0]],
            out + 0.05 * Vec3::Y,
            WALL,
        );
        // A ring of dressed stone round the arch.
        if ends.iter().all(|top| self.foot(top.at(0.0)).1) {
            let on = |k: usize, up: f32| foot[k].0 + out * 0.08 + Vec3::Y * up;
            let ring = [on(0, 0.0), on(1, 0.0), on(1, 0.9), on(0, 0.9)];
            flat(mesh, ring, out, FRAME);
        }
    }

    /// The foot of its body on one side, at `top`: how low it goes there, out
    /// as far as it leans, and what of its stones that is.
    fn outer_foot(&self, top: &Top, side: f32) -> (Vec3, Vec2) {
        let edge = side * (top.half + THICK);
        let head = top.high_at(edge) - 0.62;
        let (low, open) = self.foot(top.at(if self.foot(top.middle).1 { 0.0 } else { edge }));
        let low = low.min(head - 0.05);
        let lean = if open { 0.0 } else { BATTER * (head - low) };
        // (Near an opening it stands as straight as the arch does.)
        let near = (self.openings.iter())
            .map(|opening| {
                let off = (top.middle - opening.road).perp_dot(opening.way).abs();
                smoothstep(opening.half, opening.half + 12.0, off)
            })
            .fold(1.0, f32::min);
        let at = top.at(edge + side * lean * near);
        (Vec3::new(at.x, low, at.y), Vec2::new(top.along, low))
    }

    /// What is seen of an opening from under it.
    fn soffit(&self, mesh: &mut MeshBuilder, a: &Top, b: &Top) {
        let feet = [a, b].map(|top| self.foot(top.middle));
        if feet[0].1 && feet[1].1 {
            let across = |top: &Top, low: f32, side: f32| {
                let at = top.at(side * (top.half + THICK));
                (
                    Vec3::new(at.x, low, at.y),
                    Vec2::new(side * top.half, top.along),
                )
            };
            let corners = [
                across(a, feet[0].0, -1.0),
                across(b, feet[1].0, -1.0),
                across(b, feet[1].0, 1.0),
                across(a, feet[0].0, 1.0),
            ];
            mesh.quad(corners, Vec3::NEG_Y, WALL);
        } else if feet[0].1 != feet[1].1 {
            // Its side.
            let (open, shut, high) = if feet[0].1 {
                (a, b, feet[0].0)
            } else {
                (b, a, feet[1].0)
            };
            let way = (open.middle - shut.middle).normalize_or(Vec2::X);
            let low = self.terrain.height(open.middle) - FOOTING;
            let corners = [(-1.0, low), (1.0, low), (1.0, high), (-1.0, high)].map(|(side, up)| {
                let at = shut.at(side * (shut.half + THICK));
                Vec3::new(at.x, up, at.y)
            });
            flat(mesh, corners, Vec3::new(way.x, 0.0, way.y), WALL);
            // From the top of it to where the arch begins.
            let ledge = [(shut, -1.0), (open, -1.0), (open, 1.0), (shut, 1.0)].map(
                |(top, side): (&Top, f32)| {
                    let at = top.at(side * (top.half + THICK));
                    Vec3::new(at.x, high, at.y)
                },
            );
            flat(mesh, ledge, Vec3::NEG_Y, WALL);
        }
    }

    /// A merlon from `from` along it, on one side.
    fn merlon(&self, mesh: &mut MeshBuilder, from: f32, side: f32) {
        let ends = [self.top(from), self.top(from + MERLONS.0)];
        let on = |k: usize, out: f32, up: f32| ends[k].point(side * (ends[k].half + out), up);
        let out = ends[0].left * side;
        let out = Vec3::new(out.x, 0.0, out.y);
        let way = (on(1, 0.0, 0.0) - on(0, 0.0, 0.0)).normalize_or(Vec3::X);
        for (across, facing) in [(0.0, -out), (THICK, out)] {
            let corners = [
                on(0, across, OUTER),
                on(1, across, OUTER),
                on(1, across, MERLON),
                on(0, across, MERLON),
            ];
            flat(mesh, corners, facing, WALL);
            // Its loophole.
            let middle = corners.iter().sum::<Vec3>() / 4.0 + facing * 0.02;
            let hole = [(-0.09, -0.3), (0.09, -0.3), (0.09, 0.3), (-0.09, 0.3)]
                .map(|(a, up)| middle + way * a + Vec3::Y * up);
            flat(mesh, hole, facing, SHADED);
        }
        for (k, facing) in [(0, -way), (1, way)] {
            let corners = [
                on(k, 0.0, OUTER),
                on(k, THICK, OUTER),
                on(k, THICK, MERLON),
                on(k, 0.0, MERLON),
            ];
            flat(mesh, corners, facing, WALL);
        }
        let cap = [
            on(0, -0.06, MERLON),
            on(1, -0.06, MERLON),
            on(1, THICK + 0.06, MERLON),
            on(0, THICK + 0.06, MERLON),
        ];
        flat(mesh, cap, Vec3::Y, CAPPED);
    }
}

/// A watchman's box on the edge of a wall, whose way along the top is at the
/// height of `at`: round, on a stone that comes out of the wall to a point,
/// slits to look through, under a little dome.
fn watch_box(mesh: &mut MeshBuilder, at: Vec3) {
    let profile = [
        (0.0, -2.6),
        (0.5, -1.7),
        (0.95, -0.9),
        (1.15, -0.6),
        (1.15, -0.4),
        (1.02, -0.4),
        (1.02, 2.5),
        (1.2, 2.55),
        (1.2, 2.72),
        (1.02, 3.05),
        (0.62, 3.5),
        (0.2, 3.72),
        (0.12, 3.8),
        (0.2, 4.0),
        (0.0, 4.2),
    ];
    let here = Transform::from_translation(at);
    drum(mesh, here, &profile, 14, |k| match k {
        5 => WALL,
        8..=10 => CAPPED,
        _ => FRAME,
    });
    for k in 0..6 {
        let turned = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(TAU * k as f32 / 6.0));
        let hole = turned * Transform::from_xyz(0.0, 1.75, 1.0);
        slab(mesh, hole, Vec3::new(0.24, 0.7, 0.1), SHADED);
    }
}

/// The rocks along the foot of a wall that stands in the sea, on the side
/// `side` of the lap over `span`: pale, broken, in groups, some out in the
/// water.
pub fn rocks(track: &Track, terrain: &Terrain, span: Span, side: f32) -> Vec<MeshBuilder> {
    const EVERY: f32 = 7.0;
    let long = span.length(track.lap_length());
    let mut pieces: Vec<MeshBuilder> = Vec::new();
    for k in 0..(long / EVERY) as u32 {
        let random = |n: u32| random01(k * 37 + n);
        let along = (k as f32 + 0.8 * random(0)) * EVERY;
        let index = track.index_at((span.from + along) % track.lap_length());
        // (Out past how far the wall leans.)
        let past = 3.6 + 15.0 * random(1) * random(2);
        let at = track.offset_point(index, side * (track.wall_at(index) + THICK + past));
        let sea = terrain.water_level(at);
        let ground = terrain.height(at);
        if ground > sea + 2.6 || ground < sea - 5.0 || track.nearest(at).distance < 12.0 {
            continue;
        }
        let piece = (along / (2.0 * PIECE)) as usize;
        if pieces.len() <= piece {
            pieces.resize_with(piece + 1, MeshBuilder::default);
        }
        let wide = 1.3 + 2.6 * random(3) * random(4) + 0.6 * random(5);
        let foot = Vec3::new(at.x, ground.max(sea - 1.2) + 0.1 * wide, at.y);
        rock(&mut pieces[piece], foot, wide, k);
    }
    pieces
}

/// A broken rock about `at`, some `wide` metres each way.
fn rock(mesh: &mut MeshBuilder, at: Vec3, wide: f32, seed: u32) {
    const AROUND: usize = 9;
    const RINGS: usize = 5;
    let random = |n: usize| random01(seed.wrapping_mul(173) + n as u32);
    let tall = wide * (0.55 + 0.7 * random(0));
    let turn = TAU * random(1);
    let lean = Vec2::from_angle(turn) * 0.35 * wide;
    let on = |ring: usize, k: usize| {
        let up = ring as f32 / RINGS as f32;
        let k = k % AROUND;
        let out = match ring {
            RINGS => 0.0,
            _ => (1.0 - up.powi(2)).sqrt() * (0.62 + 0.62 * random(10 + ring * AROUND + k)),
        };
        let way = Vec2::from_angle(turn + TAU * k as f32 / AROUND as f32) * out;
        let step = 0.16 * (random(90 + ring * AROUND + k) - 0.5);
        let up = -0.7 + 1.7 * (up + if ring < RINGS { step } else { 0.0 });
        at + Vec3::new(
            way.x * wide * 1.25 + lean.x * up,
            up * tall,
            way.y * wide * 0.85 + lean.y * up,
        )
    };
    for ring in 0..RINGS {
        for k in 0..AROUND {
            let [a, b, c, d] = [
                on(ring, k),
                on(ring, k + 1),
                on(ring + 1, k + 1),
                on(ring + 1, k),
            ];
            for [a, b, c] in [[a, b, c], [a, c, d]] {
                let mut facing = (b - a).cross(c - a).normalize_or_zero();
                if facing.dot((a + b + c) / 3.0 - at) < 0.0 {
                    facing = -facing;
                }
                if facing != Vec3::ZERO {
                    let laid = |p: Vec3| (p, Vec2::new(p.x + p.z, p.y));
                    mesh.triangle([laid(a), laid(b), laid(c)], facing, ROCK);
                }
            }
        }
    }
}

/// A round tower about `foot`, `out` metres out, its top `high`, down to
/// `low`: leaning in, a crown of corbels under its parapet, its merlons.
pub fn round_tower(mesh: &mut MeshBuilder, middle: Vec2, out: f32, low: f32, high: f32) {
    let at = Transform::from_xyz(middle.x, 0.0, middle.y);
    let sides = ((TAU * out / 1.5) as usize).clamp(14, 40);
    let wide = out + 0.55;
    let body = [(out + BATTER * (high - low), low), (out, high - 2.3)];
    drum(mesh, at, &body, sides, |_| WALL);
    let crown = [
        (out, high - 2.3),
        (out, high - 0.9),
        (wide, high - 0.75),
        (wide, high + CROWN),
        (wide - THICK, high + CROWN + 0.1),
        (wide - THICK, high),
        (0.0, high + 0.02),
    ];
    drum(mesh, at, &crown, sides, |k| match k {
        0 | 1 => SHADED,
        3 => CAPPED,
        5 => WALKWAY,
        _ => WALL,
    });
    // The corbels, close together, each two stones, one over the other.
    let corbels = (TAU * wide / 0.85).round() as usize;
    for k in 0..corbels {
        let turned = Transform::from_translation(at.translation)
            .with_rotation(Quat::from_rotation_y(TAU * k as f32 / corbels as f32));
        for (up, deep, tall) in [(-1.12, 0.55, 0.62), (-1.7, 0.3, 0.62)] {
            let middle = turned * Transform::from_xyz(0.0, high + up, out + deep / 2.0 - 0.05);
            slab(mesh, middle, Vec3::new(0.4, tall, deep + 0.1), FRAME);
        }
    }
    // Its parapet stands higher to one side, and there are gaps in it.
    let step = TAU / sides as f32;
    let blocks = sides * 5 / 9;
    let long = 2.0 * wide * (step / 2.0).tan() + 0.04;
    for k in 0..blocks {
        let turned = Transform::from_translation(at.translation)
            .with_rotation(Quat::from_rotation_y(step * (k as f32 + 0.5)));
        let middle = Transform::from_xyz(0.0, high + CROWN + HIGHER / 2.0, wide - THICK / 2.0);
        slab(mesh, turned * middle, Vec3::new(long, HIGHER, THICK), WALL);
    }
    for k in 0..6 {
        let turned = Transform::from_translation(at.translation)
            .with_rotation(Quat::from_rotation_y(TAU * (k as f32 + 0.3) / 6.0));
        let gap = turned * Transform::from_xyz(0.0, high + 1.15, wide);
        slab(mesh, gap, Vec3::new(0.7, 0.8, 0.12), SHADED);
    }
    // Loopholes, in two rows.
    for (row, up) in [0.35, 0.68].into_iter().enumerate() {
        for k in 0..7 {
            let turn = TAU * (k as f32 + 0.5 * row as f32) / 7.0;
            let level = low + (high - low) * up;
            let far = out + BATTER * (high - level) + 0.02;
            let turned = Transform::from_translation(at.translation)
                .with_rotation(Quat::from_rotation_y(turn));
            let hole = turned * Transform::from_xyz(0.0, level, far);
            slab(mesh, hole, Vec3::new(0.3, 1.2, 0.1), SHADED);
        }
    }
}

/// A square tower, `half` metres each way out, turned `heading`: as the
/// round one, plainer.
pub fn square_tower(
    mesh: &mut MeshBuilder,
    middle: Vec2,
    heading: f32,
    half: Vec2,
    low: f32,
    high: f32,
) {
    let at =
        Transform::from_xyz(middle.x, 0.0, middle.y).with_rotation(Quat::from_rotation_y(heading));
    let lean = 0.6 * BATTER * (high - low);
    for turn in 0..4 {
        let turned = Quat::from_rotation_y(FRAC_PI_2 * turn as f32);
        let (wide, deep) = if turn % 2 == 0 {
            (half.x, half.y)
        } else {
            (half.y, half.x)
        };
        let on = |x: f32, y: f32, z: f32| at.transform_point(turned * Vec3::new(x, y, z));
        let out = at.rotation * turned * Vec3::Z;
        let face = [
            on(-wide - lean, low, deep + lean),
            on(wide + lean, low, deep + lean),
            on(wide, high, deep),
            on(-wide, high, deep),
        ];
        flat(mesh, face, out, WALL);
        let parapet = [
            on(-wide, high, deep),
            on(wide, high, deep),
            on(wide, high + OUTER, deep),
            on(-wide, high + OUTER, deep),
        ];
        flat(mesh, parapet, out, WALL);
        let inside = [
            on(-wide, high, deep - THICK),
            on(wide, high, deep - THICK),
            on(wide, high + OUTER, deep - THICK),
            on(-wide, high + OUTER, deep - THICK),
        ];
        flat(mesh, inside, -out, WALL);
        let top = [
            on(-wide, high + OUTER, deep - THICK),
            on(wide, high + OUTER, deep - THICK),
            on(wide, high + OUTER, deep),
            on(-wide, high + OUTER, deep),
        ];
        flat(mesh, top, Vec3::Y, CAPPED);
        // The course under it, and a gap for a gun.
        for (up, size) in [
            (-0.2, Vec3::new(2.0 * wide + 0.3, 0.28, 0.3)),
            (0.75, Vec3::new(0.8, 0.8, 0.12)),
        ] {
            let middle = Transform::from_translation(on(0.0, high + up, deep))
                .with_rotation(at.rotation * turned);
            slab(mesh, middle, size, if up < 0.0 { FRAME } else { SHADED });
        }
        for x in [-0.4, 0.4] {
            let hole =
                Transform::from_translation(on(x * wide, high - 3.2, deep + 0.6 * BATTER * 3.2))
                    .with_rotation(at.rotation * turned);
            slab(mesh, hole, Vec3::new(0.3, 1.2, 0.12), SHADED);
        }
    }
    let floor = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, z)| at.transform_point(Vec3::new(x * half.x, high, z * half.y)));
    flat(mesh, floor, Vec3::Y, WALKWAY);
}

/// The great keep at the corner of the walls: a drum on a drum, the crown of
/// the upper one standing out on its corbels.
pub fn keep(mesh: &mut MeshBuilder, middle: Vec2, low: f32, high: f32) {
    round_tower(mesh, middle, 13.5, low, high - 11.0);
    round_tower(mesh, middle, 8.0, high - 12.0, high);
    let staff = Vec3::new(middle.x, high, middle.y);
    flag(mesh, staff, 9.0, 0.4, RED);
}

/// A flag on its staff.
pub fn flag(mesh: &mut MeshBuilder, foot: Vec3, tall: f32, turn: f32, cloth: Color) {
    bar(mesh, foot, foot + Vec3::Y * tall, 0.14, FRAME);
    const PARTS: usize = 6;
    let way = Vec3::new(turn.cos(), 0.0, turn.sin());
    let side = Vec3::Y.cross(way);
    let on = |k: usize, up: f32| {
        let share = k as f32 / PARTS as f32;
        let wave = side * 0.35 * share * (PI * 2.2 * share).sin();
        foot + way * (3.4 * share) + wave + Vec3::Y * (tall - 0.2 - up - 0.3 * share)
    };
    for k in 0..PARTS {
        let cloth_ = [on(k, 2.1), on(k + 1, 2.1), on(k + 1, 0.0), on(k, 0.0)];
        flat(mesh, cloth_, side, cloth);
        flat(mesh, cloth_, -side, cloth);
    }
}
