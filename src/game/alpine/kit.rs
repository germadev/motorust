//! What Puerto Alpino's village, its railway and its gallery are put together
//! from: the stuffs its material tells apart (`alpine.wgsl`), over the shapes
//! Space Station's works are made of ([`crate::game::space::kit`]).

use bevy::asset::{Asset, embedded_asset};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use motorust_engine::world::Assets3d;
use motorust_engine::world::quads::MeshBuilder;

pub use crate::game::space::kit::{boxed, drum, lathe, sheet, slab};

/// Its colours, each told what it is of by its alpha.
const fn of(red: f32, green: f32, blue: f32, stuff: f32) -> Color {
    Color::srgba(red, green, blue, stuff)
}
const PLASTERED: f32 = 1.0;
const LOGS: f32 = 0.8;
const TURFED: f32 = 0.7;
const SHINGLED: f32 = 0.6;
const GLASSY: f32 = 0.5;
const MASONRY: f32 = 0.4;
const CAST: f32 = 0.3;
const PAINTED: f32 = 0.2;
const RAILBED: f32 = 0.1;
const HIDES: f32 = 0.0;
pub const PLASTER: Color = of(0.85, 0.82, 0.74, PLASTERED);
pub const CREAM: Color = of(0.84, 0.76, 0.6, PLASTERED);
pub const WOODS: [Color; 4] = [
    of(0.42, 0.26, 0.14, LOGS),
    of(0.34, 0.2, 0.11, LOGS),
    of(0.5, 0.33, 0.18, LOGS),
    of(0.29, 0.2, 0.14, LOGS),
];
pub const SHINGLES: [Color; 3] = [
    of(0.33, 0.29, 0.26, SHINGLED),
    of(0.4, 0.27, 0.2, SHINGLED),
    of(0.29, 0.3, 0.31, SHINGLED),
];
pub const COPPER: Color = of(0.3, 0.45, 0.38, SHINGLED);
pub const GLASS: Color = of(0.06, 0.09, 0.12, GLASSY);
pub const STONE: Color = of(0.6, 0.58, 0.53, MASONRY);
pub const PALE_STONE: Color = of(0.74, 0.71, 0.64, MASONRY);
pub const CONCRETE: Color = of(0.6, 0.59, 0.56, CAST);
pub const TURF: Color = of(0.27, 0.36, 0.13, TURFED);
/// Beams and rails, painted or oiled.
pub const TIMBER: Color = of(0.25, 0.15, 0.09, PAINTED);
pub const WHITE: Color = of(0.86, 0.85, 0.81, PAINTED);
pub const RED: Color = of(0.62, 0.09, 0.07, PAINTED);
pub const GREEN: Color = of(0.14, 0.3, 0.2, PAINTED);
pub const BLUE: Color = of(0.2, 0.34, 0.46, PAINTED);
pub const YELLOW: Color = of(0.84, 0.63, 0.12, PAINTED);
pub const GOLD: Color = of(0.8, 0.6, 0.25, PAINTED);
pub const STEEL: Color = of(0.45, 0.46, 0.47, PAINTED);
pub const DARK: Color = of(0.09, 0.09, 0.1, PAINTED);
pub const LEAF: Color = of(0.2, 0.34, 0.12, PAINTED);
pub const HAY: Color = of(0.68, 0.55, 0.28, PLASTERED);
pub const BALLAST: Color = of(0.5, 0.47, 0.44, RAILBED);
pub const HIDE: [Color; 3] = [
    of(0.42, 0.22, 0.11, HIDES),
    of(0.13, 0.11, 0.1, HIDES),
    of(0.55, 0.36, 0.2, HIDES),
];

/// A piece of what its material draws, and where it is.
#[derive(Component)]
pub struct Alpine;

/// Puts `mesh` in the world, drawn with its material.
pub fn put(
    world: &mut ChildSpawnerCommands,
    assets: &mut Assets3d,
    mesh: MeshBuilder,
    at: Transform,
) {
    if !mesh.is_empty() {
        world.spawn((Mesh3d(assets.meshes.add(mesh.build())), Alpine, at));
    }
}

/// A bar from `a` to `b`, `thick` metres each way.
pub fn bar(mesh: &mut MeshBuilder, a: Vec3, b: Vec3, thick: f32, color: Color) {
    mesh.beam(a, b, thick, thick, color);
}

/// A flat piece through `corners`, in turn, facing `out`, on coordinates in
/// metres along it and up it.
pub fn flat(mesh: &mut MeshBuilder, corners: [Vec3; 4], out: Vec3, color: Color) {
    let along = (corners[1] - corners[0]).normalize_or(Vec3::X);
    let up = out.cross(along).normalize_or(Vec3::Y);
    let up = if up.y < 0.0 { -up } else { up };
    let on = corners.map(|at| (at, Vec2::new(at.dot(along), at.dot(up))));
    mesh.quad(on, out, color);
}

pub type Built = ExtendedMaterial<StandardMaterial, Detail>;

/// Its own material (`alpine.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Detail {}

impl MaterialExtension for Detail {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/alpine/alpine.wgsl".into()
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "alpine.wgsl");
    app.add_plugins(MaterialPlugin::<Built>::default())
        .add_systems(Update, dress);
}

/// Gives the pieces their material as they come into the world.
fn dress(
    mut commands: Commands,
    mut materials: ResMut<Assets<Built>>,
    mut made: Local<Option<Handle<Built>>>,
    pieces: Query<Entity, Added<Alpine>>,
) {
    for entity in &pieces {
        let material = made.get_or_insert_with(|| {
            materials.add(Built {
                base: StandardMaterial {
                    reflectance: 0.35,
                    ..default()
                },
                extension: Detail {},
            })
        });
        (commands.entity(entity)).insert(MeshMaterial3d(material.clone()));
    }
}
