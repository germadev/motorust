//! What Juguetería is put together from: the stuffs its material tells apart
//! (`shop.wgsl`), what is printed in it (`assets/textures/shop_prints.jpg`,
//! drawn by `tools/shop_pictures.py`), and what is built of them, dealt out
//! in squares, one mesh each, for only those in view to be drawn.

use std::collections::HashMap;
use std::sync::{Mutex, Once, PoisonError};

use bevy::asset::{Asset, embedded_asset};
use bevy::light::NotShadowCaster;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::textures::WorldTextures;

use super::y;

/// A colour, told what it is of by its alpha. (A colour of no stuff, its
/// alpha 1, is of plastic.)
pub const fn of(red: f32, green: f32, blue: f32, stuff: f32) -> Color {
    Color::srgba(red, green, blue, stuff)
}
/// A sign lit from behind and a box's printed card: their pictures are those
/// of the shop's prints (see [`front`] and [`sign`]).
pub const SIGN: f32 = 1.2;
pub const PRINT: f32 = 1.1;
pub const PLUSH: f32 = 0.9;
pub const PAINT: f32 = 0.8;
pub const STEEL: f32 = 0.7;
pub const LIGHT: f32 = 0.6;
pub const WOOD: f32 = 0.5;
const FLOOR: f32 = 0.4;
pub const CARPET: f32 = 0.2;
pub const DARK: f32 = 0.0;

pub const CHROME: Color = of(0.72, 0.74, 0.78, STEEL);
pub const GRAPHITE: Color = of(0.2, 0.21, 0.24, STEEL);
pub const MAPLE: Color = of(0.74, 0.55, 0.34, WOOD);
pub const LAMP: Color = of(1.0, 0.96, 0.88, LIGHT);

/// `color`, of `stuff`, as dark as `shade` says (1 as it is).
pub fn shaded(color: Color, stuff: f32, shade: f32) -> Color {
    let color = color.to_linear() * shade;
    Color::LinearRgba(color.with_alpha(stuff))
}

/// How many fronts of boxes the prints have, and how many signs.
pub const FRONTS: u32 = 32;
pub const SIGNS: u32 = 16;

/// Where the front of box `which` is in the prints: its least corner, and
/// its size.
pub fn front(which: u32) -> (Vec2, Vec2) {
    let size = Vec2::new(1.0 / 8.0, 384.0 / 2048.0);
    // (A little in from its edges, not to show its neighbours'.)
    let inset = Vec2::splat(1.0 / 2048.0);
    let place = Vec2::new((which % 8) as f32, (which % FRONTS / 8) as f32);
    (place * size + inset, size - 2.0 * inset)
}

/// Where sign `which` is in them.
pub fn sign(which: u32) -> (Vec2, Vec2) {
    let size = Vec2::new(0.25, 1.0 / 16.0);
    let place = Vec2::new((which % 4) as f32, (which % SIGNS / 4) as f32);
    (Vec2::new(0.0, 0.75) + place * size, size)
}

/// How big the squares are that its pieces are dealt out in (m).
const SQUARE: f32 = 150.0;

/// The shop being built: a mesh for each square of ground.
#[derive(Default)]
pub struct Shop {
    squares: HashMap<IVec2, MeshBuilder>,
}

impl Shop {
    /// Where to put what stands at `at`.
    pub fn at(&mut self, at: Vec2) -> &mut MeshBuilder {
        let square = (at / SQUARE).floor().as_ivec2();
        self.squares.entry(square).or_default()
    }

    /// Puts `mesh`, made about its foot, where `at` says.
    pub fn stand(&mut self, mesh: MeshBuilder, at: Transform) {
        self.at(at.translation.xz()).join(mesh, at);
    }

    /// Its meshes.
    pub fn meshes(self) -> impl Iterator<Item = Mesh> {
        (self.squares.into_values())
            .filter(|mesh| !mesh.is_empty())
            .map(MeshBuilder::build)
    }
}

/// A picture in the middle of `at`, facing its +Z, `size` metres wide and
/// high: `place` is where it is in the prints, `color` tints it.
pub fn picture(
    mesh: &mut MeshBuilder,
    at: Transform,
    size: Vec2,
    (corner, part): (Vec2, Vec2),
    color: Color,
) {
    let on = |x: f32, y: f32| {
        let place = at.transform_point(Vec3::new(x * size.x, y * size.y, 0.0));
        (place, corner + part * Vec2::new(0.5 + x, 0.5 - y))
    };
    let corners = [on(-0.5, -0.5), on(0.5, -0.5), on(0.5, 0.5), on(-0.5, 0.5)];
    mesh.quad(corners, at.rotation * Vec3::Z, color);
}

/// A sign lit from behind, `wide` metres, in its case, seen from both sides
/// if `both`.
pub fn sign_box(mesh: &mut MeshBuilder, at: Transform, wide: f32, which: u32, both: bool) {
    let size = Vec2::new(wide, wide / 4.0);
    let deep = 0.09 * wide;
    let case = Vec3::new(size.x + 0.5, size.y + 0.5, deep);
    crate::game::space::kit::slab(mesh, at, case, GRAPHITE);
    let white = of(1.0, 1.0, 1.0, SIGN);
    let out = deep / 2.0 + 0.04;
    picture(
        mesh,
        at * Transform::from_xyz(0.0, 0.0, out),
        size,
        sign(which),
        white,
    );
    if both {
        let back = Transform::from_xyz(0.0, 0.0, -out)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI));
        picture(mesh, at * back, size, sign(which), white);
    }
}

/// How far apart the lamps hang, along x and along z, half how big each is
/// (m), and how high they hang over the floor.
pub const LAMPS_EVERY: Vec2 = Vec2::new(26.0, 40.0);
pub const LAMP_HALF: Vec2 = Vec2::new(1.1, 15.0);
pub const LAMPS_UP: f32 = 55.0;

/// What a piece of the shop is drawn with: its own material, over a texture
/// of the engine's if it has one. (It is given to it as it comes into the
/// world, see [`dress`].)
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Wears(pub Option<Handle<Image>>);

/// Something of the shop's made ready: its mesh, what it wears, and whether
/// it casts a shadow.
pub struct Ready {
    pub mesh: Mesh,
    pub wears: Wears,
    pub shadow: bool,
}

impl Ready {
    pub fn new(mesh: Mesh) -> Self {
        Self {
            mesh,
            wears: Wears::default(),
            shadow: true,
        }
    }

    /// Put in the world.
    pub fn put(self, world: &mut ChildSpawnerCommands, meshes: &mut Assets<Mesh>) {
        let mut piece = world.spawn((Mesh3d(meshes.add(self.mesh)), self.wears));
        if !self.shadow {
            piece.insert(NotShadowCaster);
        }
    }
}

pub type Stock = ExtendedMaterial<StandardMaterial, Sold>;

/// The shop's own material (`shop.wgsl`), with the shop's prints, and where
/// its lamps are.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Sold {
    #[texture(100)]
    #[sampler(101)]
    prints: Handle<Image>,
    #[uniform(102)]
    shop: [Vec4; 2],
}

impl Sold {
    /// Over what a mesh's colours say it is of, or, all of it, of `stuff`.
    fn new(prints: Handle<Image>, stuff: Option<f32>) -> Self {
        let stuff = stuff.map_or(-1.0, |stuff| 10.0 * stuff);
        Self {
            prints,
            shop: [
                Vec4::new(LAMPS_EVERY.x, LAMPS_EVERY.y, LAMP_HALF.x, LAMP_HALF.y),
                Vec4::new(y(LAMPS_UP), stuff, 0.0, 0.0),
            ],
        }
    }
}

impl MaterialExtension for Sold {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/toys/shop.wgsl".into()
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "shop.wgsl");
    app.add_plugins(MaterialPlugin::<Stock>::default())
        .init_resource::<Made>()
        .add_systems(Update, (dress, polish_the_floor).chain());
}

/// The shop's prints read ahead, until they are wanted.
static AHEAD: Mutex<Option<Image>> = Mutex::new(None);

/// Reads the prints, if they never were, off the main thread (see
/// [`super::ToyStore`]'s pieces): it takes a moment.
pub fn read_ahead() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let read = read_prints();
        *AHEAD.lock().unwrap_or_else(PoisonError::into_inner) = Some(read);
    });
}

/// The shop's prints, read the first time they are wanted, if they were not
/// ahead of it.
fn prints(images: &mut Assets<Image>, read: &mut Option<Handle<Image>>) -> Handle<Image> {
    read.get_or_insert_with(|| {
        let ahead = (AHEAD.lock())
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        images.add(ahead.unwrap_or_else(read_prints))
    })
    .clone()
}

/// The prints from their file, their pictures ever smaller for afar.
fn read_prints() -> Image {
    use bevy::image::{CompressedImageFormats, ImageFilterMode, ImageSampler, ImageType};
    use bevy::image::{ImageAddressMode, ImageSamplerDescriptor};
    let file = motorust_engine::content::file("textures/shop_prints.jpg");
    let mut image = Image::from_buffer(
        file,
        ImageType::Extension("jpg"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::ClampToEdge,
            address_mode_v: ImageAddressMode::ClampToEdge,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: 8,
            ..default()
        }),
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .expect("the shop's prints");
    motorust_engine::world::generate_mipmaps(&mut image);
    image
}

/// What there is of the shop's materials: the prints, and one over each
/// texture, and that of the floor.
#[derive(Resource, Default)]
struct Made {
    prints: Option<Handle<Image>>,
    over: Vec<(Wears, Handle<Stock>)>,
    floor: Option<Handle<Stock>>,
}

/// Gives the shop's pieces their material as they come into the world.
fn dress(
    mut commands: Commands,
    mut materials: ResMut<Assets<Stock>>,
    mut images: ResMut<Assets<Image>>,
    mut made: ResMut<Made>,
    pieces: Query<(Entity, &Wears), Added<Wears>>,
) {
    let made = &mut *made;
    for (entity, wears) in &pieces {
        let known = made.over.iter().find(|(worn, _)| worn == wears);
        let material = match known {
            Some((_, material)) => material.clone(),
            None => {
                let prints = prints(&mut images, &mut made.prints);
                let material = materials.add(Stock {
                    base: StandardMaterial {
                        base_color_texture: wears.0.clone(),
                        reflectance: 0.4,
                        ..default()
                    },
                    extension: Sold::new(prints, None),
                });
                made.over.push((wears.clone(), material.clone()));
                material
            }
        };
        (commands.entity(entity)).insert(MeshMaterial3d(material));
    }
}

/// The ground of a room, as the engine lays it (see `Soil::Floor`), is the
/// shop's floor: it is known by its texture.
fn polish_the_floor(
    mut commands: Commands,
    textures: Option<Res<WorldTextures>>,
    plain: Res<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<Stock>>,
    mut images: ResMut<Assets<Image>>,
    mut made: ResMut<Made>,
    laid: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>),
        Added<MeshMaterial3d<StandardMaterial>>,
    >,
) {
    let Some(textures) = textures else {
        return;
    };
    let made = &mut *made;
    for (entity, material) in &laid {
        let is_floor = (plain.get(&material.0))
            .is_some_and(|plain| plain.base_color_texture.as_ref() == Some(&textures.floor));
        if !is_floor {
            continue;
        }
        let floor = match &made.floor {
            Some(floor) => floor.clone(),
            None => {
                let prints = prints(&mut images, &mut made.prints);
                let floor = materials.add(Stock {
                    base: StandardMaterial {
                        reflectance: 0.4,
                        ..default()
                    },
                    extension: Sold::new(prints, Some(FLOOR)),
                });
                made.floor = Some(floor.clone());
                floor
            }
        };
        (commands.entity(entity))
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(floor));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_print_is_within_the_picture_and_clear_of_the_others() {
        let mut all: Vec<_> = (0..FRONTS).map(front).collect();
        all.extend((0..SIGNS).map(sign));
        for (k, (low, size)) in all.iter().enumerate() {
            let high = low + size;
            assert!(low.min_element() >= 0.0 && high.max_element() <= 1.0, "{k}");
            for (other, (from, wide)) in all.iter().enumerate().skip(k + 1) {
                let to = from + wide;
                let apart = high.x <= from.x + 1e-5
                    || to.x <= low.x + 1e-5
                    || high.y <= from.y + 1e-5
                    || to.y <= low.y + 1e-5;
                assert!(apart, "{k} and {other}");
            }
        }
    }

    #[test]
    fn the_prints_are_read_with_their_smaller_ones() {
        let image = read_prints();
        assert_eq!(image.width(), 2048);
        assert_eq!(image.height(), 2048);
        assert!(image.texture_descriptor.mip_level_count > 6);
    }
}
