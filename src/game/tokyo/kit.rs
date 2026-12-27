//! What Tokio de Noche is put together from: the stuffs its material tells
//! apart (`tokyo.wgsl`), over the shapes Space Station's works are made of
//! ([`crate::game::space::kit`]), and its ground, dealt out in squares, one
//! mesh each, for only those in view to be drawn.

use std::collections::HashMap;

use bevy::asset::{Asset, embedded_asset};
use bevy::light::NotShadowCaster;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use motorust_engine::world::Assets3d;
use motorust_engine::world::quads::MeshBuilder;

pub use crate::game::space::kit::{boxed, drum, slab};

/// A colour, told what it is of by its alpha.
pub const fn of(red: f32, green: f32, blue: f32, stuff: f32) -> Color {
    Color::srgba(red, green, blue, stuff)
}
/// Panes with light behind them, moving pictures, and
/// blossom: its sprays, and the mass of it.
pub const PANES: f32 = 1.5;
pub const SCREEN: f32 = 1.3;
pub const PETALS: f32 = 1.2;
pub const BLOOM: f32 = 1.1;
pub const OFFICE: f32 = 1.0;
pub const FLATS: f32 = 0.9;
pub const CAST: f32 = 0.8;
pub const SIGN: f32 = 0.7;
pub const LIGHT: f32 = 0.6;
pub const SHOP: f32 = 0.5;
pub const WOOD: f32 = 0.4;
pub const TILED: f32 = 0.3;
pub const PAINTED: f32 = 0.2;
/// Lit by lamps at its foot, of whatever it is.
pub const LIT_UP: f32 = 0.1;

pub const ROOF: Color = of(0.2, 0.2, 0.22, CAST);
pub const CONCRETE: Color = of(0.46, 0.46, 0.48, CAST);
pub const STEEL: Color = of(0.4, 0.42, 0.45, PAINTED);
pub const DARK: Color = of(0.07, 0.07, 0.08, PAINTED);
pub const WHITE: Color = of(0.85, 0.85, 0.83, PAINTED);
pub const RED: Color = of(0.66, 0.1, 0.06, PAINTED);
pub const TILES: Color = of(0.15, 0.17, 0.2, TILED);
/// What is lit: a lamp's white, a lantern's paper, a tower's warning lights.
pub const LAMP: Color = of(1.0, 0.82, 0.55, LIGHT);
pub const LANTERN: Color = of(1.0, 0.16, 0.05, LIGHT);
pub const PAPER: Color = of(1.0, 0.72, 0.36, LIGHT);
pub const BEACON: Color = of(1.0, 0.05, 0.03, LIGHT);
/// The colours its signs are lit in.
pub const NEON: [(f32, f32, f32); 8] = [
    (1.0, 0.16, 0.12),
    (0.1, 0.75, 1.0),
    (1.0, 0.72, 0.1),
    (0.95, 0.2, 0.75),
    (0.2, 0.95, 0.45),
    (1.0, 0.95, 0.85),
    (0.45, 0.4, 1.0),
    (1.0, 0.42, 0.08),
];

/// How big the squares are that its pieces are dealt out in (m).
const SQUARE: f32 = 130.0;

/// The city being built: a mesh for each square of ground.
#[derive(Default)]
pub struct City {
    squares: HashMap<IVec2, MeshBuilder>,
}

impl City {
    /// Where to put what stands at `at`.
    pub fn at(&mut self, at: Vec2) -> &mut MeshBuilder {
        let square = (at / SQUARE).floor().as_ivec2();
        self.squares.entry(square).or_default()
    }

    /// Puts `mesh`, made about its foot, where `at` says.
    pub fn stand(&mut self, mesh: MeshBuilder, at: Transform) {
        self.at(at.translation.xz()).join(mesh, at);
    }

    /// How many meshes there are.
    #[cfg(test)]
    pub fn meshes(self) -> Vec<MeshBuilder> {
        self.squares.into_values().collect()
    }

    /// Puts it all in the world.
    pub fn spawn(self, world: &mut ChildSpawnerCommands, assets: &mut Assets3d) {
        for mesh in self.squares.into_values() {
            put(world, assets, mesh, Transform::default());
        }
    }
}

/// A piece of what its material draws.
#[derive(Component)]
pub struct Tokyo;

/// Puts `mesh` in the world, drawn with its material.
pub fn put(
    world: &mut ChildSpawnerCommands,
    assets: &mut Assets3d,
    mesh: MeshBuilder,
    at: Transform,
) {
    if !mesh.is_empty() {
        world.spawn((Mesh3d(assets.meshes.add(mesh.build())), Tokyo, at));
    }
}

/// The light that lamps and signs throw on the road and the pavements: added
/// to what is under it, and gone at its edges.
#[derive(Default)]
pub struct Pools {
    squares: HashMap<IVec2, MeshBuilder>,
}

/// How far over the ground it is laid (m).
const OVER: f32 = 0.09;

impl Pools {
    /// A pool of light of `color` round a place, `size` metres to each side
    /// of it, along and across: `on` says where on the ground a place so far
    /// from its middle is.
    pub fn throw(&mut self, size: Vec2, color: Vec3, on: impl Fn(Vec2) -> Vec3) {
        const PARTS: (usize, usize) = (8, 6);
        let square = (on(Vec2::ZERO).xz() / SQUARE).floor().as_ivec2();
        let mesh = self.squares.entry(square).or_default();
        mesh.sheet(PARTS, |x, y| {
            let t = Vec2::new(x as f32 / PARTS.0 as f32, y as f32 / PARTS.1 as f32) * 2.0 - 1.0;
            let fall = (1.0 - t.length_squared()).max(0.0).powi(2);
            let light = color * fall;
            let color = LinearRgba::new(light.x, light.y, light.z, 1.0).into();
            (on(t * size) + Vec3::Y * OVER, Vec3::Y, t, color)
        });
    }

    #[cfg(test)]
    pub fn meshes(self) -> Vec<MeshBuilder> {
        self.squares.into_values().collect()
    }

    pub fn spawn(self, world: &mut ChildSpawnerCommands, assets: &mut Assets3d) {
        let light = assets.materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Add,
            // (Before what it lies on, where its corners fall short of it.)
            depth_bias: 60.0,
            ..default()
        });
        for mesh in self.squares.into_values() {
            world.spawn((
                Mesh3d(assets.meshes.add(mesh.build())),
                MeshMaterial3d(light.clone()),
                NotShadowCaster,
                Transform::default(),
            ));
        }
    }
}

/// A bar from `a` to `b`, `thick` metres each way.
pub fn bar(mesh: &mut MeshBuilder, a: Vec3, b: Vec3, thick: f32, color: Color) {
    mesh.beam(a, b, thick, thick, color);
}

/// A box of `size` in the middle of `at` with only the sides of it that are
/// seen of what stands against a wall, or is too thin for the rest to be: its
/// front, to +Z, its top, and its two ends if `ends`.
pub fn shown(mesh: &mut MeshBuilder, at: Transform, size: Vec3, color: Color, ends: bool) {
    let half = size / 2.0;
    let mut side = |out: Vec3, along: Vec3| {
        let up = out.cross(along);
        let on = |x: f32, y: f32| {
            let place = (out + along * x + up * y) * half;
            (
                at.transform_point(place),
                Vec2::new((place * along).element_sum(), (place * up).element_sum()),
            )
        };
        let corners = [on(-1.0, -1.0), on(1.0, -1.0), on(1.0, 1.0), on(-1.0, 1.0)];
        mesh.quad(corners, at.rotation * out, color);
    };
    side(Vec3::Z, Vec3::X);
    side(Vec3::Y, Vec3::X);
    if ends {
        side(Vec3::X, Vec3::NEG_Z);
        side(Vec3::NEG_X, Vec3::Z);
    }
}

/// How many signs of each kind the picture of them has.
pub const SIGNS: u32 = 16;

/// Which of the picture's signs one is: an upright one, or a lying one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    Upright(u32),
    Lying(u32),
}

impl Said {
    /// Where it is in the picture: its low corner, and its size.
    pub fn place(self) -> (Vec2, Vec2) {
        match self {
            Said::Upright(k) => (
                Vec2::new((k % SIGNS) as f32 / 16.0, 0.0),
                Vec2::new(1.0 / 16.0, 0.5),
            ),
            Said::Lying(k) => (
                Vec2::new((k % 4) as f32 / 4.0, 0.5 + (k % SIGNS / 4) as f32 / 8.0),
                Vec2::new(0.25, 0.125),
            ),
        }
    }
}

/// How a sign is lit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Its letters and its rim, on a dark panel.
    Neon,
    /// All of its panel, its letters white on it.
    Filled,
    /// A white panel, its letters dark on it in its colour.
    White,
}

impl Look {
    /// The boards of a street, as `random` has them: more of them lit panels
    /// than letters of light.
    pub fn of(random: f32) -> Self {
        match random {
            r if r < 0.3 => Self::Neon,
            r if r < 0.76 => Self::Filled,
            _ => Self::White,
        }
    }
}

/// A sign lit in `color` in the middle of `at`, facing its +Z, `size` metres
/// wide and high.
pub fn sign(mesh: &mut MeshBuilder, at: Transform, size: Vec2, said: Said, color: (f32, f32, f32)) {
    board(mesh, at, size, said, color, Look::Neon);
}

/// The same, lit as `look` says.
pub fn board(
    mesh: &mut MeshBuilder,
    at: Transform,
    size: Vec2,
    said: Said,
    (red, green, blue): (f32, f32, f32),
    look: Look,
) {
    let (corner, part) = said.place();
    // (Told by which picture's width along it is, as if there were three side
    // by side: `tokyo.wgsl`.)
    let corner = corner + Vec2::X * look as u32 as f32;
    let on = |x: f32, y: f32| {
        let place = at.transform_point(Vec3::new(x * size.x, y * size.y, 0.0));
        (place, corner + part * Vec2::new(0.5 + x, 0.5 - y))
    };
    let corners = [on(-0.5, -0.5), on(0.5, -0.5), on(0.5, 0.5), on(-0.5, 0.5)];
    mesh.quad(corners, at.rotation * Vec3::Z, of(red, green, blue, SIGN));
}

/// A sign's box: its two faces, and its edges dark.
pub fn sign_box(
    mesh: &mut MeshBuilder,
    at: Transform,
    size: Vec2,
    said: Said,
    color: (f32, f32, f32),
) {
    board_box(mesh, at, size, said, color, Look::Neon);
}

/// The same, lit as `look` says.
pub fn board_box(
    mesh: &mut MeshBuilder,
    at: Transform,
    size: Vec2,
    said: Said,
    color: (f32, f32, f32),
    look: Look,
) {
    const DEEP: f32 = 0.34;
    slab(mesh, at, size.extend(DEEP), DARK);
    let front = at * Transform::from_xyz(0.0, 0.0, DEEP / 2.0 + 0.02);
    let back = at
        * Transform::from_xyz(0.0, 0.0, -DEEP / 2.0 - 0.02)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI));
    board(mesh, front, size, said, color, look);
    board(mesh, back, size, said, color, look);
}

pub type Built = ExtendedMaterial<StandardMaterial, Lit>;

/// Its own material (`tokyo.wgsl`), with the picture of its signs' letters.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Lit {
    #[texture(100)]
    #[sampler(101)]
    letters: Handle<Image>,
}

impl MaterialExtension for Lit {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/tokyo/tokyo.wgsl".into()
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "tokyo.wgsl");
    app.add_plugins(MaterialPlugin::<Built>::default())
        .add_systems(Update, dress);
}

/// Gives the pieces their material as they come into the world.
fn dress(
    mut commands: Commands,
    mut materials: ResMut<Assets<Built>>,
    server: Res<AssetServer>,
    mut made: Local<Option<Handle<Built>>>,
    pieces: Query<Entity, Added<Tokyo>>,
) {
    for entity in &pieces {
        let material = made.get_or_insert_with(|| {
            materials.add(Built {
                base: StandardMaterial {
                    reflectance: 0.35,
                    ..default()
                },
                extension: Lit {
                    letters: server.load("textures/tokyo_signs.png"),
                },
            })
        });
        (commands.entity(entity)).insert(MeshMaterial3d(material.clone()));
    }
}
