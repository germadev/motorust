//! What is older than the city, and what has come down to it: its drowned
//! temples, the sea horses that guard its ways, a galleon and a submarine
//! on the floor of the sea.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::city::{PEARL, SHELL, round};
use super::looks::{gold, nacre, stone};
use super::{COOL, Spot, WARM, Yard};
use crate::game::shapes::{Paint, ball, block, curve, outline, rope, surface, tube, turned};
use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

const MARBLE: Color = Color::srgb(0.72, 0.7, 0.63);
const TIMBER: Color = Color::srgb(0.36, 0.27, 0.19);
const IRON: Color = Color::srgb(0.3, 0.32, 0.33);
const RUST: Color = Color::srgb(0.5, 0.27, 0.15);

/// A section across something long: its middle, how far it goes to either
/// side, and up and down.
pub(super) struct Section {
    pub middle: Vec3,
    pub side: f32,
    pub up: f32,
    pub down: f32,
}

/// What goes along +Z, `section` by section from its tail (0) to its nose
/// (1), put where `at` says.
pub(super) fn lofted(
    mesh: &mut MeshBuilder,
    pieces: (usize, usize),
    at: Transform,
    section: impl Fn(f32) -> Section,
    paint: impl Fn(f32, f32) -> Paint,
) {
    surface(
        mesh,
        pieces,
        |u, v| {
            let own = section(v);
            let way = Vec2::from_angle(TAU * u);
            let high = if way.y < 0.0 { own.up } else { own.down };
            at.transform_point(own.middle + Vec3::new(way.x * own.side, -way.y * high, 0.0))
        },
        paint,
    );
}

impl Yard<'_> {
    /// Where something stands beside the track, facing it, turned round so
    /// much more.
    fn stood(&self, spot: &Spot) -> Transform {
        let foot = self.foot(spot.along, spot.lateral);
        let index = self.track.index_at(spot.along);
        let to = self.track.offset_point(index, 0.0) - foot.xz();
        let facing = to.x.atan2(to.y) + spot.turn.to_radians();
        Transform::from_translation(foot).with_rotation(Quat::from_rotation_y(facing))
    }

    /// A temple, `size` metres high, its front to the track: columns all
    /// round on three steps, some of them broken, what is left of its beams
    /// and its roof on the rest.
    pub(super) fn temple(&mut self, spot: &Spot) {
        const FRONT: usize = 6;
        const SIDE: usize = 10;
        let mut at = self.stood(spot);
        at.rotate_local_z(0.035);
        at.rotate_local_x(-0.02);
        let unit = spot.size / 1.62;
        let random = |n: u32| random01(spot.along as u32 * 3 + n);
        let gap = 0.42 * unit;
        let half = Vec2::new(gap * (FRONT - 1) as f32, gap * (SIDE - 1) as f32) / 2.0;
        let base = 0.3 * unit;
        at.translation += Vec3::Y * base;
        let marble = stone(MARBLE);
        self.steps(at, half + Vec2::splat(0.22 * unit), 0.1 * unit, marble);
        let spots: Vec<Vec2> = (0..FRONT)
            .flat_map(|x| (0..SIDE).map(move |z| (x, z)))
            .filter(|&(x, z)| x == 0 || x == FRONT - 1 || z == 0 || z == SIDE - 1)
            .map(|(x, z)| Vec2::new(x as f32, z as f32) * gap - half)
            .collect();
        // (Its back corner has fallen in.)
        let whole = |on: Vec2| {
            let gone = on.y < -0.25 * half.y && on.x > -0.3 * half.x;
            !gone && random((on.x * 7.0 + on.y * 31.0).abs() as u32 + 40) > 0.1
        };
        let high = unit;
        for (k, &on) in spots.iter().enumerate() {
            let k = k as u32 * 5;
            let share = if whole(on) {
                1.0
            } else {
                0.12 + 0.5 * random(k + 200)
            };
            let foot = Vec3::new(on.x, 0.0, on.y);
            let fluted = |thick: f32, line: [Vec3; 2], mesh: &mut MeshBuilder| {
                surface(
                    mesh,
                    (40, 3),
                    |u, v| {
                        let flute = 1.0 - 0.09 * (TAU * u * 10.0).cos().abs().powi(3);
                        let along = (line[1] - line[0]).normalize_or(Vec3::Y);
                        let side = along.any_orthonormal_vector();
                        let other = along.cross(side);
                        // (Round as a surface wants it.)
                        let way = side * (TAU * u).cos() - other * (TAU * u).sin();
                        let swell = 1.0 - 0.16 * v * share;
                        at.transform_point(line[0].lerp(line[1], v) + way * thick * flute * swell)
                    },
                    |u, _| marble.shaded(1.12 - 0.35 * (TAU * u * 10.0).cos().abs().powi(3)),
                );
            };
            let plot = self.plot(at.translation);
            let thick = 0.085 * unit;
            let top = foot + Vec3::Y * high * share;
            fluted(thick, [foot, top], &mut plot.solid);
            if share == 1.0 {
                let capital = [(0.075, -0.05), (0.13, -0.012), (0.13, 0.0)];
                let capital = capital.map(|(far, up)| (far * unit, up * unit));
                turned(
                    &mut plot.solid,
                    at.transform_point(top),
                    &capital,
                    14,
                    |_| marble,
                );
                let slab = at.with_translation(at.transform_point(top + 0.02 * unit * Vec3::Y));
                block(
                    &mut plot.solid,
                    slab,
                    Vec3::new(0.28, 0.045, 0.28) * unit,
                    marble,
                );
            } else {
                // Its broken end, and a drum of it lying by.
                ball(
                    &mut plot.solid,
                    at.transform_point(top),
                    Vec3::new(0.8, 0.3, 0.8) * thick,
                    8,
                    marble,
                );
                let turn = TAU * random(k + 300);
                let away = foot + round(turn, (0.35 + 0.4 * random(k + 301)) * unit)
                    - Vec3::Y * 0.22 * unit;
                let along = round(turn + 1.2, 0.17 * unit);
                fluted(0.95 * thick, [away - along, away + along], &mut plot.solid);
            }
        }
        // The beams from one whole column to the next.
        let beam = 0.17 * unit;
        for (k, &a) in spots.iter().enumerate() {
            for &b in &spots[k + 1..] {
                let edge = a.x == b.x && a.x.abs() > half.x - 0.01
                    || a.y == b.y && a.y.abs() > half.y - 0.01;
                if !(edge && (a.distance(b) - gap).abs() < 0.01 && whole(a) && whole(b)) {
                    continue;
                }
                let middle = ((a + b) / 2.0)
                    .extend(high + 0.045 * unit + beam / 2.0)
                    .xzy();
                let along = (b - a).abs();
                let size = Vec3::new(along.x + 0.2 * unit, beam, along.y + 0.2 * unit);
                let plot = self.plot(at.translation);
                block(
                    &mut plot.solid,
                    at.with_translation(at.transform_point(middle)),
                    size,
                    marble,
                );
                let band = middle + Vec3::Y * 0.62 * beam;
                block(
                    &mut plot.solid,
                    at.with_translation(at.transform_point(band)),
                    Vec3::new(size.x + 0.06 * unit, 0.24 * beam, size.z + 0.06 * unit),
                    gold(),
                );
            }
        }
        // Its pediment, over the front, and half of the roof behind it.
        let eaves = high + 0.045 * unit + 1.24 * beam;
        let (wide, rise) = (half.x + 0.2 * unit, 0.36 * unit);
        let plot = self.plot(at.translation);
        let front = half.y + 0.12 * unit;
        let gable = |z: f32| {
            [(-wide, 0.0), (wide, 0.0), (0.0, rise)]
                .map(|(x, y)| at.transform_point(Vec3::new(x, eaves + y, z)))
        };
        let depth = 0.22 * unit;
        let (near, far) = (gable(front), gable(front - depth));
        let told = marble.told;
        for (face, way) in [(near, Vec3::Z), (far, Vec3::NEG_Z)] {
            let facing = at.rotation * way;
            (plot.solid).triangle(face.map(|point| (point, told)), facing, marble.color);
        }
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let line = [near[a], near[b]];
            tube(&mut plot.solid, &line, 0.035 * unit, 0.035 * unit, gold());
        }
        let boss = at.transform_point(Vec3::new(0.0, eaves + 0.36 * rise, front + 0.01));
        ball(&mut plot.solid, boss, Vec3::splat(0.075 * unit), 12, gold());
        for (side, back) in [(-1.0, -0.2), (1.0, 0.45)] {
            let slope = Vec2::new(wide + 0.08 * unit, rise);
            let courses = 7;
            for course in 0..courses {
                // (Its slabs, some of them gone, more of them farther back.)
                let (a, b) = (
                    course as f32 / courses as f32,
                    (course + 1) as f32 / courses as f32,
                );
                let z = |t: f32| (front + 0.05 * unit).lerp(back * half.y, t);
                if course > 3 && random(course as u32 + 60 + (side > 0.0) as u32 * 9) < 0.45 {
                    continue;
                }
                let middle = Vec3::new(
                    side * slope.x / 2.0,
                    eaves + rise / 2.0 + 0.03 * unit,
                    (z(a) + z(b)) / 2.0,
                );
                let tilt = Quat::from_rotation_z(-side * slope.y.atan2(slope.x));
                let slab = Transform {
                    translation: at.transform_point(middle),
                    rotation: at.rotation * tilt,
                    ..default()
                };
                let size = Vec3::new(slope.length(), 0.05 * unit, 0.94 * (z(a) - z(b)).abs());
                block(&mut plot.solid, slab, size, marble);
            }
        }
        self.taken
            .push((at.translation.xz(), half.length() + 0.4 * unit));
        // The light still burning in it.
        let altar = at.transform_point(Vec3::new(0.0, 0.0, 0.2 * half.y));
        let bowl = [
            (0.12, 0.0),
            (0.05, 0.08),
            (0.05, 0.3),
            (0.17, 0.42),
            (0.15, 0.42),
        ];
        let bowl = bowl.map(|(far, up)| (far * unit, up * unit));
        let plot = self.plot(at.translation);
        turned(&mut plot.solid, altar, &bowl, 16, |_| gold());
        let flame = altar + Vec3::Y * 0.47 * unit;
        ball(&mut plot.cool, flame, Vec3::splat(0.11 * unit), 12, COOL);
        for k in 0..5 {
            let turn = TAU * random(k + 400);
            let near = at.translation + round(turn, half.length() + 0.5 * unit);
            let spot = self.on_the_floor(near.xz());
            if self.clear(spot.xz(), 3.0) {
                self.coral(spot, 1.5 + 2.5 * random(k + 410), spot.x.abs() as u32 + k);
            }
        }
    }

    /// A sea horse of stone `size` metres high, crowned, on its plinth,
    /// looking at the track.
    pub(super) fn guardian(&mut self, spot: &Spot) {
        // Its line, from its curled tail up to its muzzle: how far forward,
        // how high, and how thick it is there, as shares of its height.
        const LINE: [(f32, f32, f32); 15] = [
            (0.04, 0.155, 0.012),
            (0.07, 0.135, 0.018),
            (0.055, 0.095, 0.024),
            (0.0, 0.085, 0.031),
            (-0.05, 0.12, 0.038),
            (-0.06, 0.2, 0.046),
            (-0.03, 0.3, 0.062),
            (0.02, 0.4, 0.088),
            (0.045, 0.5, 0.104),
            (0.03, 0.6, 0.092),
            (-0.015, 0.69, 0.066),
            (-0.03, 0.77, 0.055),
            (-0.005, 0.845, 0.06),
            (0.05, 0.87, 0.056),
            (0.09, 0.855, 0.04),
        ];
        let at = self.stood(spot);
        let tall = spot.size;
        let plinth = 0.16 * tall;
        let own = random01(spot.along as u32);
        let body = [SHELL[1], SHELL[3], SHELL[0]][(own * 3.0) as usize % 3];
        let put = |ahead: f32, up: f32, side: f32| {
            at.transform_point(Vec3::new(side * tall, plinth + up * tall, ahead * tall))
        };
        let line = curve(&LINE.map(|(ahead, up, _)| put(ahead, up, 0.0)), 84);
        let thick = |t: f32| {
            let along = t * (LINE.len() - 1) as f32;
            let k = (along as usize).min(LINE.len() - 2);
            let share = along - k as f32;
            LINE[k]
                .2
                .lerp(LINE[k + 1].2, share * share * (3.0 - 2.0 * share))
                * tall
        };
        let ring = |t: f32| (t * 28.0 * PI).sin().abs().powf(0.6);
        let foot = at.translation - Vec3::Y;
        let plot = self.plot(foot);
        rope(
            &mut plot.solid,
            &line,
            16,
            |t| thick(t) * if t < 0.84 { 0.88 + 0.14 * ring(t) } else { 1.0 },
            |t| nacre(body).shaded(if t < 0.84 { 0.6 + 0.42 * ring(t) } else { 0.95 }),
        );
        // Its muzzle.
        let muzzle = [
            put(0.07, 0.862, 0.0),
            put(0.15, 0.825, 0.0),
            put(0.22, 0.795, 0.0),
        ];
        let flared = |t: f32| tall * (0.036 - 0.03 * t + 0.022 * t * t);
        rope(&mut plot.solid, &curve(&muzzle, 8), 12, flared, |_| {
            nacre(body)
        });
        // Spurs down its back, and its crown.
        for k in (18..70).step_by(4) {
            let (on, next) = (line[k], line[k + 1]);
            let along = (next - on).normalize_or(Vec3::Y);
            let ahead = at.rotation * Vec3::Z;
            let back = (-ahead).reject_from(along).normalize_or(Vec3::Y);
            let from = on + back * 0.8 * thick(k as f32 / 84.0);
            let spur = [from, from + (back * 0.045 + along * 0.02) * tall];
            tube(&mut plot.solid, &spur, 0.014 * tall, 0.002 * tall, gold());
        }
        for spike in 0..7 {
            let lean = (spike as f32 - 3.0) / 3.0;
            let from = put(-0.01, 0.89, 0.028 * lean);
            let to = put(
                -0.05 - 0.02 * lean * lean,
                1.0 - 0.05 * lean * lean,
                0.075 * lean,
            );
            tube(
                &mut plot.solid,
                &[from, to],
                0.012 * tall,
                0.003 * tall,
                gold(),
            );
            ball(&mut plot.solid, to, Vec3::splat(0.008 * tall), 6, gold());
        }
        for side in [1.0, -1.0] {
            let eye = put(0.045, 0.885, side * 0.048);
            ball(&mut plot.solid, eye, Vec3::splat(0.018 * tall), 10, gold());
            let light = put(0.05, 0.886, side * 0.06);
            ball(&mut plot.cool, light, Vec3::splat(0.011 * tall), 8, COOL);
            // A small fin behind its cheek.
            let at = |u: f32, v: f32| {
                let fan = (u - 0.5) * 1.8;
                put(
                    -0.03 - 0.1 * v * fan.cos(),
                    0.8 + 0.09 * v * fan.sin(),
                    side * (0.05 + 0.035 * v),
                )
            };
            let web = |u: f32, _: f32| nacre(body).shaded(0.7 + 0.4 * (u * 5.0 * PI).cos().abs());
            surface(&mut plot.solid, (10, 3), at, web);
            surface(&mut plot.solid, (10, 3), |u, v| at(1.0 - u, v), web);
        }
        // The fin on its back, spread.
        let sail = |u: f32, v: f32| {
            let fan = (u - 0.45) * 2.0;
            let edge = 1.0 - 0.1 * (u * 7.0 * PI).cos().abs();
            put(
                -0.055 - 0.17 * v * fan.cos() * edge,
                0.53 + 0.05 * (1.0 - v) * fan + 0.19 * v * fan.sin() * edge,
                0.004 * (u * 7.0 * PI).sin(),
            )
        };
        let web = |u: f32, v: f32| {
            let ray = (u * 7.0 * PI).cos().abs();
            nacre(body)
                .mixed(Color::srgb(0.25, 0.55, 0.6), 0.7 * v)
                .shaded(0.65 + 0.4 * ray)
        };
        surface(&mut plot.solid, (28, 5), sail, web);
        surface(&mut plot.solid, (28, 5), |u, v| sail(1.0 - u, v), web);
        // Its plinth, lit round its foot.
        let steps = [
            (0.2, -0.12),
            (0.19, 0.03),
            (0.15, 0.035),
            (0.13, 0.07),
            (0.13, 0.135),
            (0.16, 0.15),
            (0.16, 0.19),
            (0.0, 0.19),
        ];
        let steps = steps.map(|(far, up)| (far * tall, up * tall));
        turned(&mut plot.solid, foot, &steps, 8, |k| match k {
            4 | 5 => gold(),
            _ => nacre(PEARL),
        });
        let light = [(0.133 * tall, 0.085 * tall), (0.133 * tall, 0.12 * tall)];
        turned(&mut plot.warm, foot, &light, 8, |_| WARM);
        self.taken.push((foot.xz(), 0.3 * tall));
    }

    /// A galleon on its side, `size` metres long, its planks stove in.
    pub(super) fn wreck(&mut self, spot: &Spot) {
        const FRAMES: usize = 18;
        const STRAKES: usize = 9;
        let mut at = self.stood(spot);
        at.rotate_local_y(PI / 2.0);
        at.rotate_local_z(0.5);
        at.rotate_local_x(-0.05);
        let long = spot.size;
        at.translation += Vec3::Y * 0.09 * long;
        let random = |n: u32| random01(spot.along as u32 * 5 + n);
        // Its side at a share of its length, `t` from its keel to its rail.
        let side = |v: f32, t: f32, way: f32| {
            let along = 2.0 * v - 1.0;
            let half = 0.135 * long * (1.0 - along.abs().powf(3.2)).max(0.0).powf(0.55);
            let turn = t * PI / 2.0 * 1.12;
            let rail = 0.13 + 0.09 * along * along + 0.05 * (-along - 0.45).max(0.0);
            let keel = 0.075 * long * (1.0 - 0.35 * along.abs().powi(3));
            let out = half * turn.sin().max(0.0).powf(0.75);
            let up = -keel + (keel + rail * long) * (1.0 - turn.min(PI / 2.0).cos()).powf(0.85);
            Vec3::new(way * out, up, along * long / 2.0)
        };
        let wood = |light: f32| stone(TIMBER).shaded(light);
        let plot = self.plot(at.translation);
        for way in [1.0, -1.0] {
            for frame in 0..FRAMES {
                let v = (frame as f32 + 0.7) / (FRAMES as f32 + 0.4);
                let top = 0.7 + 0.3 * random(frame as u32 + 30);
                let line: Vec<Vec3> = (0..=8)
                    .map(|k| at.transform_point(side(v, top * k as f32 / 8.0, way) * 0.965))
                    .collect();
                tube(
                    &mut plot.solid,
                    &line,
                    0.011 * long,
                    0.008 * long,
                    wood(0.8),
                );
            }
            for strake in 0..STRAKES {
                let (low, high) = (
                    strake as f32 / STRAKES as f32,
                    (strake as f32 + 0.93) / STRAKES as f32,
                );
                // (Its planks, each some frames long, the more of them gone
                // the higher up and the nearer its middle.)
                for plank in 0..7 {
                    let n = (strake * 7 + plank) as u32 * 3 + (way > 0.0) as u32 * 401;
                    let (from, to) = (plank as f32 / 7.0, (plank as f32 + 0.985) / 7.0);
                    let middle = 1.0 - (from + to - 1.0).abs();
                    let gone = 0.12 + 0.5 * high * middle * if way > 0.0 { 1.4 } else { 0.6 };
                    if random(n + 90) < gone {
                        continue;
                    }
                    let sprung = 1.0 + 0.012 * random(n + 91);
                    let light = 0.7 + 0.5 * random(n + 92);
                    let face = |u: f32, v: f32| {
                        let on = side(from.lerp(to, v), low.lerp(high, u), way) * sprung;
                        at.transform_point(on)
                    };
                    surface(&mut plot.solid, (2, 5), face, |_, _| wood(light));
                    let back = |u: f32, v: f32| face(1.0 - u, v);
                    surface(&mut plot.solid, (2, 5), back, |_, _| wood(0.7 * light));
                }
            }
        }
        // Its keel and its stem, its deck's beams, its rail.
        let keel: Vec<Vec3> = (0..=20)
            .map(|k| at.transform_point(side(k as f32 / 20.0, 0.0, 1.0)))
            .collect();
        tube(
            &mut plot.solid,
            &keel,
            0.016 * long,
            0.016 * long,
            wood(0.9),
        );
        for beam in 0..12 {
            if random(beam + 500) < 0.3 {
                continue;
            }
            let v = 0.14 + 0.06 * beam as f32;
            let line = [1.0, -1.0].map(|way| at.transform_point(side(v, 0.86, way)));
            tube(
                &mut plot.solid,
                &line,
                0.008 * long,
                0.008 * long,
                wood(0.85),
            );
        }
        for way in [1.0, -1.0] {
            for (from, to) in [(0.02, 0.3), (0.62, 0.98)] {
                let rail: Vec<Vec3> = (0..=10)
                    .map(|k| {
                        let v: f32 = from + (to - from) * k as f32 / 10.0;
                        at.transform_point(side(v, 1.0, way))
                    })
                    .collect();
                tube(
                    &mut plot.solid,
                    &rail,
                    0.009 * long,
                    0.009 * long,
                    wood(1.1),
                );
            }
        }
        // The stern's gallery, its windows dark but for one.
        let stern = at.transform_point(Vec3::new(0.0, 0.14 * long, -0.475 * long));
        let castle = at.with_translation(stern);
        block(
            &mut plot.solid,
            castle,
            Vec3::new(0.17, 0.12, 0.1) * long,
            wood(0.9),
        );
        for k in 0..4 {
            let x = (k as f32 - 1.5) * 0.04;
            let pane = at.transform_point(Vec3::new(x, 0.15, -0.528) * long);
            let size = Vec3::new(0.026, 0.045, 0.006) * long;
            let pane = at.with_translation(pane);
            match k {
                2 => block(&mut plot.cool, pane, size, COOL),
                _ => block(&mut plot.solid, pane, size, gold()),
            }
        }
        // Its masts: one stands, broken; one has come down over its side.
        let point = |x: f32, y: f32, z: f32| at.transform_point(Vec3::new(x, y, z) * long);
        for (line, thick) in [
            (vec![point(0.0, -0.05, 0.12), point(0.0, 0.62, 0.09)], 0.013),
            (
                vec![point(0.0, -0.05, -0.16), point(0.0, 0.33, -0.17)],
                0.012,
            ),
            (
                vec![point(-0.05, 0.2, -0.17), point(0.36, 0.2, -0.3)],
                0.011,
            ),
            (vec![point(0.0, 0.12, 0.44), point(0.0, 0.27, 0.72)], 0.009),
            (vec![point(-0.17, 0.42, 0.1), point(0.19, 0.46, 0.1)], 0.007),
        ] {
            tube(
                &mut plot.solid,
                &line,
                thick * long,
                0.6 * thick * long,
                wood(1.0),
            );
        }
        // What is left of a sail.
        let cloth = |u: f32, v: f32| {
            let torn = 1.0 - 0.3 * (u * 17.0).sin().abs();
            point(
                0.13 - 0.27 * u,
                0.44 - 0.2 * v * torn,
                0.1 + 0.04 * (PI * v).sin() * (PI * u).sin(),
            )
        };
        let canvas = |_: f32, v: f32| stone(Color::srgb(0.6, 0.58, 0.48)).shaded(1.0 - 0.3 * v);
        surface(&mut plot.solid, (12, 5), cloth, canvas);
        surface(&mut plot.solid, (12, 5), |u, v| cloth(1.0 - u, v), canvas);
        self.taken.push((at.translation.xz(), 0.52 * long));
        self.crusted(at.translation, 0.5 * long, spot.along as u32);
    }

    /// Coral come to live round something on the floor.
    fn crusted(&mut self, middle: Vec3, far: f32, seed: u32) {
        for k in 0..12 {
            let random = |n: u32| random01(seed * 3 + k * 7 + n);
            let at = middle + round(TAU * random(0), far * (0.35 + 0.7 * random(1)));
            let spot = self.on_the_floor(at.xz());
            if self.clear(spot.xz(), 3.0) {
                self.coral(spot, 1.2 + 2.6 * random(2), seed + k * 31);
            }
        }
    }

    /// A submarine on the floor, `size` metres long, broken in two.
    pub(super) fn submarine(&mut self, spot: &Spot) {
        let mut at = self.stood(spot);
        at.rotate_local_y(PI / 2.0);
        let long = spot.size;
        let wide = 0.062 * long;
        let hull = [
            (0.0, 0.0),
            (0.16, 0.02),
            (0.42, 0.12),
            (0.82, 0.28),
            (1.0, 0.45),
            (1.0, 0.7),
            (0.92, 0.86),
            (0.62, 0.96),
            (0.0, 1.0),
        ];
        let section = |v: f32, from: f32, to: f32| {
            // (Closed at the break.)
            let v = from.lerp(to, v);
            let far = (0..=40)
                .map(|k| outline(&hull, k as f32 / 40.0))
                .min_by(|a, b| (a.y - v).abs().total_cmp(&(b.y - v).abs()))
                .map_or(0.0, |on| on.x);
            Section {
                middle: Vec3::new(0.0, 0.0, (v - 0.5) * long),
                side: far * wide,
                up: 1.12 * far * wide,
                down: far * wide,
            }
        };
        let rusty = |u: f32, v: f32| {
            let run = (u * 47.0).sin() * (v * 31.0 + u * 9.0).sin();
            let seam = if (v * 24.0).fract() < 0.05 { 0.7 } else { 1.0 };
            stone(IRON)
                .mixed(RUST, 0.25 + 0.6 * run.max(0.0))
                .shaded(seam)
        };
        let up = Vec3::Y * 0.72 * wide;
        let (mut stern, mut bow) = (at, at);
        stern.translation += up + at.rotation * Vec3::new(0.1 * wide, 0.0, -0.5 * wide);
        stern.rotate_local_z(0.28);
        stern.rotate_local_x(0.045);
        bow.translation += up + at.rotation * Vec3::new(0.5 * wide, 0.0, 0.5 * wide);
        bow.rotate_local_y(0.16);
        bow.rotate_local_z(-0.12);
        bow.rotate_local_x(-0.05);
        const BREAK: f32 = 0.57;
        let plot = self.plot(at.translation);
        for (half, from, to) in [(stern, 0.0, BREAK), (bow, BREAK, 1.0)] {
            lofted(
                &mut plot.solid,
                (24, 26),
                half,
                |v| section(v, from, to),
                rusty,
            );
            // The dark in its broken end, and torn plates round it.
            let end = section(BREAK, 0.0, 1.0);
            let middle = half.transform_point(end.middle);
            let facing = half.rotation * if from == 0.0 { Vec3::Z } else { Vec3::NEG_Z };
            for k in 0..24 {
                let edge = |k: usize| {
                    let way = Vec2::from_angle(TAU * k as f32 / 24.0) * wide;
                    half.transform_point(end.middle + Vec3::new(way.x, 1.05 * way.y, 0.0))
                };
                let told = stone(IRON).told;
                let corners = [middle - facing * 0.4 * wide, edge(k), edge(k + 1)];
                let dark = Color::srgb(0.03, 0.04, 0.05);
                (plot.solid).triangle(corners.map(|at| (at, told)), facing, dark);
                let rag = random01(k as u32 * 3 + from.to_bits() % 91) * 0.5 * wide;
                let torn = [edge(k), edge(k + 1), edge(k) + facing * rag];
                let torn = torn.map(|at| (at, told));
                (plot.solid).triangle(torn, edge(k) - middle, RUST);
                (plot.solid).triangle(torn, middle - edge(k), RUST);
            }
        }
        // Its tower and its deck, on the stern's half; its screw and fins.
        let tower = |v: f32| {
            let lean = 1.0 - 0.1 * v;
            (v * 2.3 * wide, lean)
        };
        surface(
            &mut plot.solid,
            (24, 5),
            |u, v| {
                let (high, lean) = tower(v);
                let way = Vec2::from_angle(TAU * u);
                let shape = Vec3::new(way.x * 0.42, 0.0, way.y * 1.35) * lean * wide;
                stern.transform_point(shape + Vec3::new(0.0, 0.85 * wide + high, -0.02 * long))
            },
            |u, v| rusty(u, 0.3 * v).shaded(1.15),
        );
        let lid = stern.transform_point(Vec3::new(0.0, 0.85 * wide + 2.3 * wide, -0.02 * long));
        ball(
            &mut plot.solid,
            lid,
            Vec3::new(0.6, 0.12, 0.6) * wide,
            10,
            stone(IRON),
        );
        for (x, high) in [(-0.35, 1.7), (0.1, 1.2), (0.4, 2.0)] {
            let foot = Vec3::new(0.0, 3.0 * wide, -0.02 * long + x * wide);
            let line = [foot, foot + Vec3::Y * high * wide].map(|on| stern.transform_point(on));
            tube(
                &mut plot.solid,
                &line,
                0.07 * wide,
                0.05 * wide,
                stone(IRON),
            );
        }
        let deck = stern.transform_point(Vec3::new(0.0, 1.13 * wide, -0.04 * long));
        block(
            &mut plot.solid,
            stern.with_translation(deck),
            Vec3::new(0.7 * wide, 0.14 * wide, 0.42 * long),
            stone(TIMBER),
        );
        for fin in 0..4 {
            let turn = Quat::from_rotation_z(PI / 2.0 * fin as f32);
            let middle = turn * (Vec3::X * 0.85 * wide) - Vec3::Z * 0.43 * long;
            let fin = Transform {
                translation: stern.transform_point(middle),
                rotation: stern.rotation * turn,
                ..default()
            };
            let size = Vec3::new(1.2, 0.1, 0.9) * wide;
            block(&mut plot.solid, fin, size, stone(RUST));
        }
        for blade in 0..5 {
            let turn = Quat::from_rotation_z(TAU * blade as f32 / 5.0);
            let screw = Transform {
                translation: stern
                    .transform_point(turn * (Vec3::X * 0.42 * wide) - Vec3::Z * 0.497 * long),
                rotation: stern.rotation * turn * Quat::from_rotation_x(0.6),
                ..default()
            };
            block(
                &mut plot.solid,
                screw,
                Vec3::new(0.75, 0.07, 0.4) * wide,
                gold(),
            );
        }
        self.taken.push((at.translation.xz(), 0.55 * long));
        self.crusted(at.translation, 0.4 * long, spot.along as u32);
    }
}
