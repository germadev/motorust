//! What Selva del Jaguar's city and its forest are put together from: the
//! stuffs its material tells apart (`jungle.wgsl`), over the shapes Space
//! Station's works are made of ([`crate::game::space::kit`]).

use bevy::asset::{Asset, embedded_asset};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use motorust_engine::world::Assets3d;
use motorust_engine::world::quads::MeshBuilder;

pub use crate::game::space::kit::{boxed, drum, sheet, slab};

/// Its colours, each told what it is of by its alpha.
const fn of(red: f32, green: f32, blue: f32, stuff: f32) -> Color {
    Color::srgba(red, green, blue, stuff)
}
const STONY: f32 = 1.7;
const RIBBED: f32 = 1.6;
const LANCES: f32 = 1.5;
const ROCKY: f32 = 1.4;
const CANES: f32 = 1.3;
const STARS: f32 = 1.2;
const NEEDLES: f32 = 1.1;
const BLOCKS: f32 = 1.0;
const SPRAYED: f32 = 0.9;
const CARVED: f32 = 0.8;
const STUCCOED: f32 = 0.7;
const THATCHED: f32 = 0.6;
const FRONDS: f32 = 0.5;
const BLADES: f32 = 0.4;
const CROWNS: f32 = 0.3;
const BARKED: f32 = 0.2;
const TRODDEN: f32 = 0.1;
const TIMBERED: f32 = 0.0;
/// The city's limestone, grey with the rain, and the white of its causeways.
pub const STONE: Color = of(0.62, 0.59, 0.51, BLOCKS);
pub const DARK_STONE: Color = of(0.47, 0.46, 0.41, BLOCKS);
pub const WHITE_STONE: Color = of(0.78, 0.75, 0.66, BLOCKS);
pub const RELIEF: Color = of(0.64, 0.6, 0.5, CARVED);
pub const RED_RELIEF: Color = of(0.55, 0.25, 0.17, CARVED);
pub const STUCCO: Color = of(0.58, 0.22, 0.15, STUCCOED);
pub const CREAM: Color = of(0.75, 0.68, 0.54, STUCCOED);
/// What is sculpted, bare, and what is left of its paint: ochre, red, blue-green, and
/// the black of its spots.
pub const WORN: Color = of(0.6, 0.56, 0.47, STUCCOED);
pub const OCHRE: Color = of(0.53, 0.43, 0.29, STUCCOED);
pub const FADED_RED: Color = of(0.46, 0.25, 0.18, STUCCOED);
pub const FADED_BLUE: Color = of(0.3, 0.4, 0.37, STUCCOED);
pub const SOOT: Color = of(0.15, 0.13, 0.11, STUCCOED);
/// Inside a doorway.
pub const SHADE: Color = of(0.05, 0.045, 0.04, TIMBERED);
pub const THATCH: Color = of(0.52, 0.42, 0.26, THATCHED);
pub const FROND: [Color; 3] = [
    of(0.2, 0.38, 0.1, FRONDS),
    of(0.27, 0.42, 0.13, FRONDS),
    of(0.14, 0.31, 0.1, FRONDS),
];
pub const BLADE: [Color; 3] = [
    of(0.21, 0.41, 0.12, BLADES),
    of(0.13, 0.32, 0.12, BLADES),
    of(0.33, 0.47, 0.14, BLADES),
];
pub const CROWN: [Color; 4] = [
    of(0.2, 0.33, 0.12, CROWNS),
    of(0.28, 0.39, 0.14, CROWNS),
    of(0.15, 0.28, 0.12, CROWNS),
    of(0.36, 0.42, 0.16, CROWNS),
];
/// The same, of a spray of leaves that stands out of it.
pub fn spray_of(crown: Color) -> Color {
    crown.with_alpha(SPRAYED)
}
/// The same, of a tuft of needles, of maple leaves and of bamboo's.
pub fn needles_of(crown: Color) -> Color {
    crown.with_alpha(NEEDLES)
}
pub fn stars_of(crown: Color) -> Color {
    crown.with_alpha(STARS)
}
pub fn lances_of(crown: Color) -> Color {
    crown.with_alpha(LANCES)
}
/// A tree's crown, and a cane, of any colour.
pub const fn crown_of(red: f32, green: f32, blue: f32) -> Color {
    of(red, green, blue, CROWNS)
}
pub const fn cane_of(red: f32, green: f32, blue: f32) -> Color {
    of(red, green, blue, CANES)
}
/// A broad leaf, a frond, a bark, the ribbed skin of a cactus and bare stone
/// (with no moss on it), of any colour.
pub const fn blade_of(red: f32, green: f32, blue: f32) -> Color {
    of(red, green, blue, BLADES)
}
pub const fn frond_of(red: f32, green: f32, blue: f32) -> Color {
    of(red, green, blue, FRONDS)
}
pub const fn bark_of(red: f32, green: f32, blue: f32) -> Color {
    of(red, green, blue, BARKED)
}
pub const fn ribbed_of(red: f32, green: f32, blue: f32) -> Color {
    of(red, green, blue, RIBBED)
}
pub const fn stone_of(red: f32, green: f32, blue: f32) -> Color {
    of(red, green, blue, STONY)
}
pub const ROCK: Color = of(0.42, 0.4, 0.36, ROCKY);
pub const RED_BARK: Color = of(0.42, 0.25, 0.17, BARKED);
pub const PALE_BARK: Color = of(0.53, 0.5, 0.43, BARKED);
pub const BARK: Color = of(0.33, 0.26, 0.19, BARKED);
pub const LIANA: Color = of(0.23, 0.25, 0.13, BARKED);
pub const EARTH: Color = of(0.4, 0.275, 0.185, TRODDEN);
pub const WOOD: Color = of(0.36, 0.25, 0.15, TIMBERED);
pub const FRUIT: Color = of(0.72, 0.5, 0.12, TIMBERED);
pub const JADE: Color = of(0.12, 0.42, 0.31, TIMBERED);
pub const OBSIDIAN: Color = of(0.03, 0.03, 0.035, TIMBERED);
pub const BONE: Color = of(0.82, 0.78, 0.66, TIMBERED);

/// A piece of what its material draws, and where it is.
#[derive(Component)]
pub struct Jungle;

/// Puts `mesh` in the world, drawn with its material.
pub fn put(
    world: &mut ChildSpawnerCommands,
    assets: &mut Assets3d,
    mesh: MeshBuilder,
    at: Transform,
) {
    if !mesh.is_empty() {
        world.spawn((Mesh3d(assets.meshes.add(mesh.build())), Jungle, at));
    }
}

/// A block of masonry standing on `at`: `foot` metres out each way at its
/// foot and `top` at its top, `tall` metres high.
pub fn battered(
    mesh: &mut MeshBuilder,
    at: Transform,
    foot: Vec2,
    top: Vec2,
    tall: f32,
    color: Color,
) {
    let corner = |half: Vec2, s: f32, t: f32, y: f32| {
        at.transform_point(Vec3::new(half.x * s, y, half.y * t))
    };
    for (s, t) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let out = at.rotation * Vec3::new(s, 0.0, t);
        // Its ends across, seen from outside.
        let ends = [-1.0, 1.0].map(|end: f32| if s == 0.0 { (end, t) } else { (s, end) });
        let wide = |half: Vec2| if s == 0.0 { half.x } else { half.y };
        let [a, b] = ends;
        mesh.quad(
            [
                (corner(foot, a.0, a.1, 0.0), Vec2::new(-wide(foot), 0.0)),
                (corner(foot, b.0, b.1, 0.0), Vec2::new(wide(foot), 0.0)),
                (corner(top, b.0, b.1, tall), Vec2::new(wide(top), tall)),
                (corner(top, a.0, a.1, tall), Vec2::new(-wide(top), tall)),
            ],
            out,
            color,
        );
    }
    let lid = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(s, t)| (corner(top, s, t, tall), Vec2::new(s, t) * top));
    mesh.quad(lid, at.rotation * Vec3::Y, color);
}

pub type Built = ExtendedMaterial<StandardMaterial, Detail>;

/// Its own material (`jungle.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Detail {}

impl MaterialExtension for Detail {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/jungle/jungle.wgsl".into()
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "jungle.wgsl");
    app.add_plugins(MaterialPlugin::<Built>::default())
        .add_systems(Update, dress);
}

/// Gives the pieces their material as they come into the world.
fn dress(
    mut commands: Commands,
    mut materials: ResMut<Assets<Built>>,
    mut made: Local<Option<Handle<Built>>>,
    pieces: Query<Entity, Added<Jungle>>,
) {
    for entity in &pieces {
        let material = made.get_or_insert_with(|| {
            materials.add(Built {
                base: StandardMaterial {
                    reflectance: 0.3,
                    // Leaves are seen from under too.
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                },
                extension: Detail {},
            })
        });
        (commands.entity(entity)).insert(MeshMaterial3d(material.clone()));
    }
}
