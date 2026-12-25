//! What stands round Atlantis ([`Atlantis`]), the hover bikes' circuit down a
//! whirlpool to a drowned city and back out of the sea: the great bubbles of
//! air the track goes through and those the city lives in, their glass held
//! in ribs of gold; its towers, grown as shells do, lit from within; the
//! arches, the pearls of light and the columns of its roads; coral and kelp;
//! the shafts of light down from the surface; and the shoals that go round.
//!
//! All of it is made here, in code, until its models come
//! (`docs/atlantis-props.md`). The sea's surface, its whirlpool, the haze of
//! the water and its floor are the engine's (`motorust_engine::world::deep`).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"atlantis": (...)`.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::shapes::{ball, tube, turned};
use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::deep::Surface;
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Row, Scenery, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

/// A city under the sea, round a circuit.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Atlantis {
    /// The platforms of its harbour.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub quays: &'static [Quay],
    /// The bubbles of air the track goes through.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub bubbles: &'static [Bubble],
    /// Those the city lives in.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub domes: &'static [Dome],
    /// Its towers, out in the water.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub towers: &'static [Grown],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub corals: &'static [Grown],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub kelp: &'static [Grown],
    /// Arches over the track, one every so many metres.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub arches: &'static [Along],
    /// Pearls of light along both its edges.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pearls: &'static [Along],
    /// Columns under it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub columns: &'static [Along],
    /// Shafts of light, down from the surface, either side of it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub shafts: &'static [Along],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub shoals: &'static [Shoal],
}

/// A round platform of its harbour, `height` metres up, on the terrace of
/// land just under it.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quay {
    pub center: Vec2,
    pub radius: f32,
    pub height: f32,
}

/// A bubble of air `radius` metres round, its middle over the track `along`
/// the lap.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bubble {
    pub along: f32,
    pub radius: f32,
}

/// A dome on the sea's floor, its middle `lateral` metres to the left of the
/// track, with so many towers in it.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dome {
    pub along: f32,
    pub lateral: f32,
    pub radius: f32,
    pub towers: u32,
}

/// Things in a row, no two alike, so big (their height, m) and up to `wander`
/// metres farther out than it says.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grown {
    pub row: Row,
    pub size: (f32, f32),
    #[serde(default)]
    pub wander: f32,
}

/// Something every so many metres of a stretch of the track.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Along {
    pub span: Span,
    pub every: f32,
}

/// So many fish going round `at` (x, height, z), `round` metres from it, once
/// `every` so many seconds (the other way round, if negative).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shoal {
    pub at: Vec3,
    pub round: f32,
    pub every: f32,
    pub fish: u32,
}

const PEARL: Color = Color::srgb(0.86, 0.85, 0.8);
const SHELL: [Color; 4] = [
    Color::srgb(0.84, 0.82, 0.76),
    Color::srgb(0.74, 0.82, 0.82),
    Color::srgb(0.82, 0.74, 0.73),
    Color::srgb(0.62, 0.74, 0.77),
];
const GOLD: Color = Color::srgb(0.8, 0.6, 0.27);
const CORALS: [Color; 5] = [
    Color::srgb(0.75, 0.36, 0.36),
    Color::srgb(0.8, 0.52, 0.3),
    Color::srgb(0.55, 0.38, 0.6),
    Color::srgb(0.78, 0.68, 0.42),
    Color::srgb(0.7, 0.45, 0.55),
];
const WEED: [Color; 2] = [Color::srgb(0.2, 0.36, 0.2), Color::srgb(0.36, 0.44, 0.2)];
const FISH: [Color; 3] = [
    Color::srgb(0.75, 0.82, 0.86),
    Color::srgb(0.9, 0.7, 0.32),
    Color::srgb(0.45, 0.65, 0.82),
];
/// The light in its windows and its pearls, and the glass and the shafts of
/// light, as much as each adds to what is behind (linear).
const WARM: Color = Color::srgb(1.0, 0.77, 0.42);
const COOL: Color = Color::srgb(0.6, 0.95, 0.95);
const GLASS: Color = Color::linear_rgb(0.02, 0.07, 0.075);
const RIM: Color = Color::linear_rgb(0.05, 0.13, 0.14);
const SHAFT: Color = Color::linear_rgb(0.05, 0.12, 0.12);

/// How far past the track's walls a bubble's door is (m), how high its middle
/// is over the track, and how thick its ribs are.
const DOOR: f32 = 5.6;
const DOOR_UP: f32 = 2.0;
const RIB: f32 = 0.55;
/// How many ribs a bubble has round it, and a dome from its foot to its top.
const RIBS: usize = 12;
const DOME_RIBS: usize = 10;
/// A tower's outline, from its foot up: how far out, as a share of its
/// height, and how high.
const TOWER: [(f32, f32); 12] = [
    (0.17, 0.0),
    (0.1, 0.05),
    (0.085, 0.2),
    (0.15, 0.31),
    (0.2, 0.37),
    (0.21, 0.42),
    (0.18, 0.5),
    (0.11, 0.57),
    (0.125, 0.64),
    (0.1, 0.72),
    (0.045, 0.8),
    (0.0, 1.0),
];
/// Which of its stretches are bands of gold, and which are lit.
const BANDS: [usize; 2] = [4, 7];
const LIT: [usize; 2] = [5, 8];
/// How far past the walls an arch's feet are, how high it is, and how thick
/// its foot (m).
const ARCH: (f32, f32, f32) = (4.2, 19.0, 1.1);
/// How far past the walls a pearl stands, how high, and how big it is (m).
const PEARL_AT: (f32, f32, f32) = (0.9, 2.6, 0.42);
/// How far under the track its columns' tops are, and how wide they are (m).
const COLUMN: (f32, f32) = (1.4, 2.3);
/// How big a piece of the sea's floor is drawn as one (m).
const PLOT: f32 = 260.0;

/// What is built on one plot: what is solid, what glows warm and cool, what
/// is only seen for its light, and what sways, thin, seen from both sides.
#[derive(Default)]
struct Plot {
    solid: MeshBuilder,
    warm: MeshBuilder,
    cool: MeshBuilder,
    sheer: MeshBuilder,
    leafy: MeshBuilder,
}

/// All that is built, plot by plot, and the ground it takes.
struct Yard<'a> {
    track: &'a Track,
    terrain: &'a Terrain,
    /// The sea's surface, down its whirlpool too.
    sea: Surface,
    surface: f32,
    plots: HashMap<(i32, i32), Plot>,
    taken: Vec<Footprint>,
}

impl Yard<'_> {
    fn plot(&mut self, at: Vec3) -> &mut Plot {
        let key = (at.xz() / PLOT).round();
        self.plots.entry((key.x as i32, key.y as i32)).or_default()
    }

    /// The foot of what stands `lateral` metres to the left of the track.
    fn foot(&self, along: f32, lateral: f32) -> Vec3 {
        let point = (self.track).offset_point(self.track.index_at(along), lateral);
        self.on_the_floor(point)
    }

    fn on_the_floor(&self, point: Vec2) -> Vec3 {
        point.extend(self.terrain.height(point)).xzy()
    }

    /// Whether nothing `wide` metres round `point` is in any road's way.
    fn clear(&self, point: Vec2, wide: f32) -> bool {
        self.track.nearest(point).distance > self.track.wall() + wide + 1.0
    }

    /// Which way the track goes at point `index`, on the flat.
    fn ahead(&self, index: usize) -> Vec3 {
        let next = (index + 1) % self.track.sample_count();
        let way = self.track.offset_point(next, 0.0) - self.track.offset_point(index, 0.0);
        Vec3::new(way.x, 0.0, way.y).normalize_or(Vec3::X)
    }

    /// The points of the lap at every so many metres of a stretch.
    fn each(&self, along: &Along) -> Vec<usize> {
        let count = (along.span.length(self.track.lap_length()) / along.every) as usize;
        (0..count)
            .map(|k| (self.track).index_at(along.span.from + (k as f32 + 0.5) * along.every))
            .collect()
    }

    /// How deep the water is over `at` (m).
    fn depth(&self, at: Vec3) -> f32 {
        self.sea.height(self.track, at.xz()) - at.y
    }

    /// A platform of the harbour: its wall, banded with gold, lit under its
    /// edge, and its floor of pearl in rings.
    fn quay(&mut self, quay: &Quay) {
        const SIDES: usize = 48;
        let (foot, radius, top) = (quay.center.extend(0.0).xzy(), quay.radius, quay.height);
        let plot = self.plot(foot);
        let wall = [
            (radius + 5.0, top - 34.0),
            (radius + 0.5, top - 9.0),
            (radius, top - 2.6),
        ];
        turned(&mut plot.solid, foot, &wall, SIDES, |_| SHELL[1]);
        let edge = [
            (radius, top - 2.6),
            (radius + 0.9, top - 2.2),
            (radius + 0.9, top - 0.5),
            (radius + 0.4, top),
        ];
        turned(&mut plot.solid, foot, &edge, SIDES, |_| GOLD);
        let under = [(radius + 0.25, top - 3.0), (radius + 0.25, top - 2.6)];
        turned(&mut plot.warm, foot, &under, SIDES, |_| WARM);
        let floor =
            [1.0, 0.93, 0.9, 0.7, 0.45, 0.42, 0.2, 0.0].map(|share| (share * (radius + 0.4), top));
        turned(&mut plot.solid, foot, &floor, SIDES, |k| match k {
            1 | 4 => GOLD,
            2 | 5 => SHELL[1],
            _ => PEARL,
        });
        // Ribs down its wall.
        for rib in 0..20 {
            let out = Vec2::from_angle(TAU * rib as f32 / 20.0);
            let out = Vec3::new(out.x, 0.0, out.y);
            let line = wall.map(|(far, up)| foot + out * (far + 0.1) + Vec3::Y * up);
            tube(&mut plot.solid, &line, 1.3, 0.8, PEARL);
        }
    }

    /// A bubble the track goes through, by a door of gold at either end.
    fn bubble(&mut self, bubble: &Bubble) {
        let radius = bubble.radius;
        let door = self.track.wall() + DOOR;
        let turn = (door / radius).min(0.9).asin();
        let middle = self
            .track
            .surface_point(self.track.index_at(bubble.along), 0.0)
            + DOOR_UP * Vec3::Y;
        // Its doors where the track goes through its glass.
        let ends = [-1.0, 1.0].map(|way: f32| {
            let along = bubble.along + way * radius * turn.cos();
            self.track.surface_point(self.track.index_at(along), 0.0) + DOOR_UP * Vec3::Y
        });
        let centre = middle.lerp((ends[0] + ends[1]) / 2.0, 0.5);
        let ahead = (ends[1] - ends[0]).normalize_or(Vec3::X);
        let left = Vec3::Y.cross(ahead).normalize_or(Vec3::X);
        let up = ahead.cross(left);
        let floor = self.terrain.height(centre.xz()) - 3.0;
        // From one door to the other, round it.
        const STEPS: usize = 16;
        let point = |step: usize, round: f32| {
            let at = turn.lerp(PI - turn, step as f32 / STEPS as f32);
            let out = left * round.cos() + up * round.sin();
            centre + radius * (-ahead * at.cos() + out * at.sin())
        };
        let plot = self.plot(centre);
        const PANES: usize = 36;
        for step in 0..STEPS {
            for pane in 0..PANES {
                let round = |pane: usize| TAU * pane as f32 / PANES as f32;
                let corners = [
                    point(step, round(pane)),
                    point(step + 1, round(pane)),
                    point(step + 1, round(pane + 1)),
                    point(step, round(pane + 1)),
                ];
                if corners.iter().all(|corner| corner.y < floor) {
                    continue;
                }
                let facing = (corners[0] - centre).normalize_or(Vec3::Y);
                (plot.sheer).quad(corners.map(|corner| (corner, Vec2::ZERO)), facing, GLASS);
            }
        }
        for rib in 0..RIBS {
            let round = TAU * (rib as f32 + 0.5) / RIBS as f32;
            let line: Vec<Vec3> = (0..=STEPS).map(|step| point(step, round)).collect();
            tube(&mut plot.solid, &line, RIB, RIB, GOLD);
        }
        // Its middle's hoop, thin, and its doors', thick, with a line of
        // light round each.
        for (step, thick) in [(0, 1.0), (STEPS / 2, 0.4), (STEPS, 1.0)] {
            let hoop = |out: f32| -> Vec<Vec3> {
                (0..=40)
                    .map(|k| {
                        let at = point(step, TAU * k as f32 / 40.0);
                        at + (at - centre).reject_from(ahead).normalize_or(up) * out
                    })
                    .collect()
            };
            tube(&mut plot.solid, &hoop(0.0), thick, thick, GOLD);
            if thick > 0.5 {
                tube(&mut plot.warm, &hoop(-thick - 0.1), 0.22, 0.22, WARM);
            }
        }
        self.taken.push((centre.xz(), radius));
    }

    /// A dome on the floor, its foot of gold, with towers in it.
    fn dome(&mut self, dome: &Dome) {
        let foot = self.foot(dome.along, dome.lateral) - 1.0 * Vec3::Y;
        let radius = dome.radius;
        // A little more than half a ball.
        let low = -0.25_f32;
        let point = |step: usize, round: f32| {
            let up = low.lerp(PI / 2.0, step as f32 / 12.0);
            let out = Vec3::new(round.cos(), 0.0, round.sin());
            foot + radius * (out * up.cos() + Vec3::Y * (up.sin() - low.sin()))
        };
        let plot = self.plot(foot);
        for step in 0..12 {
            for pane in 0..32 {
                let round = |pane: usize| TAU * pane as f32 / 32.0;
                let corners = [
                    point(step, round(pane)),
                    point(step + 1, round(pane)),
                    point(step + 1, round(pane + 1)),
                    point(step, round(pane + 1)),
                ];
                let color = if step == 0 { RIM } else { GLASS };
                let facing = (corners[0] - foot).normalize_or(Vec3::Y);
                (plot.sheer).quad(corners.map(|corner| (corner, Vec2::ZERO)), facing, color);
            }
        }
        for rib in 0..DOME_RIBS {
            let round = TAU * rib as f32 / DOME_RIBS as f32;
            let line: Vec<Vec3> = (0..=12).map(|step| point(step, round)).collect();
            tube(&mut plot.solid, &line, 0.018 * radius, 0.012 * radius, GOLD);
        }
        for (step, thick) in [(5, 0.01), (9, 0.01)] {
            let hoop: Vec<Vec3> = (0..=36)
                .map(|k| point(step, TAU * k as f32 / 36.0))
                .collect();
            tube(&mut plot.solid, &hoop, thick * radius, thick * radius, GOLD);
        }
        // What it stands on: a step of pearl and one of gold, lit between.
        let step = radius * low.cos();
        let under = -(4.0 + 0.1 * radius);
        let plinth = [
            (step + 0.16 * radius, under),
            (step + 0.12 * radius, 0.02 * radius),
            (step + 0.05 * radius, 0.03 * radius),
            (step + 0.04 * radius, 0.07 * radius),
            (0.0, 0.07 * radius),
        ];
        turned(&mut plot.solid, foot, &plinth, 40, |k| match k {
            0 => SHELL[1],
            1 | 2 => GOLD,
            _ => PEARL,
        });
        let ring = [
            (step + 0.125 * radius, 0.0),
            (step + 0.125 * radius, 0.015 * radius),
        ];
        turned(&mut plot.warm, foot, &ring, 40, |_| WARM);
        // Its pinnacle.
        let top = foot + Vec3::Y * radius * (1.0 - low.sin());
        ball(&mut plot.cool, top, Vec3::splat(0.045 * radius), 10, COOL);
        // Its towers: the tallest in the middle.
        for tower in 0..dome.towers {
            let random = |n: u32| random01(foot.x.abs() as u32 * 7 + tower * 13 + n);
            let (out, tall) = match tower {
                0 => (0.0, 0.92),
                _ => (0.38 + 0.24 * random(0), 0.35 + 0.3 * random(1)),
            };
            let round = TAU * (tower as f32 + 0.4 * random(2)) / (dome.towers - 1).max(1) as f32;
            let at = foot
                + Vec3::new(round.cos(), 0.0, round.sin()) * out * radius
                + Vec3::Y * 0.07 * radius;
            self.tower(at, tall * radius, 1.25, random(3));
        }
        self.taken.push((foot.xz(), 1.2 * radius));
    }

    /// A tower from `foot`, `tall` metres high and so many times as wide as
    /// most, one of many by `kind` (0 to 1).
    fn tower(&mut self, foot: Vec3, tall: f32, wide: f32, kind: f32) {
        let profile = TOWER.map(|(out, up)| (out * tall * wide, up * tall));
        let shell = SHELL[(kind * SHELL.len() as f32) as usize % SHELL.len()];
        let plot = self.plot(foot);
        turned(&mut plot.solid, foot, &profile, 14, |k| match k {
            _ if BANDS.contains(&k) || k == 0 => GOLD,
            _ if k > 8 => shell.mix(&Color::srgb(0.3, 0.55, 0.58), 0.6),
            _ => shell,
        });
        // Its windows, round its two bellies, and a light at its tip.
        for stretch in LIT {
            let ((out, up), (over, top)) = (profile[stretch], profile[stretch + 1]);
            let windows = 9;
            for window in 0..windows {
                let round = TAU * (window as f32 + kind) / windows as f32;
                let corner = |side: f32, share: f32| {
                    let turn = Vec2::from_angle(round + side * 0.17);
                    let out = out.lerp(over, share) * 1.012 + 0.03;
                    let at = Vec3::new(turn.x * out, up.lerp(top, share), turn.y * out);
                    (foot + at, Vec2::ZERO)
                };
                let away = Vec2::from_angle(round);
                plot.warm.quad(
                    [
                        corner(-1.0, 0.18),
                        corner(1.0, 0.18),
                        corner(0.6, 0.82),
                        corner(-0.6, 0.82),
                    ],
                    Vec3::new(away.x, 0.2, away.y),
                    WARM,
                );
            }
        }
        let tip = foot + Vec3::Y * tall;
        ball(&mut plot.cool, tip, Vec3::splat(0.014 * tall), 6, COOL);
    }

    /// Where what grows in a row does, how big, and a number of its own.
    fn grown(&self, grown: &Grown) -> Vec<(Vec3, f32, u32)> {
        let row = &grown.row;
        let seed = row.span.from as u32 * 3 + (row.side.sign() > 0.0) as u32 * 977;
        (row_points(self.track, row).into_iter().enumerate())
            .map(|(k, (index, point))| {
                let seed = seed + 31 * k as u32;
                let away = (point - self.track.offset_point(index, 0.0)).normalize_or_zero();
                let point = point + away * grown.wander * random01(seed);
                let size = grown.size.0.lerp(grown.size.1, random01(seed + 1));
                (self.on_the_floor(point), size, seed + 2)
            })
            .collect()
    }

    /// A clump of coral, `tall` metres high.
    fn coral(&mut self, foot: Vec3, tall: f32, seed: u32) {
        let random = |n: u32| random01(seed * 11 + n);
        let color = CORALS[(random(0) * CORALS.len() as f32) as usize % CORALS.len()];
        let plot = self.plot(foot);
        if random(1) < 0.35 {
            // Domed ones, a few together.
            for k in 0..3 {
                let round = TAU * (k as f32 + random(k + 2)) / 3.0;
                let out = Vec3::new(round.cos(), 0.0, round.sin()) * tall * 0.4;
                let size = tall * (0.35 + 0.3 * random(k + 7));
                let shape = Vec3::new(size, 0.7 * size, size);
                ball(&mut plot.solid, foot + out, shape, 8, color);
            }
            return;
        }
        for k in 0..7 {
            let round = TAU * (k as f32 + 0.6 * random(k + 20)) / 7.0;
            let out = Vec3::new(round.cos(), 0.0, round.sin()) * (0.25 + 0.3 * random(k + 30));
            let high = tall * (0.6 + 0.4 * random(k + 40));
            let line: Vec<Vec3> = (0..=4)
                .map(|step| {
                    let t = step as f32 / 4.0;
                    foot - 0.3 * Vec3::Y + (out * t.sqrt() + Vec3::Y * t) * high
                })
                .collect();
            tube(&mut plot.solid, &line, 0.075 * tall, 0.03 * tall, color);
            // (Its tip, pale.)
            let tip = Vec3::splat(0.045 * tall);
            ball(&mut plot.solid, line[4], tip, 6, color.mix(&PEARL, 0.6));
        }
    }

    /// Kelp from `foot` up, `tall` metres, leaning with the water.
    fn weed(&mut self, foot: Vec3, tall: f32, seed: u32) {
        let random = |n: u32| random01(seed * 17 + n);
        let plot = self.plot(foot);
        for k in 0..5 {
            let round = TAU * random(k);
            let at = foot + Vec3::new(round.cos(), 0.0, round.sin()) * 1.6 * random(k + 9);
            let high = tall * (0.6 + 0.4 * random(k + 19));
            let across = Vec3::new(-round.sin(), 0.0, round.cos());
            let stem = |t: f32| {
                let bend = (4.0 * t + round).sin() * 0.09 + 0.16 * t * t;
                at + Vec3::Y * high * t + Vec3::new(1.0, 0.0, 0.4) * bend * high
            };
            let color = WEED[0].mix(&WEED[1], random(k + 29));
            for step in 0..9 {
                let (a, b) = (step as f32 / 9.0, (step + 1) as f32 / 9.0);
                let wide = |t: f32| across * (0.55 * (1.0 - t).sqrt() + 0.05);
                let corners = [
                    stem(a) - wide(a),
                    stem(a) + wide(a),
                    stem(b) + wide(b),
                    stem(b) - wide(b),
                ];
                let shade = color.mix(&WEED[1], 0.5 * b);
                (plot.leafy).quad(
                    corners.map(|corner| (corner, Vec2::ZERO)),
                    Vec3::new(round.cos(), 0.4, round.sin()),
                    shade,
                );
            }
        }
    }

    /// An arch over the track at point `index`: two horns that meet, a pearl
    /// of light where they do.
    fn arch(&mut self, index: usize) {
        let (past, high, thick) = ARCH;
        let middle = self.track.surface_point(index, 0.0);
        let left = Vec3::Y.cross(self.ahead(index));
        let half = self.track.wall() + past;
        let floor = |side: f32| {
            let at = middle + left * side * half;
            self.terrain.height(at.xz()) - middle.y - 1.0
        };
        let lines = [1.0, -1.0].map(|side| {
            let low = floor(side).clamp(-14.0, -1.0);
            let mut line = vec![middle + left * side * (half + 0.4) + Vec3::Y * low];
            line.extend((0..=10).map(|k| {
                let turn = PI / 2.0 * k as f32 / 10.0;
                let out = left * side * half * turn.cos().powf(0.7);
                middle + out + Vec3::Y * high * turn.sin()
            }));
            line
        });
        let plot = self.plot(middle);
        for line in &lines {
            tube(&mut plot.solid, line, thick, 0.45 * thick, PEARL);
            // A thread of gold up it.
            let inner: Vec<Vec3> = (line.iter())
                .map(|&at| at - (at - middle).with_y(0.0).normalize_or_zero() * thick * 0.75)
                .collect();
            tube(&mut plot.solid, &inner, 0.3 * thick, 0.2 * thick, GOLD);
        }
        let hung = middle + Vec3::Y * (high - 1.6);
        ball(&mut plot.cool, hung, Vec3::splat(0.95), 10, COOL);
    }

    /// Pearls of light either side of the track at point `index`.
    fn pearls(&mut self, index: usize) {
        let (out, high, size) = PEARL_AT;
        for side in [1.0, -1.0] {
            let foot = (self.track).surface_point(index, side * (self.track.wall() + out));
            let to = (self.track.surface_point(index, 0.0) - foot)
                .with_y(0.0)
                .normalize_or_zero();
            let line: Vec<Vec3> = (0..=5)
                .map(|k| {
                    let t = k as f32 / 5.0;
                    foot + Vec3::Y * (high * t - 0.6) - to * 0.7 * (PI * t).sin() * (1.0 - t)
                })
                .collect();
            let plot = self.plot(foot);
            tube(&mut plot.solid, &line, 0.16, 0.08, GOLD);
            ball(&mut plot.warm, line[5], Vec3::splat(size), 8, WARM);
        }
    }

    /// Two columns under the track at point `index`, down to the floor, and
    /// an arch between them; none where they would stand on another road.
    fn columns(&mut self, index: usize) {
        let (under, wide) = COLUMN;
        let across = self.track.wall() - 2.0;
        let mut tops = Vec::new();
        for side in [1.0, -1.0] {
            let top = self.track.surface_point(index, side * across) - under * Vec3::Y;
            let foot = self.on_the_floor(top.xz());
            let tall = top.y - foot.y + 2.0;
            if tall < 4.0 || self.track.road_under(top.xz(), top.y) {
                return;
            }
            tops.push((top, foot, tall));
        }
        for (_, foot, tall) in &tops {
            let base = *foot - 2.0 * Vec3::Y;
            let profile = [
                (2.2 * wide, 0.0),
                (1.3 * wide, 0.1 * tall),
                (0.8 * wide, 0.35 * tall),
                (0.8 * wide, 0.8 * tall),
                (1.0 * wide, 0.82 * tall),
                (1.0 * wide, 0.84 * tall),
                (1.7 * wide, *tall),
            ];
            let plot = self.plot(base);
            turned(&mut plot.solid, base, &profile, 12, |k| match k {
                4 => GOLD,
                _ => SHELL[1],
            });
        }
        let (a, b) = (tops[0].0, tops[1].0);
        let line: Vec<Vec3> = (0..=8)
            .map(|k| {
                let t = k as f32 / 8.0;
                a.lerp(b, t) - Vec3::Y * (1.0 + 5.0 * (2.0 * t - 1.0).powi(2))
            })
            .collect();
        let plot = self.plot(a);
        tube(&mut plot.solid, &line, 1.1, 1.1, PEARL);
    }

    /// A shaft of light from the surface down, by the track at `index`.
    fn shaft(&mut self, index: usize, number: u32) {
        let random = |n: u32| random01(number * 23 + index as u32 + n);
        let side = if number.is_multiple_of(2) { 1.0 } else { -1.0 };
        let lateral = side * (self.track.wall() + 6.0 + 70.0 * random(0));
        let foot = self.on_the_floor(self.track.offset_point(index, lateral));
        // (None where the whirlpool draws the sea down.)
        let deep = self.depth(foot);
        if deep < (self.surface - foot.y - 1.0).max(12.0) {
            return;
        }
        // (All one way, as the sun's.)
        let top =
            foot.with_y(self.surface - 0.5) + Vec3::new(-0.34, 0.0, 0.2) * (self.surface - foot.y);
        let wide = 3.0 + 6.0 * random(1);
        let plot = self.plot(foot);
        let dark = Color::linear_rgb(0.0, 0.0, 0.0);
        for turn in 0..3 {
            let across = Vec2::from_angle(PI * (turn as f32 + random(2)) / 3.0);
            let across = Vec3::new(across.x, 0.0, across.y);
            for (from, to) in [(-1.0, 0.0), (0.0, 1.0)] {
                let lit = |share: f32| if share == 0.0 { SHAFT } else { dark };
                (plot.sheer).shaded_quad(
                    [
                        (foot + across * from * wide * 1.5, Vec2::ZERO, dark),
                        (foot + across * to * wide * 1.5, Vec2::ZERO, dark),
                        (top + across * to * wide, Vec2::ZERO, lit(to)),
                        (top + across * from * wide, Vec2::ZERO, lit(from)),
                    ],
                    across.cross(Vec3::Y),
                );
            }
        }
    }
}

/// A shoal of `count` fish, all heading to +Z, bent round a circle `round`
/// metres to their right.
fn shoal_mesh(count: u32, round: f32) -> Mesh {
    let mut mesh = MeshBuilder::default();
    for fish in 0..count {
        let random = |n: u32| random01(fish * 13 + round as u32 + n);
        let turn = (random(0) - 0.5) * 34.0 / round;
        let far = round + (random(1) - 0.5) * 9.0;
        let up = (random(2) - 0.5) * 7.0;
        let way = Vec3::new(turn.sin(), 0.0, turn.cos());
        let middle = Vec3::new(way.z, 0.0, -way.x) * far - Vec3::X * round + Vec3::Y * up;
        let long = 0.9 + 0.7 * random(3);
        let color = FISH[(random(4) * 1.2 * FISH.len() as f32) as usize % FISH.len()];
        let (high, wide) = (0.24 * long, 0.1 * long);
        let out = way.cross(Vec3::Y);
        let (nose, tail) = (middle + way * 0.5 * long, middle - way * 0.34 * long);
        for side in [1.0, -1.0] {
            let flank = middle + side * wide * out;
            for end in [Vec3::Y, Vec3::NEG_Y] {
                let edge = middle + end * high;
                for (a, b) in [(nose, edge), (edge, tail)] {
                    mesh.triangle(
                        [flank, a, b].map(|point| (point, Vec2::ZERO)),
                        side * out + 0.4 * end,
                        color.mix(&PEARL, if end.y < 0.0 { 0.45 } else { 0.0 }),
                    );
                }
            }
            let fin = [
                tail,
                middle - way * 0.6 * long + Vec3::Y * high,
                middle - way * 0.6 * long - Vec3::Y * high,
            ];
            mesh.triangle(fin.map(|point| (point, Vec2::ZERO)), side * out, color);
        }
    }
    mesh.build()
}

/// What goes round a place, as a shoal does.
#[derive(Component)]
struct Circling(Shoal);

impl Shoal {
    /// Where it is `now` seconds on: its fish's own middle.
    fn at(&self, now: f32) -> Transform {
        let turn = TAU * (now / self.every + random01(self.at.x.abs() as u32));
        let out = Vec3::new(turn.cos(), 0.0, -turn.sin());
        let bob = 1.4 * (2.0 * turn).sin();
        // (They head to +Z, their circle's middle to their -X.)
        let ahead = self.every.signum();
        Transform {
            translation: self.at + out * self.round + bob * Vec3::Y,
            rotation: Quat::from_rotation_y(turn),
            scale: Vec3::new(1.0, 1.0, -ahead),
        }
    }
}

/// Moves what goes round.
pub struct AtlantisPlugin;

impl Plugin for AtlantisPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, go_round);
    }
}

fn go_round(time: Res<Time>, mut circling: Query<(&Circling, &mut Transform)>) {
    for (circling, mut transform) in &mut circling {
        *transform = circling.0.at(time.elapsed_secs());
    }
}

/// Everything that stands still, built.
fn built<'a>(
    track: &'a Track,
    terrain: &'a Terrain,
    scenery: &Scenery,
    city: &Atlantis,
) -> Yard<'a> {
    let sea = Surface::over(track, scenery).expect("a city under the sea has a sea over it");
    let surface = scenery.sunken.map_or(0.0, |sunken| sunken.surface);
    let mut yard = Yard {
        track,
        terrain,
        sea,
        surface,
        plots: HashMap::new(),
        taken: Vec::new(),
    };
    for quay in city.quays {
        yard.quay(quay);
    }
    for bubble in city.bubbles {
        yard.bubble(bubble);
    }
    for dome in city.domes {
        yard.dome(dome);
    }
    let domes = yard.taken.clone();
    let free = |at: Vec3, wide: f32| {
        (domes.iter()).all(|(middle, far)| middle.distance(at.xz()) > far + wide)
    };
    for row in city.towers {
        for (at, tall, seed) in yard.grown(row) {
            if yard.clear(at.xz(), 0.25 * tall) && free(at, 0.25 * tall) {
                yard.tower(at - 0.03 * tall * Vec3::Y, tall, 1.0, random01(seed));
                yard.taken.push((at.xz(), 0.25 * tall));
            }
        }
    }
    for (rows, wide) in [(city.corals, 0.8), (city.kelp, 0.4)] {
        for row in rows {
            for (at, tall, seed) in yard.grown(row) {
                // (None in the harbour, over the water.)
                let deep = yard.depth(at) - 3.0;
                let sunk = deep > 1.0;
                if !(sunk && yard.clear(at.xz(), wide * tall) && free(at, 1.0)) {
                    continue;
                }
                match wide > 0.5 {
                    true => yard.coral(at, tall, seed),
                    false => {
                        yard.weed(at, tall.min(deep), seed);
                    }
                }
            }
        }
    }
    for along in city.arches {
        for index in yard.each(along) {
            yard.arch(index);
        }
    }
    for along in city.pearls {
        for index in yard.each(along) {
            yard.pearls(index);
        }
    }
    for along in city.columns {
        for index in yard.each(along) {
            yard.columns(index);
        }
    }
    for along in city.shafts {
        for (number, index) in yard.each(along).into_iter().enumerate() {
            yard.shaft(index, number as u32);
        }
    }
    yard
}

impl Theme for Atlantis {
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let yard = built(track, terrain, scenery, self);
        let solid = assets.materials.add(StandardMaterial {
            perceptual_roughness: 0.45,
            reflectance: 0.45,
            ..default()
        });
        let leafy = assets.materials.add(StandardMaterial {
            perceptual_roughness: 0.8,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        let mut glowing = |light: Color, glow: f32| {
            assets.materials.add(StandardMaterial {
                emissive: light.to_linear() * glow,
                perceptual_roughness: 0.3,
                ..default()
            })
        };
        let (warm, cool) = (glowing(WARM, 2.2), glowing(COOL, 1.8));
        // It only adds light to what is behind it.
        let sheer = assets.materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Add,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        for plot in yard.plots.into_values() {
            for (mesh, material, shades) in [
                (plot.solid, &solid, true),
                (plot.leafy, &leafy, true),
                (plot.warm, &warm, false),
                (plot.cool, &cool, false),
                (plot.sheer, &sheer, false),
            ] {
                if mesh.is_empty() {
                    continue;
                }
                let mut drawn = world.spawn((
                    Mesh3d(assets.meshes.add(mesh.build())),
                    MeshMaterial3d(material.clone()),
                ));
                if !shades {
                    drawn.insert(NotShadowCaster);
                }
            }
        }
        let scales = assets.materials.add(StandardMaterial {
            perceptual_roughness: 0.3,
            reflectance: 0.7,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        for shoal in self.shoals {
            world.spawn((
                Mesh3d(assets.meshes.add(shoal_mesh(shoal.fish, shoal.round))),
                MeshMaterial3d(scales.clone()),
                shoal.at(0.0),
                Circling(*shoal),
                NotShadowCaster,
            ));
        }
        yard.taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    /// Every circuit with a city under the sea.
    fn each(check: impl Fn(&Atlantis, &Scenery, &Track, &Terrain)) {
        let mut checked = 0;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(city) = circuit.scenery.themes.get::<Atlantis>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            check(city, &circuit.scenery, &track, &terrain);
            checked += 1;
        }
        assert!(checked > 0);
    }

    fn points(mesh: MeshBuilder) -> Vec<Vec3> {
        if mesh.is_empty() {
            return Vec::new();
        }
        let mesh = mesh.build();
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("a mesh has positions");
        };
        points.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn nothing_solid_of_the_city_is_in_the_bikes_way() {
        each(|city, scenery, track, terrain| {
            let yard = built(track, terrain, scenery, city);
            let (mut many, mut wrong) = (0, Vec::new());
            for plot in yard.plots.into_values() {
                for mesh in [plot.solid, plot.warm, plot.cool, plot.leafy] {
                    for point in points(mesh) {
                        many += 1;
                        let on = track.nearest_at(point.xz(), point.y);
                        let over = point.y - track.height_beside(&on);
                        if on.distance < track.wall() + 0.2 && (0.2..10.0).contains(&over) {
                            wrong.push((on.index as f32 * track.step_length(), over, on.distance));
                        }
                    }
                }
            }
            assert!(many > 50_000, "{many}");
            wrong.sort_by(|a: &(f32, f32, f32), b| a.0.total_cmp(&b.0));
            wrong.dedup_by(|a, b| (a.0 - b.0).abs() < 10.0);
            assert!(
                wrong.is_empty(),
                "{} points: {:?}",
                wrong.len(),
                &wrong[..12.min(wrong.len())]
            );
        });
    }

    #[test]
    fn its_domes_stand_clear_of_the_track_and_under_the_water() {
        each(|city, scenery, track, terrain| {
            let surface = scenery.sunken.expect("under the sea").surface;
            for dome in city.domes {
                let at = track.offset_point(track.index_at(dome.along), dome.lateral);
                let near = track.nearest(at).distance;
                let wide = 1.2 * dome.radius;
                assert!(near > track.wall() + wide, "{}: {near}", dome.along);
                let top = terrain.height(at) + 1.3 * dome.radius;
                assert!(top < surface - 2.0, "{}: {top}", dome.along);
            }
        });
    }

    #[test]
    fn its_shoals_go_round_nose_ahead_in_the_water_out_of_the_way() {
        each(|city, scenery, track, terrain| {
            let surface = scenery.sunken.expect("under the sea").surface;
            assert!(!city.shoals.is_empty());
            for shoal in city.shoals {
                for k in 0..24 {
                    let now = shoal.every.abs() * k as f32 / 24.0;
                    let (at, soon) = (shoal.at(now), shoal.at(now + 0.05));
                    let way = (soon.translation - at.translation).normalize();
                    let nose = at.transform_point(Vec3::Z) - at.translation;
                    assert!(nose.dot(way) > 0.9, "{:?}: {nose} {way}", shoal.at);
                    let point = at.translation;
                    let floor = terrain.height(point.xz());
                    assert!(
                        point.y > floor + 4.0 && point.y < surface - 5.0,
                        "{point}: {floor}"
                    );
                    let on = track.nearest(point.xz());
                    let over = point.y - track.height_beside(&on);
                    assert!(
                        on.distance > track.wall() + 6.0 || !(-6.0..14.0).contains(&over),
                        "{point}: {over} m over the track"
                    );
                }
            }
        });
    }
}
