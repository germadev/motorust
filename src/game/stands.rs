//! How the models of a theme stand along a circuit: what a theme says of each
//! of its own ([`Model`]), where one placed by hand goes ([`placed`]) and
//! where those of a row do, no two alike ([`Scattered`]); and what hangs in
//! the air ([`Hovering`]). What the hover bikes' circuits with a theme of
//! Meshy's models share.

use std::f32::consts::TAU;

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::prop_pack::spot;
use motorust_engine::world::props::row_points;
use motorust_engine::world::scenery::{Prop, Row, Spot};
use motorust_engine::world::terrain::Terrain;

/// A model of a theme's: how it stands.
pub trait Model: Copy + 'static {
    /// Its piece's name in the theme's pack.
    fn piece(self) -> &'static str;

    /// How far into the ground, or what it floats on, it stands (m), as made.
    fn sunk(self) -> f32;

    /// How much ground it takes round its middle (m), as made: none for what
    /// is over the track.
    fn reach(self) -> f32;

    /// Whether it stands on the water, or on what a circuit has in its
    /// place, instead of on the ground.
    fn floats(self) -> bool {
        false
    }

    /// How high it hangs in the air over what it would stand on (m), if it
    /// does.
    fn high(self) -> Option<f32> {
        None
    }
}

/// A row of models, no two alike: one after another, each turned any way
/// and of its own size.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, bound = "M: serde::Deserialize<'de>")]
pub struct Scattered<M: 'static> {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub models: &'static [M],
    pub row: Row,
    /// Between how small and how big they are, of their own size.
    #[serde(default = "as_they_are")]
    pub size: (f32, f32),
    /// How far farther from the track than the row says one may stand (m).
    #[serde(default)]
    pub wander: f32,
    /// Whether they face the track, instead of any way.
    #[serde(default)]
    pub facing: bool,
}

fn as_they_are() -> (f32, f32) {
    (1.0, 1.0)
}

/// How high the ground is for `model` at `point`: where it floats, what it
/// floats on.
fn ground(terrain: &Terrain, model: impl Model, point: Vec2) -> f32 {
    match model.floats() {
        true => terrain.water_level(point),
        false => terrain.height(point).max(terrain.water_level(point)),
    }
}

/// Where `prop` stands.
pub fn placed<M: Model>(track: &Track, terrain: &Terrain, prop: &Prop<M>) -> Transform {
    let (position, turned) = spot(track, prop);
    let model = prop.model;
    let ground = match prop.spot {
        Spot::Over { along } if !model.floats() => {
            track.surface_point(track.index_at(along), 0.0).y
        }
        _ => ground(terrain, model, position),
    };
    let up = model.high().unwrap_or(-model.sunk() * prop.scale);
    Transform::from_xyz(position.x, ground + up, position.y)
        .with_rotation(turned)
        .with_scale(Vec3::splat(prop.scale))
}

/// How deep the water is where a model of its own size floats (m).
const DEEP: f32 = 2.0;

/// What is in `row`, and where: what floats only on the water, the rest only
/// on the land.
pub fn scattered<M: Model>(
    track: &Track,
    terrain: &Terrain,
    row: &Scattered<M>,
) -> Vec<(M, Transform)> {
    let seed = row.row.span.from as u32 * 3 + (row.row.side.sign() > 0.0) as u32 * 977;
    (row_points(track, &row.row).into_iter().enumerate())
        .map(|(k, (index, point))| {
            let random = |n: u32| random01(seed + 31 * k as u32 + n);
            let model = row.models[k % row.models.len()];
            let away = point - track.offset_point(index, 0.0);
            let point = point + away.normalize_or_zero() * row.wander * random(1);
            let scale = row.size.0.lerp(row.size.1, random(2));
            let turn = match row.facing {
                true => (-away.x).atan2(-away.y) + 0.3 * (random(3) - 0.5),
                false => TAU * random(3),
            };
            // At the foot of a rock face, what is behind it goes into it.
            let reach = 0.5 * model.reach() * scale;
            let low = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                .map(|out| ground(terrain, model, point + out * reach))
                .into_iter()
                .fold(f32::MAX, f32::min);
            let ground = low - model.sunk() * scale;
            let placed = Transform::from_xyz(point.x, ground, point.y)
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(Vec3::splat(scale));
            (model, placed)
        })
        .filter(|(model, placed)| {
            let at = placed.translation.xz();
            let reach = 0.6 * model.reach() * placed.scale.x;
            let depth = |out: Vec2| terrain.water_level(at) - terrain.height(at + out * reach);
            let round = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y].map(depth);
            match model.floats() {
                true => round.into_iter().all(|deep| deep > DEEP),
                false => depth(Vec2::ZERO) < 0.0,
            }
        })
        .collect()
}

/// How far what hangs in the air sways up and down (m) and how often (s).
const SWAY: f32 = 0.7;
const SWAY_EVERY: f32 = 5.0;

/// What hangs in the air, about this high (m).
#[derive(Component)]
pub struct Hovering {
    at: f32,
}

impl Hovering {
    /// About where it is `placed`.
    pub fn over(placed: &Transform) -> Self {
        Self {
            at: placed.translation.y,
        }
    }
}

/// Sways what hangs in the air.
pub struct StandsPlugin;

impl Plugin for StandsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, hover);
    }
}

fn hover(time: Res<Time>, mut ships: Query<(&Hovering, &mut Transform)>) {
    for (ship, mut transform) in &mut ships {
        let phase = time.elapsed_secs() * TAU / SWAY_EVERY + ship.at;
        transform.translation.y = ship.at + SWAY * phase.sin();
    }
}
