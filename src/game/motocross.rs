//! What stands by a motocross track ([`Motocross`]): its arch and its
//! finish tower, the start gate, the paddock (tents, vans, motorhomes, a
//! food truck, toilets, light towers), the bleachers and the announcer's
//! tower, the marshals' stands at the jumps, the machines that keep the
//! track and their heaps of earth, and, in rows along it, the bales of hay,
//! the stacks of tyres and the barriers.
//!
//! All are Meshy's models, in the pack `motocross` ([`PACK`], prepared by
//! `tools/import_motocross.py`, see `docs/motocross-props.md`). The track
//! itself, its jumps and its tape are the engine's.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"motocross": (...)`.

use bevy::prelude::*;

use crate::game::mine::spawn_piece;
use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::prop_pack::{facing, spot};
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::scenery::{Prop, Row, Scenery, Spot};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

/// The pack of its props, in `assets/models/`.
const PACK: &str = "motocross";
/// How far a prop stands into the ground (m), so that no gap shows under it
/// where the ground is not quite level.
const SUNK: f32 = 0.08;
/// A row leaves out the pieces beside a jump standing higher than this (m):
/// its flank comes down where they would stand.
const BESIDE_A_JUMP: f32 = 0.05;
/// How far each piece of a row is turned from its neighbours, at most (rad),
/// give or take: put down by hand.
const ASKEW: f32 = 0.12;

/// A motocross track's surroundings.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Motocross {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<MxModel>],
    /// Rows of a piece along the track, their fronts to it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rows: &'static [PieceRow],
}

/// The same piece over and over beside a stretch of the track.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PieceRow {
    pub model: MxModel,
    pub row: Row,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum MxModel {
    StartGate,
    FinishTower,
    Arch,
    PaddockTent,
    Bleachers,
    HayBales,
    TyreWall,
    PlasticBarrier,
    Motorhome,
    WaterTruck,
    TeamVan,
    FoodTruck,
    Bulldozer,
    Excavator,
    AnnouncerTower,
    FlagStand,
    Windsock,
    LightTower,
    Toilets,
    DirtPile,
}

impl MxModel {
    #[cfg(test)]
    pub const ALL: [MxModel; 20] = [
        MxModel::StartGate,
        MxModel::FinishTower,
        MxModel::Arch,
        MxModel::PaddockTent,
        MxModel::Bleachers,
        MxModel::HayBales,
        MxModel::TyreWall,
        MxModel::PlasticBarrier,
        MxModel::Motorhome,
        MxModel::WaterTruck,
        MxModel::TeamVan,
        MxModel::FoodTruck,
        MxModel::Bulldozer,
        MxModel::Excavator,
        MxModel::AnnouncerTower,
        MxModel::FlagStand,
        MxModel::Windsock,
        MxModel::LightTower,
        MxModel::Toilets,
        MxModel::DirtPile,
    ];

    /// Its piece's name in the pack.
    pub fn name(self) -> &'static str {
        match self {
            MxModel::StartGate => "mx_start_gate",
            MxModel::FinishTower => "mx_finish_tower",
            MxModel::Arch => "mx_arch",
            MxModel::PaddockTent => "mx_paddock_tent",
            MxModel::Bleachers => "mx_bleachers",
            MxModel::HayBales => "mx_hay_bales",
            MxModel::TyreWall => "mx_tyre_wall",
            MxModel::PlasticBarrier => "mx_plastic_barrier",
            MxModel::Motorhome => "mx_motorhome",
            MxModel::WaterTruck => "mx_water_truck",
            MxModel::TeamVan => "mx_team_van",
            MxModel::FoodTruck => "mx_food_truck",
            MxModel::Bulldozer => "mx_bulldozer",
            MxModel::Excavator => "mx_excavator",
            MxModel::AnnouncerTower => "mx_announcer_tower",
            MxModel::FlagStand => "mx_flag_stand",
            MxModel::Windsock => "mx_windsock",
            MxModel::LightTower => "mx_light_tower",
            MxModel::Toilets => "mx_toilets",
            MxModel::DirtPile => "mx_dirt_pile",
        }
    }
}

/// How high the ground is at the lowest of the corners of what stands at
/// `position`, `reach` metres out each way.
fn lowest(terrain: &Terrain, position: Vec2, reach: f32) -> f32 {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .into_iter()
        .map(|(x, z)| terrain.height(position + 0.7 * reach * Vec2::new(x, z)))
        .fold(terrain.height(position), f32::min)
}

/// Where `prop` stands, `reach` metres out from its middle.
fn placed(track: &Track, terrain: &Terrain, prop: &Prop<MxModel>, reach: f32) -> Transform {
    let (position, rotation) = spot(track, prop);
    let foot = match prop.spot {
        // An arch, its legs either side of the track, on its ground.
        Spot::Over { along } => track.surface_point(track.index_at(along), 0.0).y,
        _ => lowest(terrain, position, reach),
    };
    Transform::from_xyz(position.x, foot - SUNK, position.y)
        .with_rotation(rotation)
        .with_scale(Vec3::splat(prop.scale))
}

/// Where the pieces of `row` stand, none beside a jump.
fn row_placed(track: &Track, terrain: &Terrain, row: &PieceRow, reach: f32) -> Vec<Transform> {
    row_points(track, &row.row)
        .into_iter()
        .filter(|&(index, _)| track.jump_at(index) < BESIDE_A_JUMP)
        .enumerate()
        .map(|(k, (index, point))| {
            let askew = ASKEW * (2.0 * random01(k as u32 * 31 + index as u32) - 1.0);
            let looks = facing(track.offset_point(index, 0.0) - point);
            Transform::from_xyz(point.x, lowest(terrain, point, reach) - SUNK / 2.0, point.y)
                .with_rotation(looks * Quat::from_rotation_y(askew))
        })
        .collect()
}

impl Theme for Motocross {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let packs = assets.packs;
        let pack = packs.get(PACK);
        let reach_of = |model: MxModel| {
            let piece = pack.piece(model.name());
            (piece.high.x - piece.low.x).max(piece.high.z - piece.low.z) / 2.0
        };
        let mut taken = Vec::new();
        for prop in self.props {
            let reach = reach_of(prop.model) * prop.scale;
            let placed = placed(track, terrain, prop, reach);
            spawn_piece(world, pack, prop.model.name(), placed, &mut assets.mirrored);
            taken.push((placed.translation.xz(), reach + 1.5));
        }
        for row in self.rows {
            for placed in row_placed(track, terrain, row, reach_of(row.model)) {
                spawn_piece(world, pack, row.model.name(), placed, &mut assets.mirrored);
            }
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;
    use motorust_engine::bike::model::imported::read;
    use motorust_engine::world::prop_pack::bounds;

    /// Each piece of the pack: its name and the box round it.
    fn pieces() -> Vec<(String, Vec3, Vec3)> {
        crate::game::register();
        read(motorust_engine::content::file(&format!(
            "models/{PACK}/props.bin"
        )))
        .meshes
        .into_iter()
        .map(|piece| {
            let (low, high) = bounds(&piece.mesh);
            (piece.name, low, high)
        })
        .collect()
    }

    /// The corners on the ground of `model` as `placed`.
    fn corners(pieces: &[(String, Vec3, Vec3)], model: MxModel, placed: &Transform) -> [Vec2; 4] {
        let (_, low, high) = pieces
            .iter()
            .find(|(name, ..)| name == model.name())
            .expect("it is in the pack");
        [
            (low.x, low.z),
            (high.x, low.z),
            (high.x, high.z),
            (low.x, high.z),
        ]
        .map(|(x, z)| placed.transform_point(Vec3::new(x, 0.0, z)).xz())
    }

    fn reach(pieces: &[(String, Vec3, Vec3)], model: MxModel) -> f32 {
        let (_, low, high) = pieces
            .iter()
            .find(|(name, ..)| name == model.name())
            .expect("it is in the pack");
        (high.x - low.x).max(high.z - low.z) / 2.0
    }

    #[test]
    fn every_prop_is_in_the_pack_on_the_ground() {
        let pieces = pieces();
        for model in MxModel::ALL {
            let (_, low, _) = pieces
                .iter()
                .find(|(name, ..)| name == model.name())
                .unwrap_or_else(|| panic!("no {} in the pack", model.name()));
            assert!(low.y.abs() < 0.01, "{}: {}", model.name(), low.y);
        }
    }

    #[test]
    fn what_stands_by_a_motocross_track_is_clear_of_it_and_on_the_ground() {
        let pieces = pieces();
        let mut placed_some = false;
        for circuit in CIRCUITS.iter() {
            let Some(theme) = circuit.scenery.themes.get::<Motocross>() else {
                continue;
            };
            assert!(circuit.motocross, "{}", circuit.name);
            placed_some = true;
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            let clear = |model: MxModel, placed: &Transform, margin: f32| {
                for corner in corners(&pieces, model, placed) {
                    let nearest = track.nearest(corner);
                    // Past the tape, and past the flank of a jump beside it.
                    let edge = track.wall_at(nearest.index) + track.jump_beside(&nearest);
                    assert!(
                        nearest.distance > edge + margin,
                        "{}: {model:?} at {corner} is {} m from the middle of the track",
                        circuit.name,
                        nearest.distance
                    );
                }
            };
            for prop in theme.props {
                let placed = placed(
                    &track,
                    &terrain,
                    prop,
                    reach(&pieces, prop.model) * prop.scale,
                );
                if let Spot::Over { along } = prop.spot {
                    // Its legs outside the tape: 7 m from its middle.
                    assert_eq!(prop.model, MxModel::Arch, "only an arch stands over it");
                    let index = track.index_at(along);
                    assert!(track.wall_at(index) + 0.3 < 7.0 * prop.scale);
                    assert!(track.jump_at(index) < 0.01, "on no jump");
                } else {
                    clear(prop.model, &placed, 0.4);
                    let ground = terrain.height(placed.translation.xz());
                    assert!(
                        (placed.translation.y - ground).abs() < 1.6,
                        "{:?} at {:?} stands on a slope: {} and {ground}",
                        prop.model,
                        prop.spot,
                        placed.translation.y
                    );
                }
            }
            for row in theme.rows {
                let pieces_placed = row_placed(&track, &terrain, row, reach(&pieces, row.model));
                assert!(!pieces_placed.is_empty(), "{:?}", row.model);
                for placed in &pieces_placed {
                    clear(row.model, placed, 0.1);
                }
            }
        }
        assert!(placed_some, "a circuit has it");
    }
}
