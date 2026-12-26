//! What swims round Atlantis: its shoals and its beasts, whales, mantas,
//! turtles, jellyfish and the angler of the trench. Each goes round a circle
//! of its own; how it beats its fins as it does is its material's
//! ([`super::looks::Swing`]).

use std::f32::consts::{PI, TAU};

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::looks::{Look, swaying};
use super::ruins::{Section, lofted};
use crate::game::shapes::{Paint, ball, curve, rope, surface};
use motorust_engine::geometry::random01;
use motorust_engine::world::Assets3d;
use motorust_engine::world::deep::Drowned;
use motorust_engine::world::quads::MeshBuilder;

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

/// A beast going round as a [`Shoal`] does, `size` metres long (a jellyfish,
/// high; a manta, across).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beast {
    pub kind: Kind,
    pub at: Vec3,
    pub round: f32,
    pub every: f32,
    pub size: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
pub enum Kind {
    Whale,
    Manta,
    Turtle,
    Jellyfish,
    Angler,
}

/// What goes round a place, its nose ahead.
#[derive(Component, Clone, Copy)]
pub(super) struct Circling {
    at: Vec3,
    round: f32,
    every: f32,
    /// How far up and down it goes as it does (m), and how far it leans in
    /// (rad).
    bob: f32,
    lean: f32,
}

impl From<&Shoal> for Circling {
    fn from(shoal: &Shoal) -> Self {
        Self {
            at: shoal.at,
            round: shoal.round,
            every: shoal.every,
            bob: 1.4,
            lean: 0.0,
        }
    }
}

impl From<&Beast> for Circling {
    fn from(beast: &Beast) -> Self {
        let (bob, lean) = match beast.kind {
            Kind::Whale => (2.5, 0.16),
            Kind::Manta => (2.0, 0.3),
            Kind::Turtle => (1.2, 0.14),
            Kind::Jellyfish => (3.0, 0.0),
            Kind::Angler => (0.8, 0.05),
        };
        Self {
            at: beast.at,
            round: beast.round,
            every: beast.every,
            bob,
            lean,
        }
    }
}

impl Circling {
    /// Where it is `now` seconds on.
    pub(super) fn at(&self, now: f32) -> Transform {
        let turn = TAU * (now / self.every + random01(self.at.x.abs() as u32));
        let out = Vec3::new(turn.cos(), 0.0, -turn.sin());
        let bob = self.bob * (2.0 * turn).sin();
        // (It heads to +Z, its circle's middle to its -X; the other way
        // round, turned about, to its +X.)
        let (way, inward) = match self.every > 0.0 {
            true => (turn + PI, 1.0),
            false => (turn, -1.0),
        };
        Transform::from_translation(self.at + out * self.round + bob * Vec3::Y)
            .with_rotation(Quat::from_rotation_y(way) * Quat::from_rotation_z(-inward * self.lean))
    }
}

pub(super) fn go_round(time: Res<Time>, mut circling: Query<(&Circling, &mut Transform)>) {
    for (circling, mut transform) in &mut circling {
        *transform = circling.at(time.elapsed_secs());
    }
}

const PALE: Color = Color::srgb(0.86, 0.85, 0.8);
const FISH: [Color; 4] = [
    Color::srgb(0.75, 0.82, 0.86),
    Color::srgb(0.95, 0.68, 0.22),
    Color::srgb(0.35, 0.6, 0.86),
    Color::srgb(0.9, 0.42, 0.34),
];

/// A shoal of `count` fish, all heading to +Z, bent round a circle `round`
/// metres to one side of them.
fn shoal(count: u32, round: f32, side: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    // (All of a shoal of one or two colours.)
    let kinds = [count, count / 2 + 1].map(|n| FISH[n as usize % FISH.len()]);
    for fish in 0..count {
        let random = |n: u32| random01(fish * 13 + round as u32 + n);
        let turn = (random(0) - 0.5) * 34.0 / round;
        let far = round + (random(1) - 0.5) * 9.0;
        let up = (random(2) - 0.5) * 7.0;
        let way = Vec3::new(-side * turn.sin(), 0.0, turn.cos());
        let out = Vec3::new(side * way.z, 0.0, -side * way.x);
        let middle = out * far - Vec3::X * side * round + Vec3::Y * up;
        let long = 0.9 + 0.8 * random(3);
        let color = kinds[(random(4) * 1.3) as usize % 2];
        let high = 0.22 * long;
        let across = way.cross(Vec3::Y);
        let behind = TAU * random(5);
        // How far each part of it swings, more towards its tail.
        let told = |along: f32| {
            let back = 0.5 - along;
            Vec2::new(behind + 2.6 * back, 0.13 * long * back * back + 0.01)
        };
        let nose = (middle + way * 0.5 * long, told(0.5));
        let root = (middle - way * 0.32 * long, told(-0.32));
        for flank in [1.0, -1.0] {
            let cheek = (
                middle + (way * 0.16 + across * flank * 0.1) * long,
                told(0.16),
            );
            let waist = (
                middle + (across * flank * 0.05 - way * 0.12) * long,
                told(-0.12),
            );
            for end in [1.0, -1.0] {
                let back = (
                    middle + (way * 0.1 + Vec3::Y * end * 0.23) * long,
                    told(0.1),
                );
                let shade = if end > 0.0 {
                    color.mix(&Color::srgb(0.1, 0.2, 0.3), 0.35)
                } else {
                    color.mix(&PALE, 0.6)
                };
                let facing = across * flank + 0.35 * end * Vec3::Y;
                for corners in [
                    [nose, back, cheek],
                    [cheek, back, waist],
                    [waist, back, root],
                ] {
                    let mut ends = [color; 3];
                    for (k, corner) in corners.iter().enumerate() {
                        if corner.0 == back.0 {
                            ends[k] = shade;
                        }
                    }
                    let [a, b, c] = corners;
                    let corners = [
                        (a.0, a.1, ends[0]),
                        (b.0, b.1, ends[1]),
                        (c.0, c.1, ends[2]),
                    ];
                    mesh.shaded_triangle(corners, facing);
                }
            }
            for end in [1.0, -1.0] {
                let tip = middle - way * 0.62 * long + Vec3::Y * end * 1.1 * high;
                let notch = middle - way * 0.46 * long;
                let fin = [root, (tip, told(-0.62)), (notch, told(-0.46))];
                mesh.triangle(fin, across * flank, color.mix(&FISH[1], 0.3));
            }
        }
    }
    mesh
}

/// A fin from `root` to `tip`, as wide as `chord` at its root, swept, of so
/// thin a leaf that it is one sheet; how far it swings at each point of it
/// is as `told` (along it).
fn fin(
    mesh: &mut MeshBuilder,
    (root, tip, chord): (Vec3, Vec3, Vec3),
    colors: [Color; 2],
    told: impl Fn(f32) -> Vec2,
) {
    surface(
        mesh,
        (6, 9),
        |u, v| {
            let wide = (1.0 - v.powf(2.2)).max(0.0).powf(0.7);
            let sweep = -0.35 * v * v;
            root.lerp(tip, v) + chord * ((u - 0.5) * wide + sweep)
        },
        |_, v| Paint::new(colors[0].mix(&colors[1], v), told(v)),
    );
}

/// A whale, 1 m long.
fn whale() -> MeshBuilder {
    const BACK: Color = Color::srgb(0.13, 0.2, 0.27);
    const BELLY: Color = Color::srgb(0.74, 0.76, 0.75);
    let mut mesh = MeshBuilder::default();
    // Its tail beats up and down, more towards its end.
    let told = |v: f32| Vec2::new(3.4 * (1.0 - v), 0.075 * (1.0 - v).powf(2.4) + 0.002);
    // Half as wide, at each share of its length from its tail.
    let half = |v: f32| {
        let nose = (1.0 - ((v - 0.68) / 0.32).max(0.0).powf(2.4))
            .max(0.0)
            .sqrt();
        let tail = (v / 0.68).min(1.0).powf(1.15);
        0.013 + 0.107 * nose * tail * (2.0 - tail)
    };
    let section = |v: f32| {
        let wide = half(v) * if v >= 1.0 { 0.0 } else { 1.0 };
        Section {
            middle: Vec3::new(0.0, 0.012 * (v * 4.0).sin(), v - 0.5),
            side: wide * (0.55 + 0.5 * v).min(1.0),
            up: 0.82 * wide,
            down: wide * (0.9 + 0.12 * (PI * v).sin()),
        }
    };
    lofted(
        &mut mesh,
        (36, 40),
        Transform::default(),
        section,
        |u, v| {
            // (Its belly pale, in long furrows under its throat.)
            let down = (TAU * u).sin();
            let share = ((down - 0.12 - 0.25 * (1.0 - v)) * 5.0).clamp(0.0, 1.0);
            let furrow = if v > 0.5 && down > 0.2 {
                0.74 + 0.26 * (TAU * u * 17.0).cos()
            } else {
                1.0
            };
            let spots = 0.92 + 0.16 * ((u * 61.0).sin() * (v * 83.0).sin());
            Paint::new(BACK.mix(&BELLY, share), told(v)).shaded(furrow * spots)
        },
    );
    for side in [1.0, -1.0] {
        // Its flukes, its long fins, its eyes.
        let fluke = (
            Vec3::new(0.0, 0.0, -0.485),
            Vec3::new(side * 0.15, 0.0, -0.55),
            Vec3::Z * 0.085,
        );
        fin(&mut mesh, fluke, [BACK, BACK], |v| told(-0.06 * v));
        let flipper = (
            Vec3::new(side * 0.085, -0.045, 0.2),
            Vec3::new(side * 0.27, -0.12, 0.06),
            Vec3::Z * 0.075,
        );
        fin(&mut mesh, flipper, [BACK, BELLY], |v| {
            Vec2::new(1.2, 0.03 * v * v + 0.002)
        });
        let eye = Vec3::new(side * 0.093, -0.012, 0.31);
        ball(
            &mut mesh,
            eye,
            Vec3::splat(0.0065),
            8,
            swaying(Color::srgb(0.02, 0.02, 0.03), 0.0, 0.0),
        );
    }
    let ridge = (
        Vec3::new(0.0, 0.055, -0.14),
        Vec3::new(0.0, 0.098, -0.18),
        Vec3::Z * 0.07,
    );
    fin(&mut mesh, ridge, [BACK, BACK], |_| told(0.34));
    mesh
}

/// A manta, 1 m across.
fn manta() -> MeshBuilder {
    const BACK: Color = Color::srgb(0.1, 0.15, 0.22);
    const BELLY: Color = Color::srgb(0.82, 0.84, 0.83);
    let mut mesh = MeshBuilder::default();
    let told = |x: f32| Vec2::new(2.2 * x.abs(), 0.42 * x.abs().powf(1.6));
    for (over, color) in [(1.0, BACK), (-1.0, BELLY)] {
        surface(
            &mut mesh,
            (30, 10),
            |u, v| {
                let x = u - 0.5;
                let out = (2.0 * x).abs();
                let lead = 0.2 - 0.27 * out.powf(1.7);
                let trail = -0.23 + 0.12 * (out * PI).sin() + 0.13 * out;
                let trail = trail.min(lead);
                let thick = 0.055 * (PI * v).sin().max(0.0).powf(0.7) * (1.0 - out).powf(1.4);
                Vec3::new(x, over * thick, trail.lerp(lead, v))
            },
            |u, v| {
                let x = u - 0.5;
                // (White marks over its shoulders.)
                let mark = (1.0 - ((x.abs() - 0.13) * 13.0).abs()).clamp(0.0, 1.0);
                let mark = mark * (1.0 - ((v - 0.72) * 6.0).abs()).clamp(0.0, 1.0);
                Paint::new(color.mix(&BELLY, 0.85 * mark), told(x))
            },
        );
    }
    let tail: Vec<Vec3> = (0..=8)
        .map(|k| Vec3::new(0.0, 0.0, -0.2 - 0.5 * k as f32 / 8.0))
        .collect();
    rope(
        &mut mesh,
        &tail,
        5,
        |t| 0.008 * (1.0 - 0.8 * t),
        |t| swaying(BACK, 2.0 * t, 0.03 * t),
    );
    for side in [1.0, -1.0] {
        let horn = curve(
            &[
                Vec3::new(side * 0.06, 0.0, 0.18),
                Vec3::new(side * 0.075, -0.01, 0.235),
                Vec3::new(side * 0.05, -0.02, 0.275),
            ],
            5,
        );
        rope(
            &mut mesh,
            &horn,
            6,
            |t| 0.018 * (1.0 - 0.5 * t),
            |_| swaying(BACK, 0.0, 0.0),
        );
    }
    mesh
}

/// A turtle, 1 m long.
fn turtle() -> MeshBuilder {
    const SHELL: Color = Color::srgb(0.36, 0.3, 0.16);
    const SKIN: Color = Color::srgb(0.42, 0.5, 0.32);
    let mut mesh = MeshBuilder::default();
    let still = |color: Color| swaying(color, 0.0, 0.02);
    let shell = |v: f32| {
        let along = 2.0 * v - 1.0;
        let wide = (1.0 - along * along).max(0.0).sqrt() * (0.86 + 0.14 * along);
        Section {
            middle: Vec3::new(0.0, 0.0, 0.36 * along - 0.03),
            side: 0.31 * wide,
            up: 0.17 * wide,
            down: 0.07 * wide,
        }
    };
    lofted(&mut mesh, (30, 18), Transform::default(), shell, |u, v| {
        // (Its plates, dark at their edges.)
        let plate = (TAU * u * 5.0).sin().abs().min((v * 5.0 * PI).sin().abs());
        let color = if (TAU * u).sin() > 0.1 { PALE } else { SHELL };
        still(color).shaded(0.6 + 0.7 * plate.powf(0.4))
    });
    let head = |v: f32| {
        let wide = (PI * (0.2 + 0.8 * v)).sin().max(0.0).sqrt() * (0.7 + 0.3 * v);
        Section {
            middle: Vec3::new(0.0, 0.015, 0.3 + 0.26 * v),
            side: 0.07 * wide,
            up: 0.065 * wide,
            down: 0.05 * wide,
        }
    };
    lofted(&mut mesh, (12, 10), Transform::default(), head, |u, v| {
        still(SKIN).shaded(0.8 + 0.3 * ((u * 40.0).sin() * (v * 25.0).sin()))
    });
    for side in [1.0, -1.0] {
        let front = (
            Vec3::new(side * 0.2, 0.0, 0.2),
            Vec3::new(side * 0.62, -0.02, 0.0),
            Vec3::Z * 0.17,
        );
        fin(&mut mesh, front, [SKIN, SHELL], |v| {
            Vec2::new(0.8 * v, 0.02 + 0.2 * v * v)
        });
        let back = (
            Vec3::new(side * 0.17, 0.0, -0.28),
            Vec3::new(side * 0.34, -0.02, -0.45),
            Vec3::Z * 0.12,
        );
        fin(&mut mesh, back, [SKIN, SHELL], |v| {
            Vec2::new(1.5, 0.02 + 0.04 * v)
        });
    }
    mesh
}

/// A jellyfish 1 m high: its bell, only light, and its arms, lit.
fn jellyfish(color: Color) -> [MeshBuilder; 2] {
    let (mut bell, mut arms) = (MeshBuilder::default(), MeshBuilder::default());
    let line = |v: f32| {
        let up = PI * (0.56 * v);
        Vec2::new(0.3 * up.sin() * (1.0 + 0.08 * v), 0.3 * up.cos())
    };
    let glow = color.to_linear();
    for (share, light) in [(1.0, 0.5), (0.72, 0.8), (0.35, 1.6)] {
        surface(
            &mut bell,
            (30, 10),
            |u, v| {
                let at = line(1.0 - v) * share;
                let lobe = 1.0 + 0.07 * (TAU * u * 8.0).cos() * (1.0 - v).powi(3);
                Vec3::new(
                    (TAU * u).cos() * at.x * lobe,
                    at.y + 0.2,
                    (TAU * u).sin() * at.x * lobe,
                )
            },
            |u, v| {
                let ray = 0.6 + 0.4 * (TAU * u * 8.0).cos().abs() + 0.8 * (1.0 - v).powi(6);
                Color::from((glow * 0.16 * light * ray).with_alpha(1.0)).into()
            },
        );
    }
    for arm in 0..14 {
        let random = |n: u32| random01(arm * 7 + n);
        let turn = TAU * arm as f32 / 14.0;
        let inner = arm % 3 == 0;
        let far = if inner { 0.08 } else { 0.29 };
        let long = if inner { 0.5 } else { 0.55 + 0.3 * random(0) };
        let line: Vec<Vec3> = (0..=9)
            .map(|k| {
                let t = k as f32 / 9.0;
                let out = far * (1.0 - 0.45 * t) + 0.025 * (t * 9.0 + turn * 3.0).sin();
                Vec3::new(turn.cos() * out, 0.17 - long * t, turn.sin() * out)
            })
            .collect();
        let thick = if inner { 0.022 } else { 0.0065 };
        let frill = |t: f32| {
            if inner {
                1.0 + 0.5 * (t * 34.0).sin()
            } else {
                1.0
            }
        };
        rope(
            &mut arms,
            &line,
            5,
            |t| thick * (1.0 - 0.75 * t) * frill(t),
            |t| {
                let color = color.mix(&Color::srgb(0.07, 0.2, 0.32), 0.25 + 0.6 * t);
                swaying(color, 3.0 * t + turn, 0.055 * t)
            },
        );
    }
    [bell, arms]
}

/// The angler of the deep, 1 m long, and the light it fishes with.
fn angler() -> [MeshBuilder; 2] {
    const HIDE: Color = Color::srgb(0.2, 0.17, 0.19);
    let (mut mesh, mut lure) = (MeshBuilder::default(), MeshBuilder::default());
    let told = |v: f32| Vec2::new(3.0 * (1.0 - v), 0.06 * (1.0 - v).powi(2));
    let body = |v: f32| {
        let wide = 0.25 * (v / 0.72).min(1.0).powf(0.8) * (1.0 - (v / 1.35).powi(8));
        Section {
            middle: Vec3::new(0.0, 0.0, 0.86 * v - 0.42),
            side: 0.8 * wide + 0.008,
            up: wide + 0.012,
            down: 0.95 * wide + 0.012,
        }
    };
    lofted(&mut mesh, (26, 22), Transform::default(), body, |u, v| {
        let warts = 0.8 + 0.35 * ((u * 53.0).sin() * (v * 47.0).sin()).max(0.0);
        Paint::new(HIDE, told(v)).shaded(warts)
    });
    // Its mouth, the dark of it, and its teeth.
    let mouth = |turn: f32, far: f32| {
        Vec3::new(
            turn.cos() * 0.185 * far,
            turn.sin() * 0.15 * far - 0.02,
            0.0,
        )
    };
    let front = Vec3::Z * 0.445;
    let dark = swaying(Color::srgb(0.03, 0.01, 0.02), 0.0, 0.0);
    surface(
        &mut mesh,
        (24, 3),
        |u, v| front + mouth(TAU * u, v) - Vec3::Z * 0.09 * (1.0 - v),
        |_, _| dark,
    );
    let lip: Vec<Vec3> = (0..=24)
        .map(|k| front + mouth(TAU * k as f32 / 24.0, 1.04))
        .collect();
    rope(&mut mesh, &lip, 6, |_| 0.02, |_| swaying(HIDE, 0.0, 0.0));
    for tooth in 0..22 {
        let turn = TAU * tooth as f32 / 22.0;
        let long = 0.05 + 0.05 * random01(tooth + 5);
        let from = front + mouth(turn, 1.0) + Vec3::Z * 0.012;
        let to = from - Vec3::Y * turn.sin().signum() * long + Vec3::Z * 0.02;
        rope(
            &mut mesh,
            &[from, to],
            4,
            |t| 0.009 * (1.0 - t),
            |_| swaying(PALE, 0.0, 0.0),
        );
    }
    let fins = [
        (Vec3::new(0.0, 0.0, -0.4), Vec3::new(0.0, 0.17, -0.58), 0.1),
        (Vec3::new(0.0, 0.0, -0.4), Vec3::new(0.0, -0.17, -0.58), 0.1),
        (Vec3::new(0.2, -0.05, 0.1), Vec3::new(0.38, -0.1, 0.0), 0.12),
        (
            Vec3::new(-0.2, -0.05, 0.1),
            Vec3::new(-0.38, -0.1, 0.0),
            0.12,
        ),
        (Vec3::new(0.0, 0.2, 0.0), Vec3::new(0.0, 0.34, -0.12), 0.2),
    ];
    for (root, tip, wide) in fins {
        fin(&mut mesh, (root, tip, Vec3::Z * wide), [HIDE, HIDE], |_| {
            told((root.z + 0.42).max(0.0))
        });
    }
    for side in [1.0, -1.0] {
        let eye = Vec3::new(side * 0.14, 0.15, 0.34);
        ball(
            &mut lure,
            eye,
            Vec3::splat(0.022),
            8,
            swaying(Color::srgb(0.95, 0.9, 0.5), 0.0, 0.0),
        );
    }
    let rod = curve(
        &[
            Vec3::new(0.0, 0.23, 0.2),
            Vec3::new(0.0, 0.46, 0.36),
            Vec3::new(0.0, 0.42, 0.6),
            Vec3::new(0.0, 0.3, 0.68),
        ],
        12,
    );
    let sway = |t: f32| swaying(HIDE.mix(&FISH[2], 0.5 * t), 1.5, 0.03 * t * t);
    rope(&mut mesh, &rod, 5, |t| 0.012 * (1.0 - 0.6 * t), sway);
    let light = swaying(Color::srgb(0.6, 1.0, 0.95), 1.5, 0.03);
    ball(&mut lure, rod[12], Vec3::splat(0.045), 12, light);
    [mesh, lure]
}

fn scaled(mesh: MeshBuilder, size: f32) -> Mesh {
    mesh.build().scaled_by(Vec3::splat(size))
}

/// Puts a shoal in the world.
pub(super) fn spawn_shoal(world: &mut ChildSpawnerCommands, assets: &mut Assets3d, of: &Shoal) {
    let route = Circling::from(of);
    // (Its circle's middle is on the side it turns to.)
    let mesh = shoal(of.fish, of.round, -of.every.signum());
    world.spawn((
        Mesh3d(assets.meshes.add(mesh.build())),
        Look::Moving {
            swing: Vec3::X.extend(9.0),
            glow: 0.0,
        },
        route.at(0.0),
        route,
        Drowned,
        NotShadowCaster,
    ));
}

/// Puts a beast in the world.
pub(super) fn spawn_beast(world: &mut ChildSpawnerCommands, assets: &mut Assets3d, of: &Beast) {
    const VIOLET: Color = Color::srgb(0.66, 0.5, 1.0);
    const ROSE: Color = Color::srgb(1.0, 0.52, 0.76);
    let swims = |way: Vec3, rate: f32| Look::Moving {
        swing: (way * of.size).extend(rate),
        glow: 0.0,
    };
    let shines = |way: Vec3, rate: f32| Look::Moving {
        swing: (way * of.size).extend(rate),
        glow: 1.0,
    };
    let parts: Vec<(MeshBuilder, Look)> = match of.kind {
        Kind::Whale => vec![(whale(), swims(Vec3::Y, 1.3))],
        Kind::Manta => vec![(manta(), swims(Vec3::Y, 1.9))],
        Kind::Turtle => vec![(turtle(), swims(Vec3::Y, 2.2))],
        Kind::Jellyfish => {
            let color = if of.at.x > 0.0 { VIOLET } else { ROSE };
            let [bell, arms] = jellyfish(color);
            let sway = Vec3::new(1.0, 0.0, 0.5);
            vec![(bell, Look::Glass), (arms, shines(sway, 1.4))]
        }
        Kind::Angler => {
            let [body, lure] = angler();
            vec![(body, swims(Vec3::X, 1.6)), (lure, shines(Vec3::X, 1.6))]
        }
    };
    let route = Circling::from(of);
    world
        .spawn((route.at(0.0), route, Drowned))
        .with_children(|beast| {
            for (mesh, look) in parts {
                beast.spawn((
                    Mesh3d(assets.meshes.add(scaled(mesh, of.size))),
                    look,
                    NotShadowCaster,
                ));
            }
        });
}
