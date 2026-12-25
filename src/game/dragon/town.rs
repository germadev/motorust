//! The round white town of Lomo del Dragón, made in code: houses like half
//! balls, with their portholes and their porches, some by the track; and the
//! city across the water, on round decks out of the sea: towers of domes one
//! over another, its great hall in a ring, tall capsules, platforms to land
//! on; and the cars that fly between them. Some of each are models of the
//! pack's instead, of the same shapes and as big ([`Building::modelled`]).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::game::shapes::{Paint, ball, block, curve, outline, rope, surface, tube, turned};
use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::terrain::{SEA_LEVEL, Terrain};

/// Something of the town's, at `at` (x, z), its front turned so (rad, from +Z
/// to +X), so many times as big as most.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub kind: Kind,
    pub at: Vec2,
    #[serde(default)]
    pub heading: f32,
    #[serde(default = "as_made")]
    pub scale: f32,
    /// Whether it is the pack's model of it and not the one built here.
    #[serde(default)]
    pub modelled: bool,
}

impl Building {
    /// The pack's piece it is drawn as, if it is.
    pub fn piece(&self) -> Option<&'static str> {
        self.modelled.then(|| match self.kind {
            Kind::House => "dr_dome_house",
            Kind::Tower => "dr_dome_tower",
            Kind::Hall => "dr_dome_hall",
            Kind::Pad => "dr_landing_pad",
            kind => panic!("no model of a {kind:?}"),
        })
    }

    /// Where the pack's piece of it stands.
    pub fn frame(&self, terrain: &Terrain) -> Transform {
        Transform::from_translation(foot(terrain, self.at) - 0.1 * Vec3::Y)
            .with_rotation(Quat::from_rotation_y(self.heading))
            .with_scale(Vec3::splat(self.scale))
    }
}

/// The pack's flying car, one of the traffic's.
pub const CAR_PIECE: &str = "dr_sky_car";

fn as_made() -> f32 {
    1.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Kind {
    /// A house of one dome, 13 m across, and one of two.
    House,
    Pair,
    /// A tower of three domes on a stalk, 55 m high.
    Tower,
    /// A block like a capsule stood on end, 38 m high.
    Capsule,
    /// The great hall: a dome 70 m across, in a ring.
    Hall,
    /// A platform to land on, 26 m across.
    Pad,
    /// A round deck out of the sea, 50 m across, for the rest to stand on.
    Deck,
}

impl Kind {
    /// How far from its middle it goes (m).
    pub fn reach(self) -> f32 {
        match self {
            Kind::House => 8.5,
            Kind::Pair => 13.0,
            Kind::Tower => 11.0,
            Kind::Capsule => 8.0,
            Kind::Hall => 41.0,
            Kind::Pad => 13.5,
            Kind::Deck => 25.0,
        }
    }
}

const WHITE: Color = Color::srgb(0.87, 0.85, 0.79);
const GREY: Color = Color::srgb(0.6, 0.62, 0.63);
const GLASS: Color = Color::srgb(0.12, 0.23, 0.36);
/// The bands round the houses' feet and the cars' bodies.
const PAINTS: [Color; 5] = [
    Color::srgb(0.8, 0.45, 0.25),
    Color::srgb(0.36, 0.56, 0.62),
    Color::srgb(0.78, 0.62, 0.3),
    Color::srgb(0.7, 0.34, 0.32),
    Color::srgb(0.46, 0.58, 0.4),
];
/// How high the city's decks are over the sea (m).
const DECK: f32 = 3.2;

fn round(turn: f32, out: f32) -> Vec3 {
    Vec3::new(turn.sin() * out, 0.0, turn.cos() * out)
}

/// A porthole `wide` metres of radius on a wall that faces `out`: a pane a
/// little domed, in a ring.
fn porthole(mesh: &mut MeshBuilder, at: Vec3, out: Vec3, wide: f32) {
    let across = out.any_orthonormal_vector();
    let other = across.cross(out);
    let edge = |turn: f32| across * turn.cos() + other * turn.sin();
    surface(
        mesh,
        (14, 3),
        |u, v| {
            let up = PI / 2.0 * v;
            at + edge(TAU * u) * wide * up.cos() + out * 0.22 * wide * up.sin()
        },
        |_, v| Paint::from(GLASS).mixed(Color::srgb(0.45, 0.62, 0.72), 0.5 * v * v),
    );
    let ring: Vec<Vec3> = (0..=14)
        .map(|k| at + edge(TAU * k as f32 / 14.0) * wide * 1.05)
        .collect();
    tube(mesh, &ring, 0.14 * wide, 0.14 * wide, GREY);
}

/// A half ball `size` metres across and high from `foot`, a band of `paint`
/// round it.
fn dome(mesh: &mut MeshBuilder, foot: Vec3, size: Vec2, paint: Color) {
    let line = |v: f32| {
        // (A straight foot, then the dome.)
        let up = PI / 2.0 * ((v - 0.12) / 0.88).max(0.0);
        let foot = 0.1 * (v / 0.12).min(1.0);
        Vec2::new(0.5 * size.x * up.cos(), size.y * (foot + 0.9 * up.sin()))
    };
    surface(
        mesh,
        (32, 18),
        |u, v| {
            let at = line(v);
            foot + round(-TAU * u, at.x) + Vec3::Y * at.y
        },
        |_, _| WHITE.into(),
    );
    let band = [
        (0.5 * size.x + 0.25, -1.5),
        (0.5 * size.x + 0.25, 0.09 * size.y),
        (0.5 * size.x - 0.05, 0.125 * size.y),
    ];
    turned(mesh, foot, &band, 32, |_| paint);
}

/// A porch with its door, out of a wall `far` metres from `foot`.
fn porch(mesh: &mut MeshBuilder, foot: Vec3, turn: f32, far: f32, tall: f32, paint: Color) {
    let (out, across) = (round(turn, 1.0), round(turn + PI / 2.0, 1.0));
    let arch = |at: f32, grown: f32| {
        let turn = PI * at;
        across * turn.cos() * 0.42 * tall * grown
            + Vec3::Y * turn.sin().max(0.0).powf(0.7) * tall * grown
    };
    let deep = 0.75 * tall;
    surface(
        mesh,
        (14, 1),
        |u, v| foot + arch(1.0 - u, 1.0) + out * (far - deep + (1.0 - v) * 1.7 * deep),
        |_, _| WHITE.into(),
    );
    let front = foot + out * (far + 0.7 * deep);
    let rim: Vec<Vec3> = (0..=14)
        .map(|k| front + arch(k as f32 / 14.0, 1.0))
        .collect();
    tube(mesh, &rim, 0.09 * tall, 0.09 * tall, paint);
    // The door, a little inside it.
    let door = front - out * 0.12 * tall;
    for k in 0..14 {
        let [a, b] = [k, k + 1].map(|k| door + arch(k as f32 / 14.0, 0.96));
        mesh.triangle(
            [door, a, b].map(|at| (at, Vec2::ZERO)),
            out,
            if (4..10).contains(&k) { GLASS } else { GREY },
        );
    }
}

/// A chimney, or a mast, on top of a house.
fn on_top(mesh: &mut MeshBuilder, top: Vec3, kind: f32, size: f32, paint: Color) {
    if kind < 0.5 {
        let stack = [
            (0.32, -0.6),
            (0.32, 0.9),
            (0.42, 0.95),
            (0.42, 1.2),
            (0.0, 1.25),
        ];
        let stack = stack.map(|(far, up)| (far * size, up * size));
        turned(mesh, top, &stack, 12, |k| if k > 1 { paint } else { WHITE });
        return;
    }
    let mast = [top - 0.4 * size * Vec3::Y, top + 2.6 * size * Vec3::Y];
    tube(mesh, &mast, 0.09 * size, 0.04 * size, GREY);
    ball(mesh, mast[1], Vec3::splat(0.17 * size), 8, paint);
    let dish = top + 1.2 * size * Vec3::Y;
    ball(mesh, dish, Vec3::new(0.5, 0.08, 0.5) * size, 12, WHITE);
}

fn house(mesh: &mut MeshBuilder, foot: Vec3, turn: f32, scale: f32, own: impl Fn(u32) -> f32) {
    let paint = PAINTS[(own(0) * PAINTS.len() as f32) as usize % PAINTS.len()];
    let size = Vec2::new(13.0, 7.2 + 1.2 * own(1)) * scale;
    dome(mesh, foot, size, paint);
    porch(mesh, foot, turn, 0.47 * size.x, 0.42 * size.y, paint);
    for side in [-1.15, 1.15, PI - 0.7, PI + 0.7] {
        let up = 0.52_f32;
        let out = round(turn + side, 1.0);
        let at = foot + out * 0.5 * size.x * up.cos() + Vec3::Y * size.y * (0.1 + 0.9 * up.sin());
        let facing = (out * up.cos() / size.x + Vec3::Y * up.sin() / (2.0 * size.y)).normalize();
        porthole(mesh, at, facing, 1.05 * scale);
    }
    on_top(mesh, foot + Vec3::Y * size.y, own(2), 1.3 * scale, paint);
}

fn pair(mesh: &mut MeshBuilder, foot: Vec3, turn: f32, scale: f32, own: impl Fn(u32) -> f32) {
    let side = round(turn + PI / 2.0, 1.0);
    house(mesh, foot - side * 3.5 * scale, turn, scale, &own);
    house(
        mesh,
        foot + side * 5.5 * scale,
        turn + 0.3,
        0.68 * scale,
        |n| {
            if n == 0 { own(0) } else { own(n + 9) }
        },
    );
}

/// A flattened dome `wide` metres of radius round an upright line, a band of
/// windows round it.
fn floor(mesh: &mut MeshBuilder, middle: Vec3, wide: f32, high: f32, paint: Color) {
    let line = [
        (0.2, -0.62),
        (0.72, -0.5),
        (0.97, -0.2),
        (1.0, -0.12),
        (1.0, 0.16),
        (0.95, 0.24),
        (0.72, 0.62),
        (0.36, 0.9),
        (0.0, 1.0),
    ];
    let line = line.map(|(far, up)| (far * wide, up * high));
    turned(mesh, middle, &line, 32, |k| match k {
        3 => GLASS,
        2 | 4 => paint,
        _ => WHITE,
    });
    // (The bars between its windows.)
    for bar in 0..16 {
        let out = round(TAU * bar as f32 / 16.0, 1.003 * wide);
        let ends = [-0.12, 0.16].map(|up| middle + out + Vec3::Y * up * high);
        tube(mesh, &ends, 0.012 * wide + 0.05, 0.012 * wide + 0.05, WHITE);
    }
}

fn tower(mesh: &mut MeshBuilder, foot: Vec3, scale: f32, own: impl Fn(u32) -> f32) {
    let paint = PAINTS[(own(0) * PAINTS.len() as f32) as usize % PAINTS.len()];
    let tall = 55.0 * scale * (0.85 + 0.35 * own(1));
    let wide = 9.5 * scale;
    let stalk = [
        (0.62 * wide, -2.0),
        (0.42 * wide, 0.05 * tall),
        (0.27 * wide, 0.3 * tall),
        (0.2 * wide, 0.8 * tall),
    ];
    let smooth: Vec<(f32, f32)> = (0..=14)
        .map(|k| outline(&stalk, k as f32 / 14.0))
        .map(|at| (at.x, at.y))
        .collect();
    turned(mesh, foot, &smooth, 24, |_| WHITE);
    for (at, share) in [(0.34, 1.0), (0.59, 0.78), (0.8, 0.56)] {
        let middle = foot + Vec3::Y * at * tall;
        floor(mesh, middle, share * wide, 0.105 * tall, paint);
    }
    let top = foot + Vec3::Y * 0.9 * tall;
    tube(
        mesh,
        &[top, foot + Vec3::Y * tall],
        0.05 * wide,
        0.01 * wide,
        GREY,
    );
    ball(
        mesh,
        foot + Vec3::Y * tall,
        Vec3::splat(0.05 * wide),
        8,
        paint,
    );
}

fn capsule(mesh: &mut MeshBuilder, foot: Vec3, turn: f32, scale: f32, own: impl Fn(u32) -> f32) {
    let paint = PAINTS[(own(0) * PAINTS.len() as f32) as usize % PAINTS.len()];
    let tall = 38.0 * scale * (0.75 + 0.5 * own(1));
    let wide = 7.0 * scale;
    let mut line = vec![(wide, -2.0), (wide, tall - wide)];
    line.extend((1..=8).map(|k| {
        let up = PI / 2.0 * k as f32 / 8.0;
        (wide * up.cos(), tall - wide + wide * up.sin())
    }));
    turned(mesh, foot, &line, 32, |_| WHITE);
    for high in [0.04, 0.97] {
        let at = foot + Vec3::Y * high * (tall - wide);
        let hoop: Vec<Vec3> = (0..=32)
            .map(|k| at + round(TAU * k as f32 / 32.0, 1.01 * wide))
            .collect();
        tube(mesh, &hoop, 0.06 * wide, 0.06 * wide, paint);
    }
    let storeys = ((tall - 1.6 * wide) / (4.6 * scale)) as usize;
    for storey in 0..storeys {
        for window in 0..7 {
            let out = round(turn + TAU * (window as f32 + 0.5) / 7.0, 1.0);
            let high = (storey as f32 + 1.5) * 4.6 * scale;
            porthole(mesh, foot + out * wide + Vec3::Y * high, out, 1.15 * scale);
        }
    }
    porch(mesh, foot, turn, 0.98 * wide, 3.4 * scale, paint);
    on_top(mesh, foot + Vec3::Y * tall, 0.9, 1.5 * scale, paint);
}

fn hall(mesh: &mut MeshBuilder, foot: Vec3, turn: f32, scale: f32) {
    let paint = PAINTS[0];
    let (wide, tall) = (35.0 * scale, 34.0 * scale);
    let line: Vec<(f32, f32)> = (0..=16)
        .map(|k| {
            let up = PI / 2.0 * k as f32 / 16.0;
            (0.88 * wide * up.cos(), tall * up.sin() - 1.0)
        })
        .collect();
    turned(mesh, foot, &line, 48, |k| match k {
        2 => GLASS,
        _ => WHITE,
    });
    // Its ring, round its middle.
    let ring = [
        (0.7, 0.36),
        (1.06, 0.38),
        (1.12, 0.42),
        (1.06, 0.46),
        (0.68, 0.47),
    ];
    let ring = ring.map(|(far, up)| (far * wide, up * tall));
    turned(mesh, foot, &ring, 48, |k| {
        if (1..3).contains(&k) { paint } else { WHITE }
    });
    for foot_of in 0..6 {
        let out = round(turn + TAU * (foot_of as f32 + 0.5) / 6.0, 1.0);
        let line = curve(
            &[
                foot + out * 1.1 * wide - Vec3::Y * 1.5,
                foot + out * 1.07 * wide + Vec3::Y * 0.2 * tall,
                foot + out * 0.86 * wide + Vec3::Y * 0.42 * tall,
            ],
            8,
        );
        rope(
            mesh,
            &line,
            12,
            |t| wide * (0.085 - 0.03 * t),
            |_| WHITE.into(),
        );
    }
    let top = foot + Vec3::Y * (tall + 0.2 * scale);
    floor(mesh, top, 0.2 * wide, 0.12 * tall, paint);
    on_top(mesh, top + Vec3::Y * 0.11 * tall, 0.9, 3.0 * scale, paint);
    porch(mesh, foot, turn, 0.86 * wide, 9.0 * scale, paint);
}

fn pad(mesh: &mut MeshBuilder, foot: Vec3, turn: f32, scale: f32) {
    let paint = PAINTS[1];
    let line = [
        (4.2, -2.0),
        (2.6, 3.0),
        (2.4, 7.0),
        (4.6, 9.6),
        (12.4, 11.6),
        (13.0, 12.4),
        (12.6, 12.9),
        (11.0, 12.7),
        (0.0, 12.7),
    ];
    let line = line.map(|(far, up)| (far * scale, up * scale));
    turned(mesh, foot, &line, 36, |k| match k {
        5 | 6 => PAINTS[0],
        7 => GREY,
        _ => WHITE,
    });
    let top = foot + Vec3::Y * 12.75 * scale;
    for (far, thick) in [(7.0, 0.35), (3.4, 0.25)] {
        let ring = [(far * scale, 0.0), ((far - thick * 2.0) * scale, 0.01)];
        turned(mesh, top + 0.03 * Vec3::Y, &ring, 36, |_| WHITE);
    }
    let cabin = top + round(turn, 10.2 * scale);
    floor(
        mesh,
        cabin + 1.8 * scale * Vec3::Y,
        2.4 * scale,
        2.2 * scale,
        paint,
    );
    let stem = [cabin, cabin + 1.4 * scale * Vec3::Y];
    tube(mesh, &stem, 1.3 * scale, 1.3 * scale, WHITE);
}

fn deck(mesh: &mut MeshBuilder, foot: Vec3, scale: f32) {
    let wide = 25.0 * scale;
    let line = [
        (0.8 * wide, -DECK - 6.0),
        (0.82 * wide, -0.5 * DECK),
        (0.98 * wide, -0.3 * DECK),
        (wide, -0.1 * DECK),
        (0.98 * wide, 0.0),
        (0.9 * wide, 0.0),
        (0.0, 0.0),
    ];
    turned(mesh, foot, &line, 48, |k| match k {
        2 | 3 => PAINTS[0],
        5 => GREY,
        _ => WHITE,
    });
}

/// Where a building stands: on the ground, or on a deck over the sea.
pub fn foot(terrain: &Terrain, at: Vec2) -> Vec3 {
    let ground = terrain.height(at);
    let high = if ground < SEA_LEVEL + 0.5 {
        SEA_LEVEL + DECK
    } else {
        ground - 0.15
    };
    at.extend(high).xzy()
}

/// All of a town that is built here, in one mesh.
pub fn built(terrain: &Terrain, town: &[Building]) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    for (k, building) in town.iter().enumerate() {
        let (turn, scale) = (building.heading, building.scale);
        let foot = foot(terrain, building.at);
        let own = |n: u32| random01(k as u32 * 23 + n);
        if building.modelled {
            continue;
        }
        match building.kind {
            Kind::House => house(&mut mesh, foot, turn, scale, own),
            Kind::Pair => pair(&mut mesh, foot, turn, scale, own),
            Kind::Tower => tower(&mut mesh, foot, scale, own),
            Kind::Capsule => capsule(&mut mesh, foot, turn, scale, own),
            Kind::Hall => hall(&mut mesh, foot, turn, scale),
            Kind::Pad => pad(&mut mesh, foot, turn, scale),
            Kind::Deck => deck(&mut mesh, foot, scale),
        }
    }
    mesh
}

/// A flying car 5 m long, its nose to -X, as the buses', painted one of so
/// many colours.
pub fn car(kind: usize) -> Mesh {
    let paint = PAINTS[kind % PAINTS.len()];
    let mut mesh = MeshBuilder::default();
    let body = [
        (0.0, -2.5),
        (0.55, -2.3),
        (0.95, -1.5),
        (1.1, 0.0),
        (0.95, 1.4),
        (0.5, 2.3),
        (0.0, 2.45),
    ];
    // (Round a level line: `u` round it, `v` from its nose to its tail.)
    let along =
        |mesh: &mut MeshBuilder, high: f32, low: f32, tall: f32, from: f32, to: f32, of: Color| {
            surface(
                mesh,
                (20, 14),
                |u, v| {
                    let at = outline(&body, from.lerp(to, v));
                    let way = Vec2::from_angle(TAU * u);
                    let up = if way.x > 0.0 { tall } else { low };
                    Vec3::new(at.y, high + way.x * at.x * up, way.y * at.x)
                },
                |u, _| {
                    let under = (TAU * u).cos() < -0.35;
                    Paint::from(if under { GREY } else { of })
                },
            );
        };
    along(&mut mesh, 0.0, 0.5, 0.55, 0.0, 1.0, paint);
    // Its canopy, and its fins and its thrusters.
    ball(
        &mut mesh,
        Vec3::new(-0.25, 0.38, 0.0),
        Vec3::new(1.25, 0.72, 0.78),
        18,
        GLASS,
    );
    for side in [1.0, -1.0] {
        let fin = Transform::from_xyz(1.95, 0.62, side * 0.62)
            .with_rotation(Quat::from_rotation_z(-0.35) * Quat::from_rotation_x(side * 0.25));
        block(&mut mesh, fin, Vec3::new(0.9, 0.75, 0.09), paint);
        for end in [-1.1, 1.2] {
            let pod = Vec3::new(end, -0.32, side * 1.0);
            ball(&mut mesh, pod, Vec3::new(0.62, 0.3, 0.3), 12, WHITE);
            let glow = pod - 0.26 * Vec3::Y;
            ball(
                &mut mesh,
                glow,
                Vec3::new(0.3, 0.08, 0.2),
                8,
                Color::srgb(0.6, 0.85, 0.95),
            );
        }
    }
    mesh.build()
}
