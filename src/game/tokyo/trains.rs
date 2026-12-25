//! Tokio de Noche's elevated railway: straight across the city on its
//! pillars and over the road on a steel bridge, from one station's hall to
//! another's, and the lit trains that go to and fro on it.

use bevy::prelude::*;

use motorust_engine::track::Track;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::terrain::Terrain;

use super::kit::*;

/// A line from `from` to `to` (x, z), its rails `height` metres up, a train
/// each way every `every` seconds.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Railway {
    pub from: Vec2,
    pub to: Vec2,
    pub height: f32,
    pub every: f32,
}

/// Half as wide as its deck is, and how far from its middle each track is.
pub const HALF: f32 = 4.9;
const TRACKS: f32 = 2.3;
/// How far apart its pillars are, how long its halls, and how thick its deck
/// is under the rails (m).
const PILLARS: f32 = 24.0;
const HALL: f32 = 44.0;
const DECK: f32 = 1.5;
/// Its trains: how many cars, how long each is, coupling and all (m), and
/// how fast they go (m/s).
const CARS: u32 = 7;
const CAR: f32 = 19.0;
const SPEED: f32 = 19.0;

impl Railway {
    pub fn long(&self) -> f32 {
        self.from.distance(self.to)
    }

    fn ahead(&self) -> Vec2 {
        (self.to - self.from).normalize_or(Vec2::X)
    }

    /// How far `point` is from it.
    pub fn distance(&self, point: Vec2) -> f32 {
        let on = (point - self.from).dot(self.ahead());
        let nearest = self.from + self.ahead() * on.clamp(0.0, self.long());
        nearest.distance(point)
    }

    /// Whether anything `half` big each way at `at` would be on it, or on
    /// one of its halls.
    pub fn takes(&self, at: Vec2, reach: f32) -> bool {
        let ends = [self.from, self.to]
            .iter()
            .any(|end| end.distance(at) < HALL * 0.75 + reach);
        ends || self.distance(at) < HALF + 1.0 + reach
    }

    /// Where a place `into` metres along it is, `out` to its side and `up`
    /// over its rails: +Z along it.
    fn frame(&self, into: f32, out: f32, up: f32) -> Transform {
        let ahead = self.ahead();
        let at = self.from + ahead * into + Vec2::new(ahead.y, -ahead.x) * out;
        Transform::from_xyz(at.x, self.height + up, at.y)
            .with_rotation(Quat::from_rotation_y(ahead.x.atan2(ahead.y)))
    }

    pub fn build(&self, city: &mut City, track: &Track, terrain: &Terrain) {
        let long = self.long();
        let count = (long / PILLARS).round() as u32;
        let step = long / count as f32;
        // Which of its bays go over the road: those have a steel truss, and
        // no pillar stands in the road.
        let clear = |into: f32| {
            let at = self.frame(into, 0.0, 0.0).translation;
            track.distance_to_centerline(at.xz()) > track.wall() + 3.2
        };
        for k in 0..count {
            let (a, b) = (k as f32 * step, (k + 1) as f32 * step);
            let middle = self.frame((a + b) / 2.0, 0.0, -DECK / 2.0);
            let mesh = city.at(middle.translation.xz());
            slab(mesh, middle, Vec3::new(2.0 * HALF, DECK, step), CONCRETE);
            for side in [-1.0, 1.0] {
                let wall = self.frame((a + b) / 2.0, side * (HALF - 0.15), 0.6);
                slab(mesh, wall, Vec3::new(0.3, 1.2, step), CONCRETE);
                for rail in [-0.7, 0.7] {
                    let rail = self.frame((a + b) / 2.0, side * TRACKS + rail, 0.08);
                    slab(mesh, rail, Vec3::new(0.09, 0.16, step), STEEL);
                }
            }
            let steel = !clear(a) || !clear(b) || !clear((a + b) / 2.0);
            if steel {
                self.truss(mesh, a, b);
            }
            if clear(a) {
                let head = self.frame(a, 0.0, -DECK - 0.5);
                slab(mesh, head, Vec3::new(2.0 * HALF - 1.0, 1.0, 1.7), CONCRETE);
                let foot = terrain.height(head.translation.xz()) - 1.5;
                let top = self.height - DECK - 0.9;
                let post = head.translation.with_y((foot + top) / 2.0);
                let post = Transform::from_translation(post).with_rotation(head.rotation);
                slab(mesh, post, Vec3::new(2.3, top - foot, 1.5), CONCRETE);
            } else {
                // (At the road's edges, the truss' own.)
                continue;
            }
        }
        // Its halls, which its trains go into: dark inside, lit over their
        // mouths.
        for (into, way) in [(0.0, 1.0), (long, -1.0)] {
            let foot = terrain.height(self.frame(into, 0.0, 0.0).translation.xz()) - 2.0;
            let up = self.height + 7.0;
            let hall = self.frame(into, 0.0, 0.0);
            let center = hall.translation.with_y((foot + self.height - DECK) / 2.0);
            let base = Transform::from_translation(center).with_rotation(hall.rotation);
            let mesh = city.at(center.xz());
            let wide = 2.0 * HALF + 8.0;
            slab(
                mesh,
                base,
                Vec3::new(wide, self.height - DECK - foot, HALL),
                of(0.5, 0.5, 0.52, FLATS),
            );
            let roof = self.frame(into, 0.0, up - self.height + 0.6);
            slab(mesh, roof, Vec3::new(wide, 1.2, HALL), ROOF);
            for side in [-1.0, 1.0] {
                let wall = self.frame(into, side * (wide / 2.0 - 0.6), 2.9);
                slab(
                    mesh,
                    wall,
                    Vec3::new(1.2, 9.0, HALL),
                    of(0.6, 0.6, 0.62, OFFICE),
                );
            }
            let back = self.frame(into - way * (HALL / 2.0 - 0.6), 0.0, 2.9);
            slab(mesh, back, Vec3::new(wide, 9.0, 1.2), CONCRETE);
            let over = self.frame(into + way * (HALL / 2.0 + 0.05), 0.0, 6.6);
            slab(mesh, over, Vec3::new(wide, 0.35, 0.3), LAMP);
        }
    }

    /// The steel sides of its bridge over the road, from `a` to `b`.
    fn truss(&self, mesh: &mut MeshBuilder, a: f32, b: f32) {
        let paint = of(0.16, 0.34, 0.3, PAINTED);
        let parts = 4;
        let on = |k: usize| a + (b - a) * k as f32 / parts as f32;
        for side in [-1.0, 1.0] {
            let at = |into: f32, up: f32| self.frame(into, side * HALF, up).translation;
            mesh.beam(at(a, -0.9), at(b, -0.9), 0.5, 1.7, paint);
            mesh.beam(at(a, 5.4), at(b, 5.4), 0.4, 0.5, paint);
            for k in 0..parts {
                bar(mesh, at(on(k), 0.0), at(on(k), 5.4), 0.3, paint);
                let (low, high) = if k % 2 == 0 { (0.0, 5.4) } else { (5.4, 0.0) };
                bar(mesh, at(on(k), low), at(on(k + 1), high), 0.26, paint);
            }
        }
        for k in 0..=parts {
            let ends = [-1.0, 1.0].map(|side| self.frame(on(k), side * HALF, 5.4).translation);
            bar(mesh, ends[0], ends[1], 0.26, paint);
        }
    }

    /// Every car of its trains.
    pub fn cars(&self) -> Vec<Rolling> {
        [false, true]
            .into_iter()
            .flat_map(|back| {
                (0..CARS).map(move |car| Rolling {
                    line: *self,
                    back,
                    behind: car as f32 * CAR,
                })
            })
            .collect()
    }
}

/// A car of a train, so far behind its first.
#[derive(Component, Clone, Copy, Debug)]
pub struct Rolling {
    line: Railway,
    back: bool,
    behind: f32,
}

impl Rolling {
    /// Where it is at `time`: nowhere to be seen in the halls at the ends.
    pub fn at(&self, time: f32) -> Transform {
        let long = self.line.long();
        // (All of a train goes in before it comes out again.)
        let round = self
            .line
            .every
            .max((long + CARS as f32 * CAR) / SPEED + 1.0);
        let time = time + if self.back { 0.45 * round } else { 0.0 };
        let into = time.rem_euclid(round) * SPEED - self.behind;
        let out = into < 0.0 || into > long;
        let (into, side) = if self.back {
            (long - into, -TRACKS)
        } else {
            (into, TRACKS)
        };
        let at = self.line.frame(into.clamp(0.0, long), side, 0.2);
        at.with_scale(Vec3::splat(if out { 0.0 } else { 1.0 }))
    }
}

/// A car, its foot on the rails, along Z: steel, a stripe along it, and its
/// windows lit.
pub fn car() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let long = CAR - 0.7;
    let body = of(0.6, 0.62, 0.65, PAINTED);
    let low = Vec3::new(-1.45, 0.55, -long / 2.0);
    boxed(&mut mesh, low, -low + Vec3::Y * 4.15, body);
    let under = Vec3::new(-1.2, 0.0, -long / 2.0 + 1.2);
    boxed(&mut mesh, under, -under + Vec3::Y * 0.6, DARK);
    let roof = Transform::from_xyz(0.0, 3.8, 0.0);
    slab(&mut mesh, roof, Vec3::new(1.9, 0.4, long * 0.7), STEEL);
    for side in [-1.0, 1.0] {
        let x = side * 1.47;
        let stripe = Transform::from_xyz(x, 1.35, 0.0);
        slab(
            &mut mesh,
            stripe,
            Vec3::new(0.03, 0.32, long),
            of(0.05, 0.5, 0.3, LIT_UP),
        );
        for k in 0..4 {
            let z = (k as f32 - 1.5) * long / 4.0;
            let window = Transform::from_xyz(x, 2.35, z);
            slab(
                &mut mesh,
                window,
                Vec3::new(0.04, 0.95, long / 4.0 - 1.6),
                of(0.62, 0.6, 0.5, LIGHT),
            );
            let door = Transform::from_xyz(x, 2.2, z + long / 8.0);
            let size = Vec3::new(0.03, 1.1, 0.5);
            for off in [-0.32, 0.32] {
                let leaf = door * Transform::from_xyz(0.0, 0.0, off);
                if leaf.translation.z.abs() < long / 2.0 - 0.6 {
                    slab(&mut mesh, leaf, size, of(0.62, 0.6, 0.5, LIGHT));
                }
            }
        }
    }
    for way in [-1.0, 1.0] {
        let end = Transform::from_xyz(0.0, 2.4, way * (long / 2.0 + 0.02));
        slab(
            &mut mesh,
            end,
            Vec3::new(2.1, 1.1, 0.04),
            of(0.4, 0.42, 0.4, LIGHT),
        );
    }
    mesh
}
