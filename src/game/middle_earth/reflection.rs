//! What stands by still water, mirrored in it whole: the hobbit holes and
//! their gardens in the Water before them. The engine's water mirrors the
//! land and, broken up, what is built by it, out of a map some 5 m a point,
//! too coarse for a round door; here the thing itself is drawn again upside
//! down, where the water shows it (`reflection.wgsl`).

use bevy::asset::{Asset, embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::rivendell::Lake;

/// From how far it is drawn at most (m): it has faded out by then.
const REACH: f32 = 340.0;
/// How much lighter what a lake mirrors is, lit by its own glows too (see
/// [`super::Glow`]).
const LAKE_GLOW: f32 = 0.15;

/// A mesh drawn mirrored in the water, in the colours of a texture (if it
/// has one) and of its vertices. (A theme makes its things with the
/// engine's materials only: it is given its own as it comes into the world,
/// see [`dress`].)
#[derive(Component, Clone)]
pub(super) struct Mirrored {
    pub colors: Option<Handle<Image>>,
    /// Towards the sun, and the water's level (m).
    pub sun: Vec3,
    pub level: f32,
    /// The lake it shows in, if in one alone.
    pub lake: Option<Lake>,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct Reflection {
    #[uniform(0)]
    sun: Vec4,
    #[texture(1)]
    #[sampler(2)]
    colors: Option<Handle<Image>>,
    #[uniform(3)]
    within: Vec4,
}

impl Material for Reflection {
    fn vertex_shader() -> ShaderRef {
        "embedded://motorust/game/middle_earth/reflection.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/middle_earth/reflection.wgsl".into()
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

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Upside down, its faces turn the other way round; and it hides what
        // is mirrored behind it.
        descriptor.primitive.cull_mode = Some(Face::Front);
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_write_enabled = Some(true);
        }
        Ok(())
    }
}

pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "reflection.wgsl");
    app.add_plugins(MaterialPlugin::<Reflection>::default())
        .add_systems(Update, dress);
}

/// Gives what is mirrored its material as it comes into the world, one for
/// all that share a texture and a lake.
fn dress(
    mut commands: Commands,
    mut materials: ResMut<Assets<Reflection>>,
    pieces: Query<(Entity, &Mirrored), Added<Mirrored>>,
) {
    let mut made: Vec<(Option<Handle<Image>>, Vec4, Handle<Reflection>)> = Vec::new();
    for (entity, piece) in &pieces {
        let within = (piece.lake).map_or(Vec4::ZERO, |lake| {
            lake.center.extend(lake.radius).extend(LAKE_GLOW)
        });
        let known =
            (made.iter()).find(|(colors, lake, _)| *colors == piece.colors && *lake == within);
        let material = known.map(|(.., material)| material.clone());
        let material = material.unwrap_or_else(|| {
            let material = materials.add(Reflection {
                sun: piece.sun.extend(piece.level),
                colors: piece.colors.clone(),
                within,
            });
            made.push((piece.colors.clone(), within, material.clone()));
            material
        });
        commands.entity(entity).insert((
            MeshMaterial3d(material),
            NotShadowCaster,
            NoFrustumCulling,
            VisibilityRange {
                start_margin: 0.0..0.0,
                end_margin: REACH..REACH,
                use_aabb: true,
            },
        ));
    }
}
