//! What the people of Atlantis built: their towers, of three kinds, and
//! their houses, grown as shells do; the palace; the domes and the bubbles of
//! air; the arches, the lamps and the columns of their roads; and the
//! platforms of the harbour, and its boats.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::looks::{gold, nacre, stone};
use super::{Boat, Bubble, COOL, Dome, GLASS, Palace, Quay, WARM, Yard};
use crate::game::shapes::{Paint, ball, block, curve, outline, rope, surface, tube, turned};
use motorust_engine::geometry::random01;

pub(super) const PEARL: Color = Color::srgb(0.86, 0.85, 0.8);
pub(super) const SHELL: [Color; 5] = [
    Color::srgb(0.87, 0.83, 0.75),
    Color::srgb(0.7, 0.82, 0.82),
    Color::srgb(0.86, 0.71, 0.68),
    Color::srgb(0.56, 0.72, 0.76),
    Color::srgb(0.74, 0.7, 0.82),
];
/// The scales of their roofs.
const ROOF: [Color; 3] = [
    Color::srgb(0.16, 0.42, 0.46),
    Color::srgb(0.2, 0.33, 0.52),
    Color::srgb(0.42, 0.26, 0.42),
];
/// The dark behind a window.
const DARK: Color = Color::srgb(0.07, 0.12, 0.15);

/// How far past the track's walls a bubble's door is (m), how high its middle
/// is over the track, and how thick its ribs are.
const DOOR: f32 = 5.6;
const DOOR_UP: f32 = 2.0;
const RIB: f32 = 0.5;
/// How many ribs a bubble has round it, and a dome each way round.
const RIBS: usize = 12;
const DOME_RIBS: usize = 9;
/// The outline of a tower of lanterns, from its foot up: how far out, as a
/// share of its height, and how high.
const LANTERNS: [(f32, f32); 13] = [
    (0.19, 0.0),
    (0.115, 0.05),
    (0.085, 0.14),
    (0.09, 0.24),
    (0.155, 0.33),
    (0.2, 0.41),
    (0.175, 0.49),
    (0.1, 0.55),
    (0.105, 0.62),
    (0.125, 0.68),
    (0.075, 0.76),
    (0.03, 0.86),
    (0.0, 1.0),
];
/// How far past the walls an arch's feet are, how high it is, and how thick
/// its foot (m).
const ARCH: (f32, f32, f32) = (4.2, 19.0, 1.0);
/// The way in through the water: how high its middle is over the track, how
/// far out the ring round it is, how thick, and how long its shell's ribs are
/// (m).
const GATE: (f32, f32, f32, f32) = (4.0, 17.4, 1.5, 15.0);
/// How far past the walls a pearl stands, how high, and how big it is (m).
const PEARL_AT: (f32, f32, f32) = (0.9, 2.6, 0.42);
/// How far under the track its columns' tops are, and how wide they are (m).
const COLUMN: (f32, f32) = (1.4, 2.3);

/// `out` metres from an upright line, `turn` (rad) round it.
pub(super) fn round(turn: f32, out: f32) -> Vec3 {
    Vec3::new(turn.cos() * out, 0.0, turn.sin() * out)
}

fn picked<const N: usize>(of: [Color; N], chance: f32) -> Color {
    of[(chance * N as f32) as usize % N]
}

impl Yard<'_> {
    /// A window: a pane of light with a round head, in a dark frame, its
    /// middle at `at` on a wall that faces `out`, `size` metres wide and high.
    fn window(&mut self, at: Vec3, out: Vec3, size: Vec2) {
        let across = Vec3::Y.cross(out).normalize_or(Vec3::X);
        let up = out.cross(across);
        let mut pane = |lift: f32, grown: f32, lit: bool| {
            let half = size / 2.0 + Vec2::splat(grown);
            let corner = |x: f32, y: f32| {
                (
                    at + out * lift + across * x * half.x + up * y * half.y,
                    nacre(DARK).told,
                )
            };
            let plot = self.plot(at);
            let (mesh, color) = match lit {
                true => (&mut plot.warm, WARM),
                false => (&mut plot.solid, DARK),
            };
            for corners in [
                [(-1.0, -1.0), (1.0, -1.0), (1.0, 0.35), (-1.0, 0.35)],
                [(-1.0, 0.35), (1.0, 0.35), (0.5, 0.9), (-0.5, 0.9)],
            ] {
                mesh.quad(corners.map(|(x, y)| corner(x, y)), out, color);
            }
        };
        pane(0.04, 0.12 * size.x, false);
        pane(0.1, 0.0, true);
    }

    /// A row of windows round an upright line from `foot`, on a wall `at`
    /// says how far out and how high, leaning by `slope` up.
    fn windows(&mut self, foot: Vec3, at: Vec2, slope: f32, size: Vec2, count: usize, turn: f32) {
        for window in 0..count {
            let way = round(TAU * (window as f32 + turn) / count as f32, 1.0);
            let out = (way + Vec3::Y * slope).normalize();
            self.window(foot + way * at.x + Vec3::Y * at.y, out, size);
        }
    }

    /// A tower from `foot`, `tall` metres high and so many times as wide as
    /// most, one of many by `kind` (0 to 1).
    pub(super) fn tower(&mut self, foot: Vec3, tall: f32, wide: f32, kind: f32) {
        let own = (kind * 97.0).fract();
        let shell = picked(SHELL, (kind * 31.0).fract());
        match kind {
            _ if kind < 0.38 => self.spire(foot, tall, wide, shell, own),
            _ if kind < 0.72 => self.lanterns(foot, tall, wide, shell, own),
            _ => self.tulip(foot, tall, wide, shell, own),
        }
    }

    /// A tower like an auger shell: whorl over whorl, narrower and closer up
    /// to its tip, a thread of gold where they meet and windows round them.
    pub(super) fn spire(&mut self, foot: Vec3, tall: f32, wide: f32, shell: Color, own: f32) {
        const TURNS: f32 = 6.0;
        const SHARE: f32 = 0.6;
        let across = 24;
        let up = if tall > 60.0 { 84 } else { 52 };
        // How many turns it has made at each height, and how far out it is.
        let turned = |t: f32| TURNS * (1.0 - (1.0 - t).max(0.0).powf(SHARE));
        let out = |t: f32| 0.205 * tall * wide * (1.0 - t).max(0.0).powf(0.92);
        let belly = |u: f32, t: f32| {
            let b = (turned(t) - u + own).rem_euclid(1.0);
            (PI * b).sin().max(0.0).powf(0.55)
        };
        let at = |u: f32, t: f32| {
            let far = out(t) * (0.7 + 0.36 * belly(u, t));
            foot + round(TAU * u, far) + Vec3::Y * tall * t
        };
        let tip = shell.mix(&picked(ROOF, own), 0.75);
        let plot = self.plot(foot);
        surface(&mut plot.solid, (across, up), at, |u, t| {
            // (Darker down in its seams, and towards its tip in the colour
            // of the roofs.)
            nacre(shell)
                .mixed(tip, ((t - 0.35) * 1.5).clamp(0.0, 1.0) * 0.8)
                .shaded(0.55 + 0.45 * belly(u, t))
        });
        // Along its seam.
        let steps = 110;
        let line: Vec<Vec3> = (3..steps - 4)
            .map(|k| {
                let t = k as f32 / steps as f32;
                let turn = TAU * (turned(t) + own);
                foot + round(turn, 0.735 * out(t)) + Vec3::Y * tall * t
            })
            .collect();
        rope(
            &mut plot.solid,
            &line,
            5,
            |along| 0.011 * tall * (1.0 - 0.75 * along),
            |_| gold(),
        );
        ball(
            &mut plot.cool,
            foot + Vec3::Y * tall,
            Vec3::splat(0.014 * tall),
            8,
            COOL,
        );
        // Its windows, on the bellies of the lower whorls.
        let mut t = 0.1;
        while t < 0.72 {
            let u = turned(t) + own - 0.5;
            let way = round(TAU * u, 1.0);
            let size = Vec2::new(0.32, 0.56) * out(t) * 0.5;
            let spot = foot + way * out(t) * 1.058 + Vec3::Y * tall * t;
            self.window(spot, (way + 0.12 * Vec3::Y).normalize(), size);
            t += 0.021 + 0.012 * (1.0 - t);
        }
        self.door(foot, 0.21 * tall * wide, tall, own);
    }

    /// A door at the foot of a tower `out` metres wide there: a porch of
    /// gold, lit.
    fn door(&mut self, foot: Vec3, out: f32, tall: f32, own: f32) {
        let way = round(TAU * own, 1.0);
        let across = Vec3::Y.cross(way);
        let (half, high) = (0.035 * tall, 0.1 * tall);
        let at = foot + way * (out * 0.96);
        let line: Vec<Vec3> = (0..=10)
            .map(|k| {
                let turn = PI * k as f32 / 10.0;
                at + across * half * turn.cos() + Vec3::Y * high * turn.sin().max(0.0).powf(0.6)
            })
            .collect();
        let plot = self.plot(foot);
        tube(&mut plot.solid, &line, 0.011 * tall, 0.011 * tall, gold());
        let middle = foot + way * (out * 0.93) + Vec3::Y * 0.45 * high;
        self.window(middle, way, Vec2::new(1.7 * half, 0.86 * high));
    }

    /// A tower of two lanterns, fluted, one over the other, a gallery round
    /// each and a tall roof of scales.
    fn lanterns(&mut self, foot: Vec3, tall: f32, wide: f32, shell: Color, own: f32) {
        const FLUTES: f32 = 12.0;
        let line = |t: f32| {
            let at = outline(&LANTERNS, t);
            Vec2::new(at.x * wide, at.y) * tall
        };
        let roof = picked(ROOF, own);
        let plot = self.plot(foot);
        surface(
            &mut plot.solid,
            (36, 44),
            |u, t| {
                let at = line(t);
                let flute = 1.0 + 0.045 * (TAU * u * FLUTES).cos() * (PI * t * 1.2).sin().max(0.0);
                foot + round(TAU * u, at.x * flute) + Vec3::Y * at.y
            },
            |u, t| {
                let high = line(t).y / tall;
                let flute = 0.9 + 0.1 * (TAU * u * FLUTES).cos();
                let under = 1.0
                    - 0.45
                        * ((high - 0.14) / 0.2).clamp(0.0, 1.0)
                        * (1.0 - ((high - 0.34) / 0.05).clamp(0.0, 1.0));
                match high > 0.7 {
                    true => nacre(roof).shaded(0.8 + 0.35 * (t * 90.0).sin().abs()),
                    false => nacre(shell).shaded(flute * under),
                }
            },
        );
        // Its galleries: a hoop, a rail over it and its posts.
        for (at, far) in [(0.41, 0.212), (0.545, 0.118), (0.7, 0.13)] {
            let hoop = |far: f32, high: f32| -> Vec<Vec3> {
                (0..=28)
                    .map(|k| foot + round(TAU * k as f32 / 28.0, far) + Vec3::Y * high)
                    .collect()
            };
            let (far, high) = (far * tall * wide, at * tall);
            let thick = 0.008 * tall;
            tube(&mut plot.solid, &hoop(far, high), thick, thick, gold());
            let rail = 0.03 * tall;
            let light = 0.35 * thick;
            tube(
                &mut plot.solid,
                &hoop(far, high + rail),
                light,
                light,
                gold(),
            );
            for post in 0..14 {
                let foot = foot + round(TAU * post as f32 / 14.0, far) + Vec3::Y * high;
                tube(
                    &mut plot.solid,
                    &[foot, foot + Vec3::Y * rail],
                    light,
                    light,
                    gold(),
                );
            }
        }
        let tip = foot + Vec3::Y * tall;
        ball(&mut plot.cool, tip, Vec3::splat(0.015 * tall), 8, COOL);
        for (far, high, slope, size, count) in [
            (0.196, 0.445, 0.35, Vec2::new(0.05, 0.075), 12),
            (0.178, 0.355, -0.6, Vec2::new(0.036, 0.05), 12),
            (0.119, 0.645, -0.25, Vec2::new(0.034, 0.062), 9),
            (0.094, 0.2, 0.0, Vec2::new(0.022, 0.045), 5),
        ] {
            let at = Vec2::new(far * wide, high) * tall;
            self.windows(foot, at, slope, size * tall, count, own);
        }
        self.door(foot, 0.115 * tall * wide, tall, own);
    }

    /// A tower like a flower: a slim stalk, and at its top a cup of petals
    /// open round a lit bud.
    fn tulip(&mut self, foot: Vec3, tall: f32, wide: f32, shell: Color, own: f32) {
        const PETALS: usize = 7;
        let profile = [
            (0.16, 0.0),
            (0.08, 0.06),
            (0.052, 0.2),
            (0.045, 0.4),
            (0.06, 0.52),
            (0.12, 0.6),
            (0.1, 0.66),
            (0.0, 0.67),
        ];
        let plot = self.plot(foot);
        surface(
            &mut plot.solid,
            (28, 22),
            |u, t| {
                let at = outline(&profile, t) * tall;
                let rib = 1.0 + 0.07 * (TAU * u * PETALS as f32).cos();
                foot + round(TAU * u, at.x * wide * rib) + Vec3::Y * at.y
            },
            |u, t| nacre(shell).shaded(0.82 + 0.16 * (TAU * u * PETALS as f32).cos() - 0.15 * t),
        );
        for petal in 0..PETALS {
            let turn = TAU * (petal as f32 + own) / PETALS as f32;
            // Out, up and in again, narrowing to its tip, hollow.
            let at = |u: f32, v: f32| {
                let side = 2.0 * u - 1.0;
                let half = 0.5 * TAU / PETALS as f32 * (1.16 - 0.95 * v.powi(3));
                let out = 0.1 + 0.17 * (PI * (0.08 + 0.62 * v)).sin();
                let hollow = 1.0 - 0.13 * side * side;
                let high = 0.58 + 0.34 * v - 0.05 * side * side * v;
                foot + round(turn + side * half, out * hollow * tall * wide.min(1.15))
                    + Vec3::Y * high * tall
            };
            let edge = shell.mix(&picked(ROOF, own), 0.8);
            let paint = |u: f32, v: f32| {
                let vein = ((2.0 * u - 1.0) * 9.0).cos();
                nacre(shell).mixed(edge, v * v).shaded(0.9 + 0.1 * vein)
            };
            surface(&mut plot.solid, (8, 10), at, paint);
            // (And its inside.)
            surface(
                &mut plot.solid,
                (8, 10),
                |u, v| at(1.0 - u, v) * 1.0,
                |u, v| paint(u, v).shaded(0.72),
            );
            let rim: Vec<Vec3> = (0..=12)
                .map(|k| {
                    let (u, v) = match k {
                        0..=4 => (0.0, 0.6 + 0.1 * k as f32),
                        5..=7 => (0.25 * (k - 4) as f32, 1.0),
                        _ => (1.0, 1.0 - 0.1 * (k - 8) as f32),
                    };
                    at(u, v)
                })
                .collect();
            tube(&mut plot.solid, &rim, 0.005 * tall, 0.005 * tall, gold());
        }
        // The bud, and the light in it.
        let bud = foot + Vec3::Y * 0.7 * tall;
        ball(
            &mut plot.warm,
            bud,
            Vec3::new(0.075, 0.13, 0.075) * tall,
            12,
            WARM,
        );
        let spike = [bud, foot + Vec3::Y * tall];
        tube(&mut plot.solid, &spike, 0.012 * tall, 0.002 * tall, gold());
        ball(
            &mut plot.cool,
            foot + Vec3::Y * tall,
            Vec3::splat(0.012 * tall),
            8,
            COOL,
        );
        for high in [0.16, 0.26, 0.36] {
            let at = Vec2::new(0.056 * wide, high) * tall;
            self.windows(foot, at, 0.0, Vec2::new(0.02, 0.05) * tall, 4, own + high);
        }
        self.door(foot, 0.1 * tall * wide, tall, own);
    }

    /// A house like a sea urchin's shell, ribbed, `tall` metres high, its
    /// door towards `turn` and round windows either side.
    pub(super) fn house(&mut self, foot: Vec3, tall: f32, turn: f32, kind: f32) {
        const RIBBED: f32 = 10.0;
        let shell = picked(SHELL, kind);
        let roof = picked(ROOF, (kind * 13.0).fract());
        let out = 0.82 * tall;
        let plot = self.plot(foot);
        surface(
            &mut plot.solid,
            (40, 14),
            |u, v| {
                let up = -0.22 + (PI / 2.0 + 0.22) * v;
                let rib = 1.0 + 0.05 * (TAU * u * RIBBED).cos().abs().sqrt() * up.cos();
                foot + round(TAU * u + turn, out * up.cos() * rib) + Vec3::Y * tall * up.sin()
            },
            |u, v| {
                let rib = (TAU * u * RIBBED).cos().abs().sqrt();
                nacre(shell)
                    .mixed(roof, (2.2 * v - 1.1).clamp(0.0, 1.0))
                    .shaded(0.6 + 0.4 * rib)
            },
        );
        let crown = foot + Vec3::Y * tall * 0.97;
        ball(
            &mut plot.cool,
            crown + Vec3::Y * 0.12 * tall,
            Vec3::splat(0.05 * tall),
            8,
            COOL,
        );
        tube(
            &mut plot.solid,
            &[crown - Vec3::Y * 0.1 * tall, crown + Vec3::Y * 0.1 * tall],
            0.09 * tall,
            0.03 * tall,
            gold(),
        );
        // Its porch, out of its wall.
        let way = round(turn, 1.0);
        let across = Vec3::Y.cross(way);
        let porch = |far: f32| -> Vec<Vec3> {
            (0..=10)
                .map(|k| {
                    let at = PI * k as f32 / 10.0;
                    foot + way * far
                        + across * 0.24 * tall * at.cos()
                        + Vec3::Y * 0.52 * tall * at.sin()
                })
                .collect()
        };
        let (near, far) = (porch(0.6 * out), porch(1.12 * out));
        let deep = |u: f32, v: f32| {
            let at = u * 10.0;
            let k = (at as usize).min(9);
            let t = at - k as f32;
            near[k]
                .lerp(near[k + 1], t)
                .lerp(far[k].lerp(far[k + 1], t), 1.0 - v)
        };
        surface(&mut plot.solid, (10, 1), deep, |_, _| nacre(shell));
        tube(&mut plot.solid, &far, 0.035 * tall, 0.035 * tall, gold());
        self.window(
            foot + way * 1.02 * out + Vec3::Y * 0.21 * tall,
            way,
            Vec2::new(0.42, 0.44) * tall,
        );
        for side in [-1.35, -0.75, 0.75, 1.35, PI] {
            let way = round(turn + side, 1.0);
            let slope = 0.45_f32;
            let at = foot + (way * out * slope.cos() * 1.05) + Vec3::Y * tall * slope.sin();
            let facing = (way + 0.5 * Vec3::Y).normalize();
            self.window(at, facing, Vec2::splat(0.2 * tall));
        }
    }

    /// The palace: three terraces on arcades, one over another, six towers
    /// round them bound by flying arches to the great shell in their middle,
    /// and round its foot a crown of scallops.
    pub(super) fn palace(&mut self, palace: &Palace) {
        let tall = palace.height;
        let foot = self.foot(palace.along, palace.lateral);
        let terraces = [(0.36, 0.0, 0.11), (0.27, 0.11, 0.1), (0.18, 0.21, 0.08)];
        for (level, (out, low, high)) in terraces.into_iter().enumerate() {
            let (out, low, high) = (out * tall, low * tall, high * tall);
            let under = if level == 0 { 8.0 } else { 0.0 };
            let wall = [
                (out + 0.02 * tall, low - under),
                (out, low + 0.15 * high),
                (out, low + 0.82 * high),
            ];
            let cornice = [
                (out, low + 0.82 * high),
                (out + 0.018 * tall, low + 0.88 * high),
                (out + 0.018 * tall, low + high),
            ];
            let floor = [(out + 0.018 * tall, low + high), (0.4 * out, low + high)];
            let plot = self.plot(foot);
            turned(&mut plot.solid, foot, &wall, 56, |_| nacre(SHELL[level]));
            turned(&mut plot.solid, foot, &cornice, 56, |_| gold());
            turned(&mut plot.solid, foot, &floor, 56, |_| nacre(PEARL));
            // An arcade round it, pillars between its windows.
            let bays = 34 - 6 * level;
            for bay in 0..bays {
                let turn = TAU * bay as f32 / bays as f32;
                let at = foot + round(turn, out + 0.006 * tall);
                let line = [at + Vec3::Y * low, at + Vec3::Y * (low + 0.84 * high)];
                tube(
                    &mut plot.solid,
                    &line,
                    0.009 * tall,
                    0.007 * tall,
                    nacre(PEARL),
                );
            }
            let size = Vec2::new(0.9 * TAU * out / bays as f32 * 0.55, 0.5 * high);
            let at = Vec2::new(out + 0.002 * tall, low + 0.46 * high);
            self.windows(foot, at, 0.0, size, bays, 0.5);
        }
        // The scallops, open round the foot of the great shell.
        let top = 0.29 * tall;
        for fan in 0..9 {
            let turn = TAU * fan as f32 / 9.0;
            self.scallop(
                foot + round(turn, 0.115 * tall) + Vec3::Y * (top - 0.01 * tall),
                turn,
                0.125 * tall,
                SHELL[fan % 3],
            );
        }
        let middle = foot + Vec3::Y * (top - 0.02 * tall);
        self.spire(middle, tall - top, 0.92, SHELL[0], 0.3);
        for tower in 0..6 {
            let turn = TAU * (tower as f32 + 0.5) / 6.0;
            let odd = tower % 2 == 1;
            let (far, low) = if odd { (0.225, 0.21) } else { (0.31, 0.11) };
            let high = if odd { 0.42 } else { 0.36 };
            let at = foot + round(turn, far * tall) + Vec3::Y * low * tall;
            let kind = if odd { 0.45 } else { 0.8 } + 0.02 * tower as f32;
            self.tower(at, high * tall, 0.8, kind);
            // Its flying arch, to the great shell.
            let from = at + Vec3::Y * 0.5 * high * tall - round(turn, 0.05 * high * tall);
            let to = foot + round(turn, 0.09 * tall) + Vec3::Y * 0.52 * tall;
            let peak = from.lerp(to, 0.55) + Vec3::Y * 0.055 * tall;
            let line = curve(&[from, peak, to], 14);
            let plot = self.plot(foot);
            tube(
                &mut plot.solid,
                &line,
                0.011 * tall,
                0.008 * tall,
                nacre(PEARL),
            );
            let under: Vec<Vec3> = line.iter().map(|&at| at - 0.012 * tall * Vec3::Y).collect();
            tube(&mut plot.solid, &under, 0.004 * tall, 0.004 * tall, gold());
        }
        self.taken.push((foot.xz(), 0.42 * tall));
    }

    /// A scallop's shell standing on its hinge at `foot`, hollow towards
    /// `turn`, `tall` metres high.
    pub(super) fn scallop(&mut self, foot: Vec3, turn: f32, tall: f32, shell: Color) {
        const RAYS: f32 = 9.0;
        let (out, across) = (round(turn, 1.0), round(turn + PI / 2.0, 1.0));
        let at = |u: f32, v: f32| {
            let fan = (2.0 * u - 1.0) * 1.12;
            let ray = 1.0 + 0.05 * (fan * RAYS * PI / 1.12).cos().abs();
            let far = v * ray * (1.0 - 0.1 * fan * fan);
            let lean = 0.16 + 0.42 * v * v;
            foot + across * fan.sin() * far * tall
                + Vec3::Y * fan.cos() * far * tall
                + out * (lean * v + 0.03 * (fan * RAYS * PI / 1.12).cos() * v) * tall
        };
        let paint = |u: f32, v: f32| {
            let ray = ((2.0 * u - 1.0) * RAYS * PI).cos().abs();
            nacre(shell)
                .mixed(Color::srgb(0.85, 0.5, 0.42), 0.35 * (1.0 - v))
                .shaded(0.62 + 0.38 * ray)
        };
        let plot = self.plot(foot);
        surface(&mut plot.solid, (36, 8), at, paint);
        surface(&mut plot.solid, (36, 8), |u, v| at(1.0 - u, v), paint);
        let rim: Vec<Vec3> = (0..=36).map(|k| at(k as f32 / 36.0, 1.0)).collect();
        tube(&mut plot.solid, &rim, 0.012 * tall, 0.012 * tall, gold());
    }

    /// A platform of the harbour: its wall on an arcade, banded with gold,
    /// and its floor of pearl in rings.
    pub(super) fn quay(&mut self, quay: &Quay) {
        const SIDES: usize = 56;
        let (foot, radius, top) = (quay.center.extend(0.0).xzy(), quay.radius, quay.height);
        let plot = self.plot(foot);
        let wall = [
            (radius + 5.0, top - 34.0),
            (radius + 0.5, top - 9.0),
            (radius, top - 2.6),
        ];
        turned(&mut plot.solid, foot, &wall, SIDES, |_| nacre(SHELL[1]));
        let edge = [
            (radius, top - 2.6),
            (radius + 0.9, top - 2.2),
            (radius + 0.9, top - 0.5),
            (radius + 0.4, top),
        ];
        turned(&mut plot.solid, foot, &edge, SIDES, |_| gold());
        let floor =
            [1.0, 0.93, 0.9, 0.7, 0.45, 0.42, 0.2, 0.0].map(|share| (share * (radius + 0.4), top));
        turned(&mut plot.solid, foot, &floor, SIDES, |k| match k {
            1 | 4 => gold(),
            2 | 5 => nacre(SHELL[1]),
            _ => nacre(PEARL),
        });
        // Ribs down its wall, and windows between them.
        let ribs = 20;
        for rib in 0..ribs {
            let out = round(TAU * rib as f32 / ribs as f32, 1.0);
            let line = wall.map(|(far, up)| foot + out * (far + 0.1) + Vec3::Y * up);
            tube(&mut plot.solid, &line, 1.3, 0.8, nacre(PEARL));
        }
        let at = Vec2::new(radius + 0.4, top - 5.6);
        self.windows(foot, at, 0.0, Vec2::new(0.16 * radius, 3.6), ribs, 0.5);
    }

    /// A boat of the harbour, moored.
    pub(super) fn boat(&mut self, boat: &Boat) {
        let at = Transform::from_xyz(boat.at.x, self.surface + 0.3, boat.at.y)
            .with_rotation(Quat::from_rotation_y(boat.heading));
        let (long, wide) = (13.0, 2.1);
        let hull = |u: f32, v: f32| {
            let along = 2.0 * v - 1.0;
            let round = PI * u;
            let half = wide * (1.0 - along.abs().powf(2.6)).max(0.0).powf(0.6);
            let sheer = 0.9 + 1.5 * along * along;
            let deep = 1.3 * (1.0 - along * along * along * along);
            at.transform_point(Vec3::new(
                half * round.cos(),
                sheer - (sheer + deep) * round.sin().max(0.0).powf(0.7),
                along * long / 2.0,
            ))
        };
        let shell = picked(SHELL, random01(boat.at.x.abs() as u32));
        let plot = self.plot(at.translation);
        let boards = |u: f32, _: f32| stone(shell).shaded(0.75 + 0.25 * (u * 40.0).sin().abs());
        surface(&mut plot.solid, (14, 18), hull, boards);
        surface(&mut plot.solid, (14, 18), |u, v| hull(1.0 - u, v), boards);
        for u in [0.0, 1.0] {
            let rail: Vec<Vec3> = (0..=18).map(|k| hull(u, k as f32 / 18.0)).collect();
            tube(&mut plot.solid, &rail, 0.13, 0.13, gold());
        }
        let mast = [Vec3::new(0.0, -0.6, 0.6), Vec3::new(0.0, 11.0, 0.2)];
        let mast = mast.map(|point| at.transform_point(point));
        tube(
            &mut plot.solid,
            &mast,
            0.17,
            0.08,
            stone(Color::srgb(0.45, 0.33, 0.24)),
        );
        // Its sail, furled along its yard.
        let yard: Vec<Vec3> = (0..=10)
            .map(|k| {
                let t = k as f32 / 10.0;
                at.transform_point(Vec3::new(0.25, 3.0 + 7.0 * t, 5.2 - 8.2 * t))
            })
            .collect();
        let furled =
            |along: f32| 0.1 + 0.32 * (PI * along).sin() * (1.0 + 0.3 * (along * 40.0).sin());
        rope(&mut plot.solid, &yard, 7, furled, |_| {
            stone(Color::srgb(0.85, 0.8, 0.68))
        });
        let lamp = at.transform_point(Vec3::new(0.0, 2.7, -6.0));
        ball(&mut plot.warm, lamp, Vec3::splat(0.32), 8, WARM);
    }

    /// A bubble the track goes through, by a door of gold at either end.
    pub(super) fn bubble(&mut self, bubble: &Bubble) {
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
        // From one door to the other, round it.
        const STEPS: usize = 24;
        let point = |along: f32, round: f32| {
            let at = turn.lerp(PI - turn, along);
            let out = left * round.cos() + up * round.sin();
            centre + radius * (-ahead * at.cos() + out * at.sin())
        };
        let plot = self.plot(centre);
        surface(
            &mut plot.glass,
            (56, STEPS),
            |u, v| point(v, TAU * u),
            |_, _| GLASS.into(),
        );
        // Its ribs, leaning one way and the other from door to door.
        for rib in 0..RIBS {
            for lean in [0.55, -0.55] {
                let round = TAU * (rib as f32 + 0.5) / RIBS as f32;
                let line: Vec<Vec3> = (0..=STEPS)
                    .map(|step| {
                        let t = step as f32 / STEPS as f32;
                        point(t, round + lean * (t - 0.5) * PI * 0.5)
                    })
                    .collect();
                let thick = |along: f32| RIB * (0.55 + 0.45 * (2.0 * along - 1.0).powi(2));
                rope(&mut plot.solid, &line, 6, thick, |_| gold());
            }
        }
        // Its doors: a thick hoop, a line of light in it, and beads round it.
        for end in [0.0, 1.0] {
            let hoop = |out: f32| -> Vec<Vec3> {
                (0..=44)
                    .map(|k| {
                        let at = point(end, TAU * k as f32 / 44.0);
                        at + (at - centre).reject_from(ahead).normalize_or(up) * out
                    })
                    .collect()
            };
            tube(&mut plot.solid, &hoop(0.0), 1.0, 1.0, gold());
            tube(&mut plot.solid, &hoop(1.5), 0.55, 0.55, nacre(PEARL));
            tube(&mut plot.warm, &hoop(-1.1), 0.22, 0.22, WARM);
            for (k, at) in hoop(1.7).into_iter().enumerate().take(44) {
                if k % 4 == 0 {
                    ball(&mut plot.cool, at, Vec3::splat(0.62), 8, COOL);
                }
            }
        }
        self.taken.push((centre.xz(), radius));
    }

    /// A dome on the floor, in a lattice of gold, a little town in it.
    pub(super) fn dome(&mut self, dome: &Dome) {
        let foot = self.foot(dome.along, dome.lateral) - 1.0 * Vec3::Y;
        let radius = dome.radius;
        // A little more than half a ball.
        let low = -0.25_f32;
        let point = |up: f32, turn: f32| {
            let up = low.lerp(PI / 2.0, up);
            foot + radius * (round(turn, up.cos()) + Vec3::Y * (up.sin() - low.sin()))
        };
        let plot = self.plot(foot);
        surface(
            &mut plot.glass,
            (44, 16),
            |u, v| point(v, TAU * u),
            |_, _| GLASS.into(),
        );
        for rib in 0..DOME_RIBS {
            for lean in [1.0, -1.0] {
                let turn = TAU * rib as f32 / DOME_RIBS as f32;
                let line: Vec<Vec3> = (0..=16)
                    .map(|step| {
                        let t = step as f32 / 16.0;
                        point(0.94 * t, turn + lean * 1.1 * t)
                    })
                    .collect();
                let thick = |along: f32| radius * (0.013 - 0.007 * along);
                rope(&mut plot.solid, &line, 6, thick, |_| gold());
            }
        }
        // What it stands on: a wall with an arcade, and two steps.
        let step = radius * low.cos();
        let under = -(4.0 + 0.1 * radius);
        let floor = 0.07 * radius;
        let plinth = [
            (step + 0.2 * radius, under),
            (step + 0.16 * radius, 0.012 * radius),
            (step + 0.1 * radius, 0.014 * radius),
            (step + 0.09 * radius, 0.125 * radius),
            (step + 0.12 * radius, 0.14 * radius),
            (step + 0.12 * radius, 0.165 * radius),
            (step + 0.02 * radius, 0.165 * radius),
        ];
        turned(&mut plot.solid, foot, &plinth, 48, |k| match k {
            0 | 1 => nacre(SHELL[1]),
            3 | 4 => gold(),
            _ => nacre(PEARL),
        });
        let inside = [(step + 0.02 * radius, floor), (0.0, floor)];
        turned(&mut plot.solid, foot, &inside, 48, |_| nacre(SHELL[1]));
        let at = Vec2::new(step + 0.095 * radius, 0.07 * radius);
        self.windows(foot, at, 0.0, Vec2::new(0.1, 0.075) * radius, 30, 0.0);
        // Its pinnacle.
        let top = foot + Vec3::Y * radius * (1.0 - low.sin());
        let plot = self.plot(foot);
        let crown = [
            (0.13 * radius, -0.03 * radius),
            (0.09 * radius, 0.0),
            (0.03 * radius, 0.05 * radius),
            (0.0, 0.16 * radius),
        ];
        turned(&mut plot.solid, top, &crown, 16, |_| gold());
        let light = top + 0.17 * radius * Vec3::Y;
        ball(&mut plot.cool, light, Vec3::splat(0.035 * radius), 10, COOL);
        // Its town: the tallest tower in the middle, houses at the edge.
        let ground = foot + Vec3::Y * floor;
        let random = |n: u32| random01(foot.x.abs() as u32 * 7 + n);
        for tower in 0..dome.towers {
            let own = |n: u32| random(tower * 13 + n);
            let (out, tall) = match tower {
                0 => (0.0, 0.92),
                _ => (0.36 + 0.12 * own(0), 0.36 + 0.26 * own(1)),
            };
            let turn = TAU * (tower as f32 + 0.4 * own(2)) / (dome.towers - 1).max(1) as f32;
            self.tower(
                ground + round(turn, out * radius),
                tall * radius,
                1.15,
                own(3),
            );
        }
        let houses = dome.towers + 3;
        for house in 0..houses {
            let own = |n: u32| random(house * 17 + 300 + n);
            let turn = TAU * (house as f32 + 0.5 * own(0)) / houses as f32;
            let at = ground + round(turn, 0.76 * radius);
            self.house(
                at,
                (0.1 + 0.05 * own(1)) * radius,
                turn + PI * own(2),
                own(3),
            );
        }
        self.taken.push((foot.xz(), 1.2 * radius));
    }

    /// An arch over the track at point `index`: two great ribs that meet,
    /// ringed as a horn is, with spurs down their backs, a thread of gold up
    /// them and a lantern hung where they do.
    pub(super) fn arch(&mut self, index: usize) {
        let (past, high, thick) = ARCH;
        let middle = self.track.surface_point(index, 0.0);
        let left = Vec3::Y.cross(self.ahead(index));
        let half = self.track.wall() + past;
        let floor = |side: f32| {
            let at = middle + left * side * half;
            self.terrain.height(at.xz()) - middle.y - 1.0
        };
        const STEPS: usize = 40;
        let lines = [1.0, -1.0].map(|side| {
            let low = floor(side).clamp(-14.0, -1.0);
            let point = |t: f32| {
                let turn = PI / 2.0 * t;
                let out = left * side * half * turn.cos().max(0.0).powf(0.7);
                middle + out + Vec3::Y * high * turn.sin()
            };
            let mut line: Vec<Vec3> = (0..6)
                .map(|k| point(0.0) + Vec3::Y * low * (1.0 - k as f32 / 6.0))
                .collect();
            line.extend((0..=STEPS).map(|k| point(k as f32 / STEPS as f32)));
            line
        });
        let plot = self.plot(middle);
        for line in &lines {
            let rings = |along: f32| 0.88 + 0.12 * (along * 62.0).sin().abs().powf(0.5);
            rope(
                &mut plot.solid,
                line,
                12,
                |along| thick * (1.0 - 0.5 * along) * rings(along),
                |along| nacre(SHELL[0]).shaded(1.35 * rings(along) - 0.35),
            );
            // A thread of gold up it, and the spurs down its back.
            let away = |at: Vec3| {
                let flat = (at - middle).with_y(0.0).normalize_or_zero();
                let up = ((at.y - middle.y) / high).clamp(0.0, 1.0);
                (flat * (1.0 - up * up).max(0.0).sqrt() + Vec3::Y * up).normalize_or(Vec3::Y)
            };
            let inner: Vec<Vec3> = (line.iter())
                .map(|&at| at - away(at) * thick * 0.55)
                .collect();
            tube(&mut plot.solid, &inner, 0.32 * thick, 0.2 * thick, gold());
            for k in (8..line.len() - 6).step_by(5) {
                let (at, out) = (line[k], away(line[k]));
                let on = (line[k + 1] - line[k - 1]).normalize_or(Vec3::Y);
                let long = 2.6 * (1.0 - 0.5 * k as f32 / line.len() as f32);
                let spur = curve(
                    &[
                        at,
                        at + out * 0.6 * long + on * 0.25 * long,
                        at + out * long + on * 0.9 * long,
                    ],
                    5,
                );
                tube(&mut plot.solid, &spur, 0.42 * thick, 0.03, nacre(SHELL[1]));
            }
        }
        let top = middle + Vec3::Y * (high + 0.2);
        self.lantern(top - 0.6 * Vec3::Y, 1.5);
        let plot = self.plot(middle);
        ball(&mut plot.solid, top, Vec3::new(1.0, 0.8, 1.0), 10, gold());
    }

    /// A lantern hung from `at`, `long` metres down: a light in a cage.
    fn lantern(&mut self, at: Vec3, long: f32) {
        let plot = self.plot(at);
        let middle = at - Vec3::Y * long;
        ball(&mut plot.warm, middle, Vec3::splat(0.55), 10, WARM);
        tube(
            &mut plot.solid,
            &[at, middle + 0.9 * Vec3::Y],
            0.08,
            0.08,
            gold(),
        );
        for bar in 0..6 {
            let turn = TAU * bar as f32 / 6.0;
            let line: Vec<Vec3> = (0..=6)
                .map(|k| {
                    let up = PI * k as f32 / 6.0;
                    middle + round(turn, 0.78 * up.sin()) + Vec3::Y * 0.95 * up.cos()
                })
                .collect();
            tube(&mut plot.solid, &line, 0.07, 0.07, gold());
        }
    }

    /// The way in through the water at point `index`: a ring of nacre and light
    /// round the track, and behind it the ribs of a great scallop's shell,
    /// open like a fan, a pearl of light at the tip of each.
    pub(super) fn gate(&mut self, index: usize) {
        let (high, far, thick, long) = GATE;
        let left = self.track.surface_point(index, 6.0) - self.track.surface_point(index, -6.0);
        let left = left.normalize();
        let ahead = self.ahead(index);
        let up = ahead.cross(left);
        let up = if up.y < 0.0 { -up } else { up };
        let middle = self.track.surface_point(index, 0.0) + up * high;
        let at = |turn: f32, out: f32| middle + (left * turn.cos() + up * turn.sin()) * out;
        let hoop = |out: f32, on: f32| -> Vec<Vec3> {
            (0..=96)
                .map(|k| at(TAU * k as f32 / 96.0, out) + ahead * on)
                .collect()
        };
        let plot = self.plot(middle);
        let ribbed = |along: f32| 0.9 + 0.1 * (along * PI * 48.0).sin().abs();
        rope(
            &mut plot.solid,
            &hoop(far + thick, 0.0),
            12,
            |along| thick * ribbed(along),
            |along| nacre(SHELL[0]).shaded(1.4 * ribbed(along) - 0.35),
        );
        tube(&mut plot.solid, &hoop(far + 0.1, -0.7), 0.3, 0.3, gold());
        for on in [-0.2, 0.9] {
            tube(&mut plot.cool, &hoop(far, on), 0.32, 0.32, COOL);
        }
        // The shell: from one side of the ring over its top to the other, the
        // longer the nearer the top, leaning back over the water.
        const RIBS: usize = 13;
        const FROM: f32 = 0.06;
        let turn = |rib: f32| PI * (FROM + (1.0 - 2.0 * FROM) * rib / (RIBS - 1) as f32);
        let tip = |rib: f32| long * (0.5 + 0.5 * turn(rib).sin());
        let on_it = |rib: f32, out: f32| {
            let reach = far + thick + out * tip(rib);
            at(turn(rib), reach) + ahead * (1.0 + 5.0 * out * out)
        };
        surface(
            &mut plot.solid,
            (12 * (RIBS - 1), 14),
            |u, t| {
                let rib = (1.0 - u) * (RIBS - 1) as f32;
                // (Sunk between the ribs, and scalloped at its edge.)
                let between = (PI * rib).sin().abs();
                on_it(rib, t * (1.0 - 0.13 * between)) + ahead * 0.9 * between * t
            },
            |u, t| {
                let between = (PI * u * (RIBS - 1) as f32).sin().abs();
                let shade = (1.0 - 0.25 * between) * (0.86 + 0.14 * (t * 26.0).sin());
                nacre(SHELL[2]).mixed(SHELL[0], t).shaded(shade)
            },
        );
        for rib in 0..RIBS {
            let line: Vec<Vec3> = (0..=14)
                .map(|k| on_it(rib as f32, k as f32 / 14.0) - ahead * 0.25)
                .collect();
            tube(&mut plot.solid, &line, 0.42, 0.2, nacre(PEARL));
            let end = line[14] + (line[14] - line[13]).normalize() * 0.5;
            ball(&mut plot.warm, end, Vec3::splat(0.75), 10, WARM);
        }
    }

    /// Pearls of light either side of the track at point `index`, each held
    /// out in a claw of gold.
    pub(super) fn pearls(&mut self, index: usize) {
        let (out, high, size) = PEARL_AT;
        for side in [1.0, -1.0] {
            let foot = (self.track).surface_point(index, side * (self.track.wall() + out));
            let to = (self.track.surface_point(index, 0.0) - foot)
                .with_y(0.0)
                .normalize_or_zero();
            let line: Vec<Vec3> = (0..=8)
                .map(|k| {
                    let t = k as f32 / 8.0;
                    foot + Vec3::Y * (high * t - 0.6) - to * 0.7 * (PI * t).sin() * (1.0 - t)
                })
                .collect();
            let plot = self.plot(foot);
            tube(&mut plot.solid, &line, 0.2, 0.09, nacre(SHELL[1]));
            let pearl = line[8] + Vec3::Y * 0.8 * size;
            ball(&mut plot.warm, pearl, Vec3::splat(size), 10, WARM);
            for claw in 0..3 {
                let way = round(TAU * claw as f32 / 3.0, 1.0);
                let grip = [
                    line[8] - 0.1 * Vec3::Y,
                    pearl + way * 1.12 * size - 0.35 * size * Vec3::Y,
                    pearl + way * 0.75 * size + 0.8 * size * Vec3::Y,
                ];
                tube(&mut plot.solid, &curve(&grip, 5), 0.09, 0.03, gold());
            }
        }
    }

    /// Two columns under the track at point `index`, down to the floor, and
    /// an arch between them; none where they would stand on another road.
    pub(super) fn columns(&mut self, index: usize) {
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
            let shaft = |t: f32| {
                let foot = 1.25 * (1.0 - t / 0.16).max(0.0).powi(2);
                let head = 0.95 * ((t - 0.8) / 0.2).max(0.0).powi(2);
                wide * (0.8 + foot + head)
            };
            let plot = self.plot(base);
            surface(
                &mut plot.solid,
                (36, 16),
                |u, t| {
                    let flute = 1.0 - 0.09 * (TAU * u * 9.0).cos().abs();
                    base + round(TAU * u, shaft(t) * flute) + Vec3::Y * t * tall
                },
                |u, t| {
                    let flute = 0.78 + 0.22 * (TAU * u * 9.0).sin().abs();
                    nacre(SHELL[1]).shaded(flute * (1.0 - 0.3 * ((t - 0.85) / 0.15).max(0.0)))
                },
            );
            let ring: Vec<Vec3> = (0..=20)
                .map(|k| base + round(TAU * k as f32 / 20.0, 0.86 * wide) + Vec3::Y * 0.8 * tall)
                .collect();
            tube(&mut plot.solid, &ring, 0.24, 0.24, gold());
        }
        let (a, b) = (tops[0].0, tops[1].0);
        let line: Vec<Vec3> = (0..=12)
            .map(|k| {
                let t = k as f32 / 12.0;
                a.lerp(b, t) - Vec3::Y * (1.0 + 5.0 * (2.0 * t - 1.0).powi(2))
            })
            .collect();
        let plot = self.plot(a);
        tube(&mut plot.solid, &line, 1.1, 1.1, nacre(PEARL));
    }

    /// A plinth of three steps `half` metres each way from its middle at the
    /// top, turned as `at` is.
    pub(super) fn steps(&mut self, at: Transform, half: Vec2, step: f32, paint: Paint) {
        let plot = self.plot(at.translation);
        for k in 0..3 {
            let wide = half + Vec2::splat(1.3 * step * k as f32);
            // (The lowest goes on down, for the floor not to fall away under it.)
            let deep = if k == 2 { 6.0 * step } else { step };
            let middle = at.transform_point(Vec3::Y * (-(k as f32) * step - deep / 2.0));
            let size = Vec3::new(2.0 * wide.x, deep, 2.0 * wide.y);
            block(&mut plot.solid, at.with_translation(middle), size, paint);
        }
    }
}
