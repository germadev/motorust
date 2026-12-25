//! What Atlantis is made of: the materials of what is built and grown there,
//! of what sways and swims, and of its glass and its light.

use bevy::asset::{Asset, embedded_asset};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use crate::game::shapes::Paint;

/// What a surface is, told its material at each vertex (`looks.wgsl`).
const NACRE: f32 = 0.0;
const GOLDEN: f32 = 1.0;
const STONY: f32 = 2.0;
const CORALLINE: f32 = 3.0;

pub fn nacre(color: Color) -> Paint {
    Paint::new(color, Vec2::new(NACRE, 0.0))
}

pub fn gold() -> Paint {
    Paint::new(Color::srgb(0.86, 0.64, 0.28), Vec2::new(GOLDEN, 0.0))
}

pub fn stone(color: Color) -> Paint {
    Paint::new(color, Vec2::new(STONY, 0.0))
}

pub fn coral(color: Color) -> Paint {
    Paint::new(color, Vec2::new(CORALLINE, 0.0))
}

/// What sways or swims: how far behind the rest (rad) and how far each way
/// (m) it goes there.
pub fn swaying(color: Color, behind: f32, far: f32) -> Paint {
    Paint::new(color, Vec2::new(behind, far))
}

pub type Built = ExtendedMaterial<StandardMaterial, Looks>;
pub type Moving = ExtendedMaterial<StandardMaterial, Swing>;

/// What is built and grown (`looks.wgsl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Looks {}

impl MaterialExtension for Looks {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/atlantis/looks.wgsl".into()
    }
}

/// What moves (`swim.wgsl`): which way, in its own frame, and how fast
/// (rad/s).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Swing {
    #[uniform(100)]
    pub swing: Vec4,
}

impl MaterialExtension for Swing {
    fn vertex_shader() -> ShaderRef {
        "embedded://motorust/game/atlantis/swim.wgsl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// What is only light (`light.wgsl`): glass, or shafts of it.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Light {
    #[uniform(0)]
    pub kind: Vec4,
}

impl Light {
    pub const GLASS: Self = Self { kind: Vec4::ZERO };
    pub const SHAFTS: Self = Self { kind: Vec4::X };
}

impl Material for Light {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/atlantis/light.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    // Seen from either side.
    fn specialize(
        _: &bevy::pbr::MaterialPipeline,
        descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
        _: &bevy::mesh::MeshVertexBufferLayoutRef,
        _: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// What a mesh of the theme's is drawn with. (A theme makes its things with
/// the engine's materials only: they are given their own as they come into
/// the world, see [`dress`].)
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum Look {
    Built,
    /// Moving, this way and this fast, lit of its own so much, in its colours.
    Moving {
        swing: Vec4,
        glow: f32,
    },
    Glass,
    Shafts,
}

/// The materials of the looks there have been.
#[derive(Resource, Default)]
struct Made {
    built: Option<Handle<Built>>,
    moving: Vec<(Look, Handle<Moving>)>,
    light: [Option<Handle<Light>>; 2],
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "looks.wgsl");
    embedded_asset!(app, "swim.wgsl");
    embedded_asset!(app, "light.wgsl");
    app.add_plugins((
        MaterialPlugin::<Built>::default(),
        MaterialPlugin::<Moving>::default(),
        MaterialPlugin::<Light>::default(),
    ))
    .init_resource::<Made>()
    .add_systems(Update, dress);
}

/// Gives what of Atlantis comes into the world its material.
fn dress(
    mut commands: Commands,
    mut made: ResMut<Made>,
    (mut built, mut moving, mut light): (
        ResMut<Assets<Built>>,
        ResMut<Assets<Moving>>,
        ResMut<Assets<Light>>,
    ),
    looks: Query<(Entity, &Look), Added<Look>>,
) {
    for (entity, look) in &looks {
        let mut entity = commands.entity(entity);
        match *look {
            Look::Built => {
                let material = made.built.get_or_insert_with(|| {
                    built.add(Built {
                        base: StandardMaterial {
                            reflectance: 0.5,
                            ..default()
                        },
                        extension: Looks {},
                    })
                });
                entity.insert(MeshMaterial3d(material.clone()));
            }
            Look::Moving { swing, glow } => {
                let known = made.moving.iter().find(|(of, _)| of == look);
                let material = known.map(|(_, material)| material.clone());
                let material = material.unwrap_or_else(|| {
                    let material = moving.add(Moving {
                        base: StandardMaterial {
                            perceptual_roughness: 0.55,
                            reflectance: 0.4,
                            // (Unlit, it is as bright as its colours.)
                            unlit: glow > 0.0,
                            base_color: Color::WHITE.to_linear().with_alpha(1.0).into(),
                            double_sided: true,
                            cull_mode: None,
                            ..default()
                        },
                        extension: Swing { swing },
                    });
                    made.moving.push((*look, material.clone()));
                    material
                });
                entity.insert(MeshMaterial3d(material));
            }
            Look::Glass | Look::Shafts => {
                let (place, kind) = match look {
                    Look::Glass => (0, Light::GLASS),
                    _ => (1, Light::SHAFTS),
                };
                let material = made.light[place].get_or_insert_with(|| light.add(kind));
                entity.insert(MeshMaterial3d(material.clone()));
            }
        }
    }
}
