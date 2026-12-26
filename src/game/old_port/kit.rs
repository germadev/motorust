//! What the old city on the bay is put together from: the stuffs its material
//! tells apart (`stone.wgsl`), over the shapes Space Station's works are made
//! of ([`crate::game::space::kit`]).

use bevy::asset::{Asset, embedded_asset};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use motorust_engine::world::Assets3d;
use motorust_engine::world::quads::MeshBuilder;

pub use crate::game::space::kit::{bar, boxed, drum, slab};

/// Its colours, each told what it is of by its alpha.
const fn of(red: f32, green: f32, blue: f32, stuff: f32) -> Color {
    Color::srgba(red, green, blue, stuff)
}
const COURSES: f32 = 1.0;
const PAVING: f32 = 0.9;
const TILED: f32 = 0.8;
const DRESSED: f32 = 0.7;
const SLATTED: f32 = 0.6;
const GLASSY: f32 = 0.5;
const LEADEN: f32 = 0.4;
const PAINTED: f32 = 0.2;
/// The walls of the city, and those of its houses.
pub const WALL: Color = of(0.75, 0.7, 0.6, COURSES);
pub const HOUSES: [Color; 5] = [
    of(0.83, 0.79, 0.69, COURSES),
    of(0.8, 0.74, 0.62, COURSES),
    of(0.86, 0.83, 0.75, COURSES),
    of(0.78, 0.74, 0.66, COURSES),
    of(0.84, 0.77, 0.63, COURSES),
];
pub const STREET: Color = of(0.77, 0.74, 0.68, PAVING);
pub const TILES: [Color; 4] = [
    of(0.76, 0.36, 0.2, TILED),
    of(0.7, 0.34, 0.2, TILED),
    of(0.79, 0.42, 0.25, TILED),
    of(0.66, 0.38, 0.26, TILED),
];
pub const FRAME: Color = of(0.87, 0.84, 0.77, DRESSED);
pub const WHITE_STONE: Color = of(0.9, 0.88, 0.83, DRESSED);
pub const SHADED: Color = of(0.3, 0.27, 0.23, DRESSED);
pub const SHUTTERS: [Color; 3] = [
    of(0.12, 0.27, 0.19, SLATTED),
    of(0.15, 0.31, 0.24, SLATTED),
    of(0.23, 0.33, 0.27, SLATTED),
];
pub const GLASS: Color = of(0.07, 0.08, 0.09, GLASSY);
pub const LEAD: Color = of(0.5, 0.56, 0.55, LEADEN);
pub const DOOR: Color = of(0.24, 0.17, 0.11, PAINTED);
pub const IRON: Color = of(0.1, 0.1, 0.1, PAINTED);
pub const LINE: Color = of(0.93, 0.93, 0.9, PAINTED);
pub const RED: Color = of(0.68, 0.1, 0.08, PAINTED);
pub const CANVAS: Color = of(0.88, 0.84, 0.74, PAINTED);
pub const GOLD: Color = of(0.82, 0.62, 0.26, PAINTED);
pub const CLOTHS: [Color; 5] = [
    of(0.85, 0.84, 0.8, PAINTED),
    of(0.6, 0.17, 0.14, PAINTED),
    of(0.26, 0.42, 0.58, PAINTED),
    of(0.86, 0.72, 0.36, PAINTED),
    of(0.8, 0.8, 0.84, PAINTED),
];

/// A piece of what its material draws, and where it is.
#[derive(Component)]
pub struct Stone;

/// Puts `mesh` in the world, drawn with its material.
pub fn put(
    world: &mut ChildSpawnerCommands,
    assets: &mut Assets3d,
    mesh: MeshBuilder,
    at: Transform,
) {
    if !mesh.is_empty() {
        world.spawn((Mesh3d(assets.meshes.add(mesh.build())), Stone, at));
    }
}

/// A flat piece through `corners`, in turn, facing `out`, on coordinates in
/// metres along it and up it, from where the world's are nought: what is laid
/// on it goes on from one piece to the next.
pub fn flat(mesh: &mut MeshBuilder, corners: [Vec3; 4], out: Vec3, color: Color) {
    let out = out.normalize_or(Vec3::Y);
    let along = if out.y.abs() > 0.95 {
        Vec3::X
    } else {
        Vec3::Y.cross(out).normalize()
    };
    let up = out.cross(along);
    let on = corners.map(|at| (at, Vec2::new(at.dot(along), at.dot(up))));
    mesh.quad(on, out, color);
}

pub type Built = ExtendedMaterial<StandardMaterial, Detail>;

/// Its own material (`stone.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Detail {}

impl MaterialExtension for Detail {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/old_port/stone.wgsl".into()
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "stone.wgsl");
    app.add_plugins(MaterialPlugin::<Built>::default())
        .add_systems(Update, dress);
}

/// Gives the pieces their material as they come into the world.
fn dress(
    mut commands: Commands,
    mut materials: ResMut<Assets<Built>>,
    mut made: Local<Option<Handle<Built>>>,
    pieces: Query<Entity, Added<Stone>>,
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
