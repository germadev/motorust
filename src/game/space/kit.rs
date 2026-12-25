//! What Space Station's works are put together from: shapes with coordinates
//! in metres on them, in the stuffs its material tells apart
//! (`hull.wgsl`), and what is lit.

use std::f32::consts::TAU;

use bevy::asset::{Asset, embedded_asset};
use bevy::light::NotShadowCaster;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use crate::game::shapes::{Paint, outline, surface};
use motorust_engine::world::Assets3d;
use motorust_engine::world::quads::MeshBuilder;

/// Its colours, each told what it is of by its alpha.
const fn of(red: f32, green: f32, blue: f32, stuff: f32) -> Color {
    Color::srgba(red, green, blue, stuff)
}
const PANELS: f32 = 1.0;
const METAL: f32 = 0.8;
const FOILED: f32 = 0.6;
const GLASSY: f32 = 0.5;
const CAST: f32 = 0.4;
const ROCKY: f32 = 0.2;
const CELLS: f32 = 0.0;
pub const WHITE: Color = of(0.83, 0.82, 0.79, PANELS);
pub const GREY: Color = of(0.56, 0.58, 0.6, PANELS);
pub const DARK: Color = of(0.2, 0.21, 0.24, PANELS);
pub const ORANGE: Color = of(0.68, 0.33, 0.14, PANELS);
/// A tank's insulation, sprayed on.
pub const FOAM: Color = of(0.6, 0.31, 0.15, CAST);
pub const FROST: Color = of(0.86, 0.88, 0.9, CAST);
pub const STEEL: Color = of(0.55, 0.57, 0.6, METAL);
pub const IRON: Color = of(0.2, 0.21, 0.23, METAL);
pub const RED_STEEL: Color = of(0.46, 0.16, 0.11, METAL);
pub const RUBBER: Color = of(0.09, 0.09, 0.1, METAL);
pub const FOIL: Color = of(0.78, 0.55, 0.22, FOILED);
pub const GLASS: Color = of(0.05, 0.08, 0.1, GLASSY);
pub const CONCRETE: Color = of(0.56, 0.54, 0.5, CAST);
pub const SOIL: Color = of(0.3, 0.22, 0.15, CAST);
pub const LEAF: Color = of(0.2, 0.36, 0.13, CAST);
pub const BASALT: Color = of(0.42, 0.42, 0.44, ROCKY);
pub const SOLAR: Color = of(0.05, 0.09, 0.24, CELLS);

/// A sheet `size` metres across and up, as [`surface`] lays it.
pub fn sheet(
    mesh: &mut MeshBuilder,
    parts: (usize, usize),
    size: Vec2,
    at: impl Fn(f32, f32) -> Vec3,
    color: impl Fn(f32, f32) -> Color,
) {
    surface(mesh, parts, at, |u, v| {
        Paint::new(color(u, v), Vec2::new(u, v) * size)
    });
}

/// What is round about `at`'s upright: its `profile` (how far out and how
/// high), each piece of it straight, with an edge between it and the next.
pub fn drum(
    mesh: &mut MeshBuilder,
    at: Transform,
    profile: &[(f32, f32)],
    sides: usize,
    color: impl Fn(usize) -> Color,
) {
    for (k, ends) in profile.windows(2).enumerate() {
        let [a, b] = [ends[0], ends[1]].map(Vec2::from);
        if a.distance(b) < 1e-4 {
            continue;
        }
        let around = TAU * a.x.max(b.x);
        // (Its panels a whole number of them round it.)
        let around = (around / 2.6).round().max(1.0) * 2.6;
        let from = if a.y == b.y { 0.0 } else { a.y };
        surface(
            mesh,
            (sides, 1),
            |u, v| {
                let on = a.lerp(b, v);
                let way = Vec2::from_angle(TAU * u) * on.x;
                at.transform_point(Vec3::new(way.x, on.y, way.y))
            },
            |u, v| Paint::new(color(k), Vec2::new(u * around, from + v * a.distance(b))),
        );
    }
}

/// The same, its profile's points joined in a smooth curve of so many `rings`.
pub fn lathe(
    mesh: &mut MeshBuilder,
    at: Transform,
    profile: &[(f32, f32)],
    (sides, rings): (usize, usize),
    color: impl Fn(f32) -> Color,
) {
    let wide = profile.iter().fold(0.0_f32, |wide, on| wide.max(on.0));
    let long: f32 = (profile.windows(2))
        .map(|ends| Vec2::from(ends[0]).distance(ends[1].into()))
        .sum();
    let around = (TAU * wide / 2.6).round().max(1.0) * 2.6;
    sheet(
        mesh,
        (sides, rings),
        Vec2::new(around, long),
        |u, v| {
            let on = outline(profile, v);
            let way = Vec2::from_angle(TAU * u) * on.x.max(0.0);
            at.transform_point(Vec3::new(way.x, on.y, way.y))
        },
        |_, v| color(v),
    );
}

/// A box, `size` metres each way about `at`.
pub fn slab(mesh: &mut MeshBuilder, at: Transform, size: Vec3, color: Color) {
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for way in [1.0, -1.0] {
            let out = axis * way;
            // (What goes up it, or, flat, along it.)
            let up = if axis == Vec3::Y { Vec3::Z } else { Vec3::Y };
            let across = up.cross(axis);
            let on = Vec2::new((across * size).length(), (up * size).length());
            let corner = |s: f32, t: f32| {
                let place = (out + across * s + up * t) * size / 2.0;
                let coordinates = (Vec2::new(s, t) + 1.0) / 2.0 * on;
                (at.transform_point(place), coordinates)
            };
            mesh.quad(
                [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                at.rotation * out,
                color,
            );
        }
    }
}

/// A box from `low` to `high`.
pub fn boxed(mesh: &mut MeshBuilder, low: Vec3, high: Vec3, color: Color) {
    let middle = Transform::from_translation((low + high) / 2.0);
    slab(mesh, middle, high - low, color);
}

/// A bar from `a` to `b`, `thick` metres each way.
pub fn bar(mesh: &mut MeshBuilder, a: Vec3, b: Vec3, thick: f32, color: Color) {
    mesh.beam(a, b, thick, thick, color);
}

/// A lattice tower about `foot`, `half` metres each way out at its foot and
/// `top` at its top, `tall` metres high, in `bays`.
pub fn lattice(
    mesh: &mut MeshBuilder,
    foot: Vec3,
    (half, top, tall): (Vec2, Vec2, f32),
    bays: usize,
    thick: f32,
    color: Color,
) {
    let corner = |k: usize, up: f32| {
        let [x, z] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k % 4].into();
        let out = half.lerp(top, up) * Vec2::new(x, z);
        foot + Vec3::new(out.x, tall * up, out.y)
    };
    for k in 0..4 {
        bar(mesh, corner(k, 0.0), corner(k, 1.0), thick, color);
        for bay in 0..bays {
            let [low, high] = [bay, bay + 1].map(|bay| bay as f32 / bays as f32);
            bar(
                mesh,
                corner(k, high),
                corner(k + 1, high),
                0.7 * thick,
                color,
            );
            let (a, b) = match (bay + k) % 2 {
                0 => (corner(k, low), corner(k + 1, high)),
                _ => (corner(k + 1, low), corner(k, high)),
            };
            bar(mesh, a, b, 0.5 * thick, color);
        }
    }
}

/// A railing along `line`, a metre high.
pub fn railing(mesh: &mut MeshBuilder, line: &[Vec3], color: Color) {
    for ends in line.windows(2) {
        let up = |high: f32| [ends[0], ends[1]].map(|at| at + high * Vec3::Y);
        for high in [0.55, 1.05] {
            let [a, b] = up(high);
            bar(mesh, a, b, 0.07, color);
        }
        bar(mesh, ends[0], up(1.05)[0], 0.07, color);
    }
}

/// A small dish antenna on a stalk, looking `way`.
pub fn aerial(mesh: &mut MeshBuilder, foot: Vec3, wide: f32, way: Vec3) {
    let middle = foot + Vec3::Y * wide * 1.5;
    bar(mesh, foot, middle, 0.12 * wide, STEEL);
    let at = Transform::from_translation(middle)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, way.normalize()));
    let bowl = [
        (0.0, 0.0),
        (0.55, 0.1),
        (1.0, 0.36),
        (1.04, 0.36),
        (0.55, 0.0),
        (0.0, -0.12),
    ];
    let bowl = bowl.map(|(far, up)| (far * wide, up * wide));
    // (Its inside faces up, its back down.)
    drum(mesh, at, &[bowl[5], bowl[4], bowl[3]], 16, |_| GREY);
    drum(mesh, at, &[bowl[2], bowl[1], bowl[0]], 16, |_| WHITE);
    let horn = at.transform_point(Vec3::Y * 0.75 * wide);
    bar(mesh, middle, horn, 0.05 * wide, STEEL);
}

/// The pieces a work is in, by what they are drawn with.
#[derive(Default)]
pub struct Work {
    pub hull: MeshBuilder,
    /// What is of the same, but too fine for its shadow to lie still: a great
    /// net of thin bars, under a low sun and seen in passing, flickers all
    /// over the road. It casts none.
    pub lace: MeshBuilder,
    /// Its windows, warm; its lines of light, cool; its beacons; and what is
    /// clear.
    pub warm: MeshBuilder,
    pub cool: MeshBuilder,
    pub red: MeshBuilder,
    pub clear: MeshBuilder,
}

/// What a piece is drawn with. (Its material is given to it as it comes into
/// the world, see [`dress`].)
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Hull,
    Warm,
    Cool,
    Red,
    Clear,
}

/// A work as it is put in the world, as many times as wanted.
#[derive(Clone)]
pub struct Made(Vec<(Handle<Mesh>, Stuff, bool)>);

impl Work {
    pub fn made(self, assets: &mut Assets3d) -> Made {
        let pieces = [
            // (And whether it casts its shadow.)
            (self.hull, Stuff::Hull, true),
            (self.lace, Stuff::Hull, false),
            (self.warm, Stuff::Warm, false),
            (self.cool, Stuff::Cool, false),
            (self.red, Stuff::Red, false),
            (self.clear, Stuff::Clear, false),
        ];
        Made(
            (pieces.into_iter())
                .filter(|(mesh, ..)| !mesh.is_empty())
                .map(|(mesh, stuff, shades)| (assets.meshes.add(mesh.build()), stuff, shades))
                .collect(),
        )
    }

    /// All of what it is of but its glass and its lights.
    #[cfg(test)]
    pub fn solid(mut self) -> Mesh {
        self.hull.join(self.lace, Transform::IDENTITY);
        self.hull.build()
    }
}

impl Made {
    pub fn put(&self, world: &mut ChildSpawnerCommands, at: Transform) {
        for (mesh, stuff, shades) in &self.0 {
            let mut piece = world.spawn((Mesh3d(mesh.clone()), *stuff, at));
            if !shades {
                piece.insert(NotShadowCaster);
            }
        }
    }
}

pub type Hull = ExtendedMaterial<StandardMaterial, Detail>;

/// The works' own material (`hull.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Detail {}

impl MaterialExtension for Detail {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/space/hull.wgsl".into()
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "hull.wgsl");
    app.add_plugins(MaterialPlugin::<Hull>::default())
        .add_systems(Update, dress);
}

/// What the station's works are drawn with: their hulls, and what is lit.
type Dress = (Handle<Hull>, [Handle<StandardMaterial>; 4]);

/// Gives the station's works their materials as they come into the world.
fn dress(
    mut commands: Commands,
    mut hulls: ResMut<Assets<Hull>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut made: Local<Option<Dress>>,
    pieces: Query<(Entity, &Stuff), Added<Stuff>>,
) {
    if pieces.is_empty() {
        return;
    }
    let (hull, lit) = made.get_or_insert_with(|| {
        let mut glowing = |color: Color, glow: f32| {
            plain.add(StandardMaterial {
                base_color: color,
                emissive: color.to_linear() * glow,
                ..default()
            })
        };
        let lit = [
            glowing(Color::srgb(1.0, 0.8, 0.52), 2.6),
            glowing(Color::srgb(0.62, 0.88, 1.0), 3.2),
            glowing(Color::srgb(1.0, 0.16, 0.08), 6.0),
            plain.add(StandardMaterial {
                base_color: Color::srgba(0.6, 0.82, 0.88, 0.16),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.08,
                reflectance: 0.7,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
        ];
        let hull = hulls.add(Hull {
            base: StandardMaterial {
                reflectance: 0.4,
                ..default()
            },
            extension: Detail {},
        });
        (hull, lit)
    });
    for (entity, stuff) in &pieces {
        let mut entity = commands.entity(entity);
        match stuff {
            Stuff::Hull => entity.insert(MeshMaterial3d(hull.clone())),
            other => entity.insert(MeshMaterial3d(lit[*other as usize - 1].clone())),
        };
    }
}
