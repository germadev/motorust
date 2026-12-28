//! What Rivendell's halls stand on and what joins them: courts of pale stone
//! built out from the rock, an arcade down their walls and a balustrade round
//! them; flights of steps from one to another; and falls of white water
//! between them, down into the lake before them.

use std::f32::consts::TAU;

use bevy::asset::{Asset, embedded_asset};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use crate::game::alpine::kit::{bar, boxed, flat, slab};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::terrain::Terrain;

/// Its stone, pale and warm, and what is in the shade of its arches (masonry
/// to the kit's material, as [`crate::game::alpine::kit::PALE_STONE`]).
const STONE: Color = Color::srgba(0.86, 0.81, 0.71, 0.4);
const SHADE: Color = Color::srgba(0.42, 0.4, 0.37, 0.4);
/// How far apart the piers of an arcade are, about, how high its arches are
/// at most and the balustrade (m).
const BAY: f32 = 3.6;
const ARCH: f32 = 6.0;
const RAIL: f32 = 1.05;
/// How far over the ground of its middle a court's floor is (m).
const FLOOR: f32 = 0.25;
/// How high a step is (m).
const STEP: f32 = 0.3;

/// What is built about Rivendell's halls (see [`super::MiddleEarth`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rivendell {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub courts: &'static [Court],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub stairs: &'static [Stair],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub falls: &'static [Fall],
    /// The lake that mirrors its halls: a circle about it, over whose
    /// water alone they are drawn mirrored.
    pub lake: Lake,
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lake {
    pub center: Vec2,
    pub radius: f32,
}

/// A round court, its floor level with the ground of its middle.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Court {
    pub center: Vec2,
    pub radius: f32,
}

/// Steps from one place on the ground to another, `wide` metres wide.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stair {
    pub from: Vec2,
    pub to: Vec2,
    pub wide: f32,
}

/// Water falling down the ground from one place to another.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fall {
    pub from: Vec2,
    pub to: Vec2,
    pub wide: f32,
}

/// The white water's material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct WhiteWater {
    #[uniform(0)]
    light: Vec4,
}

impl Material for WhiteWater {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/middle_earth/falls.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// A mesh of falling water: given its material as it comes into the world.
#[derive(Component)]
pub(super) struct Falling;

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "falls.wgsl");
    app.add_plugins(MaterialPlugin::<WhiteWater>::default())
        .add_systems(Update, dress);
}

fn dress(
    mut commands: Commands,
    mut materials: ResMut<Assets<WhiteWater>>,
    falls: Query<Entity, Added<Falling>>,
) {
    for fall in &falls {
        let material = materials.add(WhiteWater {
            light: Vec4::new(0.92, 0.95, 0.97, 1.0),
        });
        commands
            .entity(fall)
            .insert((MeshMaterial3d(material), NotShadowCaster));
    }
}

/// How high a court's floor is.
pub(super) fn floor(terrain: &Terrain, court: &Court) -> f32 {
    terrain.height(court.center) + FLOOR
}

/// A court: its floor, and round it, wherever the ground is lower, its wall
/// down to it, an arcade on it where it is high enough, and a balustrade but
/// where steps come up to it.
pub(super) fn court(mesh: &mut MeshBuilder, terrain: &Terrain, court: &Court, stairs: &[Stair]) {
    let top = floor(terrain, court);
    let bays = (TAU * court.radius / BAY).round().max(8.0) as usize;
    let on = |turn: f32, out: f32, up: f32| {
        let at = court.center + Vec2::from_angle(turn) * out;
        Vec3::new(at.x, up, at.y)
    };
    let middle = Vec3::new(court.center.x, top, court.center.y);
    for bay in 0..bays {
        let [a, b] = [bay, bay + 1].map(|k| k as f32 / bays as f32 * TAU);
        let turn = (a + b) / 2.0;
        let r = court.radius;
        let way = Vec2::from_angle(turn);
        let out = Vec3::new(way.x, 0.0, way.y);
        flat(
            mesh,
            [on(a, r, top), on(b, r, top), middle, middle],
            Vec3::Y,
            STONE,
        );
        // The lowest of the ground at its foot, across the bay.
        let ground = [a, turn, b]
            .map(|turn| terrain.height(court.center + Vec2::from_angle(turn) * r))
            .into_iter()
            .fold(f32::MAX, f32::min);
        if ground > top - 0.2 {
            continue;
        }
        let foot = ground - 0.8;
        flat(
            mesh,
            [on(a, r, foot), on(b, r, foot), on(b, r, top), on(a, r, top)],
            out,
            STONE,
        );
        // A pier, and along the top a moulding.
        bar(mesh, on(a, r, foot), on(a, r, top), 0.7, STONE);
        bar(
            mesh,
            on(a, r + 0.15, top - 0.2),
            on(b, r + 0.15, top - 0.2),
            0.45,
            STONE,
        );
        // A pointed arch, in the shade.
        let tall = (top - 0.8 - ground).min(ARCH);
        if tall > 2.2 {
            let half = 0.36 * (b - a);
            let low = top - 0.8 - tall;
            for (from, to) in [(0.0, 0.5), (0.5, 0.8), (0.8, 1.0)] {
                // (As wide up to half its height, and then closing in.)
                let wide = |up: f32| half * (1.0 - ((up - 0.5).max(0.0) * 2.0).powi(2));
                let corner =
                    |up: f32, side: f32| on(turn + side * wide(up), r + 0.06, low + up * tall);
                flat(
                    mesh,
                    [
                        corner(from, -1.0),
                        corner(from, 1.0),
                        corner(to, 1.0),
                        corner(to, -1.0),
                    ],
                    out,
                    SHADE,
                );
            }
        }
        let gate = court.center + way * r;
        let steps = (stairs.iter()).any(|stair| {
            [stair.from, stair.to]
                .iter()
                .any(|end| end.distance(gate) < stair.wide / 2.0 + BAY / 2.0)
        });
        if !steps {
            let r = r - 0.2;
            for k in 0..3 {
                let turn = a + (b - a) * k as f32 / 3.0;
                let thick = if k == 0 { 0.34 } else { 0.16 };
                bar(
                    mesh,
                    on(turn, r, top),
                    on(turn, r, top + RAIL),
                    thick,
                    STONE,
                );
            }
            bar(
                mesh,
                on(a, r, top + RAIL),
                on(b, r, top + RAIL),
                0.26,
                STONE,
            );
        }
    }
}

/// A flight of steps between two places, solid down to the ground, a low
/// wall down either side.
pub(super) fn stair(mesh: &mut MeshBuilder, stair: &Stair, ends: [f32; 2]) {
    let [from, to] =
        [(stair.from, ends[0]), (stair.to, ends[1])].map(|(at, up)| Vec3::new(at.x, up, at.y));
    let steps = ((to.y - from.y).abs() / STEP).ceil().max(1.0);
    let along = (to - from).with_y(0.0);
    let turned = Quat::from_rotation_y(along.x.atan2(along.z));
    let deep = along.length() / steps;
    for k in 0..steps as usize {
        let at = from.lerp(to, (k as f32 + 0.5) / steps);
        // (Down into the ground under it.)
        let place = Transform::from_translation(at - Vec3::Y * 1.5).with_rotation(turned);
        slab(mesh, place, Vec3::new(stair.wide, 3.0 + STEP, deep), STONE);
    }
    let side = turned * Vec3::X * (stair.wide / 2.0 + 0.2);
    for side in [side, -side] {
        let up = Vec3::Y * 0.7;
        bar(mesh, from + side + up, to + side + up, 0.4, STONE);
        for end in [from, to] {
            let low = end + side - Vec3::new(0.35, 1.0, 0.35);
            boxed(mesh, low, end + side + Vec3::new(0.35, 1.3, 0.35), STONE);
        }
    }
}

/// White water down the ground, a little over it, bulging in the middle, and
/// the spray at its foot.
pub(super) fn fall(mesh: &mut MeshBuilder, terrain: &Terrain, fall: &Fall, level: f32) {
    const ACROSS: usize = 4;
    let along = fall.to - fall.from;
    let side = along.normalize_or_zero().perp();
    let steps = (along.length() / 1.2).ceil().max(2.0) as usize;
    let mut down = 0.0;
    let row = |k: usize| {
        let t = k as f32 / steps as f32;
        // As the ground down its middle, or near it, however rough.
        let middle = terrain.height(fall.from + along * t);
        // Wider as it comes down.
        let wide = fall.wide * (0.8 + 0.5 * t);
        [0, 1, 2, 3, 4].map(|c| {
            let u = c as f32 / ACROSS as f32;
            let at = fall.from + along * t + side * (u - 0.5) * wide;
            let up = 0.25 + 0.5 * (4.0 * u * (1.0 - u));
            (
                Vec3::new(
                    at.x,
                    terrain
                        .height(at)
                        .clamp(middle - 0.6, middle + 0.6)
                        .max(level - 0.2)
                        + up,
                    at.y,
                ),
                u,
            )
        })
    };
    for k in 0..steps {
        let [above, below] = [row(k), row(k + 1)];
        let long = above[2].0.distance(below[2].0);
        for c in 0..ACROSS {
            let on = |(at, u): (Vec3, f32), down: f32| (at, Vec2::new(u, down));
            let corners = [
                on(above[c], down),
                on(below[c], down + long),
                on(below[c + 1], down + long),
                on(above[c + 1], down),
            ];
            mesh.quad(corners, Vec3::Y, Color::WHITE);
        }
        down += long;
    }
    // Spray at its foot, in sheets one before another.
    let foot = row(steps)[2].0;
    let ahead = Vec3::new(along.x, 0.0, along.y).normalize_or_zero();
    let side = Vec3::new(side.x, 0.0, side.y) * fall.wide * 1.1;
    for k in 0..3 {
        let at = foot + ahead * (0.8 * k as f32 - 0.6) - Vec3::Y * 0.6;
        let up = Vec3::Y * fall.wide * (0.8 - 0.15 * k as f32);
        let corners = [
            (at - side, Vec2::new(2.0, 0.0)),
            (at + side, Vec2::new(3.0, 0.0)),
            (at + side + up, Vec2::new(3.0, 1.0)),
            (at - side + up, Vec2::new(2.0, 1.0)),
        ];
        mesh.quad(corners, ahead, Color::WHITE);
    }
}
