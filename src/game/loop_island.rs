//! The roadside of Loop Island ([`LoopIsland`]): its palms, its sunflowers
//! and its carved totem poles, Meshy's models.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a circuit's file
//! writes it in its `themes` as `"loop_island": (...)`, and its palms,
//! sunflowers and totems there and not in its `scenery`.
//!
//! All of them are in the pack `loop_island` ([`PACK`], see
//! `docs/loop-island-props.md`), placed as the engine places its own: the
//! palms in rows on land, one tall and one short in turn, each turned at
//! random; the sunflowers in rows on grass, facing the road; the totems
//! just past the road's wall, facing it.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::game::mine::spawn_piece;
use motorust_engine::geometry::random01;
use motorust_engine::track::{Track, WALL_DISTANCE};
use motorust_engine::world::Assets3d;
use motorust_engine::world::prop_pack::facing;
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::scenery::{Row, Scenery, Totem};
use motorust_engine::world::terrain::{Ground, SEA_LEVEL, Terrain};
use motorust_engine::world::themes::Theme;

/// The pack of Loop Island's props made with Meshy
/// (`assets/models/loop_island/`).
pub const PACK: &str = "loop_island";
/// The palms, 9 m and 6 m tall, planted in turn along a row.
const PALMS: [&str; 2] = ["li_palm_a", "li_palm_b"];
/// The sunflower, 3 m tall, its head to +Z.
const SUNFLOWER: &str = "li_sunflower";
/// The totem pole, 7.5 m tall, its faces to +Z.
const TOTEM: &str = "li_totem";
/// How far from the road's middle a totem stands (m), as the engine's.
const TOTEM_LATERAL: f32 = WALL_DISTANCE + 3.2;
/// The room each takes (m), as round the engine's.
const PALM_ROOM: f32 = 3.0;
const SUNFLOWER_ROOM: f32 = 1.2;
const TOTEM_ROOM: f32 = 2.5;

/// What a circuit's file says of Loop Island's roadside: its rows of
/// palms and of sunflowers, and its totems (as the engine's `palms`,
/// `sunflowers` and `totems`).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopIsland {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub palms: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub sunflowers: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub totems: &'static [Totem],
}

impl Theme for LoopIsland {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    /// Puts the palms, the sunflowers and the totems in the world, and
    /// returns the ground each takes.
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
        let mut taken = Vec::new();
        let mut place = |name: &str, placed: Transform, room: f32, taken: &mut Vec<Footprint>| {
            spawn_piece(world, pack, name, placed, &mut assets.mirrored);
            taken.push((placed.translation.xz(), room));
        };
        for row in self.palms {
            for (name, placed) in palm_spots(track, terrain, row) {
                place(name, placed, PALM_ROOM, &mut taken);
            }
        }
        for (r, row) in self.sunflowers.iter().enumerate() {
            for placed in sunflower_spots(track, terrain, r, row) {
                place(SUNFLOWER, placed, SUNFLOWER_ROOM, &mut taken);
            }
        }
        for totem in self.totems {
            place(
                TOTEM,
                totem_placed(track, terrain, totem),
                TOTEM_ROOM,
                &mut taken,
            );
        }
        taken
    }
}

/// The palms of a row, where the ground is a metre over the water: in turn
/// the tall one and the short one, each turned at random and a little
/// bigger or smaller (as the engine's).
fn palm_spots(track: &Track, terrain: &Terrain, row: &Row) -> Vec<(&'static str, Transform)> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, point))| terrain.height(*point) >= terrain.water_level(*point) + 1.0)
        .map(|(k, (_, point))| {
            let random = |n: u32| random01(k as u32 * 8 + n + 70_000 + row.lateral as u32);
            let placed = Transform::from_xyz(point.x, terrain.height(point) - 0.2, point.y)
                .with_rotation(Quat::from_rotation_y(random(0) * TAU))
                .with_scale(Vec3::splat(0.85 + 0.35 * random(1)));
            (PALMS[k % PALMS.len()], placed)
        })
        .collect()
}

/// The sunflowers of the `r`th row, on grass a metre over the sea, facing
/// the road give or take a sixth of a turn, a little bigger or smaller
/// (as the engine's).
fn sunflower_spots(track: &Track, terrain: &Terrain, r: usize, row: &Row) -> Vec<Transform> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, point))| {
            terrain.height(*point) >= SEA_LEVEL + 1.0 && terrain.ground(*point) == Ground::Grass
        })
        .map(|(k, (index, point))| {
            let random = |n: u32| random01((r as u32 * 1000 + k as u32) * 8 + n + 120_000);
            let road = track.offset_point(index, 0.0);
            let turn = (random(0) - 0.5) * 0.6;
            Transform::from_xyz(point.x, terrain.height(point) - 0.1, point.y)
                .with_rotation(facing(road - point) * Quat::from_rotation_y(turn))
                .with_scale(Vec3::splat(0.85 + 0.3 * random(1)))
        })
        .collect()
}

/// A totem pole just past the road's wall, facing the road.
fn totem_placed(track: &Track, terrain: &Terrain, totem: &Totem) -> Transform {
    let index = track.index_at(totem.along);
    let point = track.offset_point(index, totem.side.sign() * TOTEM_LATERAL);
    let road = track.offset_point(index, 0.0);
    Transform::from_xyz(point.x, terrain.height(point) - 0.2, point.y)
        .with_rotation(facing(road - point))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;
    use motorust_engine::bike::model::imported::read;
    use motorust_engine::circuits::Circuit;

    /// The names of the props' pack's pieces, read as the game reads it.
    fn names() -> Vec<String> {
        crate::game::register();
        read(motorust_engine::content::file(&format!(
            "models/{PACK}/props.bin"
        )))
        .meshes
        .into_iter()
        .map(|piece| piece.name)
        .collect()
    }

    /// Loop Island, with its theme.
    fn island() -> (&'static Circuit, &'static LoopIsland) {
        CIRCUITS
            .iter()
            .find_map(|circuit| Some((circuit, circuit.scenery.themes.get::<LoopIsland>()?)))
            .expect("a circuit has the theme loop_island")
    }

    fn faces(placed: &Transform, track: &Track) -> f32 {
        let at = placed.translation.xz();
        let toward = (track.nearest(at).point - at).normalize();
        let front = placed.rotation * Vec3::Z;
        front.x * toward.x + front.z * toward.y
    }

    #[test]
    fn the_pack_has_every_piece_the_theme_places() {
        let names = names();
        for name in PALMS.into_iter().chain([SUNFLOWER, TOTEM]) {
            assert!(
                names.iter().any(|piece| piece == name),
                "{name} is not in the pack"
            );
        }
    }

    #[test]
    fn the_island_has_its_palms_sunflowers_and_totems_here_and_not_the_engines() {
        let (circuit, island) = island();
        assert_eq!(island.palms.len(), 12);
        assert_eq!(island.sunflowers.len(), 4);
        assert_eq!(island.totems.len(), 5);
        let scenery = &circuit.scenery;
        assert!(scenery.palms.is_empty() && scenery.sunflowers.is_empty());
        assert!(scenery.totems.is_empty());
    }

    #[test]
    fn palms_stand_on_land_tall_and_short_in_turn() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let mut kinds = [0; 2];
        for row in island.palms {
            for (name, placed) in palm_spots(&track, &terrain, row) {
                let at = placed.translation.xz();
                assert!(terrain.height(at) >= terrain.water_level(at) + 1.0);
                kinds[PALMS.iter().position(|palm| *palm == name).unwrap()] += 1;
            }
        }
        assert!(
            kinds.iter().all(|&n| n > 20),
            "both palms planted: {kinds:?}"
        );
    }

    #[test]
    fn sunflowers_and_totems_face_the_road() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let mut flowers = 0;
        for (r, row) in island.sunflowers.iter().enumerate() {
            for placed in sunflower_spots(&track, &terrain, r, row) {
                assert!(faces(&placed, &track) > 0.9, "a sunflower faces the road");
                flowers += 1;
            }
        }
        assert!(flowers > 40, "{flowers} sunflowers");
        for totem in island.totems {
            let placed = totem_placed(&track, &terrain, totem);
            assert!(
                faces(&placed, &track) > 0.95,
                "the totem at {} faces the road",
                totem.along
            );
            let distance = track.nearest(placed.translation.xz()).distance;
            assert!(
                distance > WALL_DISTANCE + 2.0,
                "the totem at {} clear of the wall",
                totem.along
            );
        }
    }
}
