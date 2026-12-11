//! The roadside of Loop Island ([`LoopIsland`]): its palms, its sunflowers
//! and its carved totem poles, its bushes and clumps of tulips, its rock
//! pillars of striped earth and its rock arch in the sea, Meshy's models.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a circuit's file
//! writes it in its `themes` as `"loop_island": (...)`, and its palms,
//! sunflowers and totems there and not in its `scenery`.
//!
//! All of them are in the pack `loop_island` ([`PACK`], see
//! `docs/loop-island-props.md`), placed as the engine places its own: the
//! palms in rows on land, one tall and one short in turn, each turned at
//! random; the sunflowers in rows on grass, facing the road; the totems
//! just past the road's wall, facing it. What the engine has none of: the
//! bushes in rows on land and the tulips on grass, each turned at random;
//! the rock pillars where the file says, on the hills or standing in the
//! sea, and the arch in the sea, its opening to the road.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::game::desert::lowest_ground;
use crate::game::mine::spawn_piece;
use motorust_engine::geometry::random01;
use motorust_engine::track::{Track, WALL_DISTANCE};
use motorust_engine::world::Assets3d;
use motorust_engine::world::prop_pack::facing;
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::scenery::{Row, Scenery, Side, Totem};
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
/// The bush, 2.5 m tall, and the clump of tulips, 1.2 m.
const BUSH: &str = "li_bush";
const FLOWERS: &str = "li_flower_patch";
/// The rock pillar, 14 m tall, and the rock arch, 26 m long, its opening
/// through it along Z.
const PILLAR: &str = "li_rock_pillar";
const ARCH: &str = "li_rock_arch";
/// How far the pillars and the arch stand into the ground under them (m),
/// so that no gap shows where it is not level.
const ROCK_SUNK: f32 = 0.5;
/// How far from the road's middle a totem stands (m), as the engine's.
const TOTEM_LATERAL: f32 = WALL_DISTANCE + 3.2;
/// The room each takes (m), as round the engine's.
const PALM_ROOM: f32 = 3.0;
const SUNFLOWER_ROOM: f32 = 1.2;
const TOTEM_ROOM: f32 = 2.5;
const BUSH_ROOM: f32 = 1.6;
const FLOWERS_ROOM: f32 = 1.0;
/// How much room a rock takes beyond its half width (m).
const ROCK_MARGIN: f32 = 1.5;

/// What a circuit's file says of Loop Island's roadside: its rows of
/// palms and of sunflowers, and its totems (as the engine's `palms`,
/// `sunflowers` and `totems`), and its rows of bushes and of tulips, its
/// rock pillars and its rock arches (where each stands).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopIsland {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub palms: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub sunflowers: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub totems: &'static [Totem],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub bushes: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub flowers: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pillars: &'static [Spot],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub arches: &'static [Spot],
}

/// Where a rock stands: `lateral` metres from the road's middle on `side`,
/// `along` the lap (m).
#[derive(Clone, Copy, Debug, serde::Deserialize)]
pub struct Spot {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
}

impl Spot {
    /// Where it is, and where the road's middle is beside it.
    fn points(&self, track: &Track) -> (Vec2, Vec2) {
        let index = track.index_at(self.along);
        (
            track.offset_point(index, self.side.sign() * self.lateral),
            track.offset_point(index, 0.0),
        )
    }
}

impl Theme for LoopIsland {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    /// Puts the palms, the sunflowers, the totems, the bushes, the tulips
    /// and the rocks in the world, and returns the ground each takes.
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
        for row in self.bushes {
            for placed in bush_spots(track, terrain, row) {
                place(BUSH, placed, BUSH_ROOM, &mut taken);
            }
        }
        for row in self.flowers {
            for placed in flower_spots(track, terrain, row) {
                place(FLOWERS, placed, FLOWERS_ROOM, &mut taken);
            }
        }
        let half = |name: &str| {
            let piece = pack.piece(name);
            Vec2::new(piece.high.x - piece.low.x, piece.high.z - piece.low.z) / 2.0
        };
        let (pillar, arch) = (half(PILLAR), half(ARCH));
        for spot in self.pillars {
            let placed = pillar_placed(track, terrain, spot, pillar);
            place(
                PILLAR,
                placed,
                pillar.max_element() + ROCK_MARGIN,
                &mut taken,
            );
        }
        for spot in self.arches {
            let placed = arch_placed(track, terrain, spot, arch);
            place(ARCH, placed, arch.max_element() + ROCK_MARGIN, &mut taken);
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

/// The bushes of a row, where the ground is a metre over the water, each
/// turned at random and a little bigger or smaller.
fn bush_spots(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, point))| terrain.height(*point) >= terrain.water_level(*point) + 1.0)
        .map(|(k, (_, point))| {
            let random = |n: u32| random01(k as u32 * 8 + n + 130_000 + row.lateral as u32);
            Transform::from_xyz(point.x, terrain.height(point) - 0.3, point.y)
                .with_rotation(Quat::from_rotation_y(random(0) * TAU))
                .with_scale(Vec3::splat(0.8 + 0.4 * random(1)))
        })
        .collect()
}

/// The clumps of tulips of a row, on grass a metre over the sea, each
/// turned at random and a little bigger or smaller.
fn flower_spots(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, point))| {
            terrain.height(*point) >= SEA_LEVEL + 1.0 && terrain.ground(*point) == Ground::Grass
        })
        .map(|(k, (_, point))| {
            let random = |n: u32| random01(k as u32 * 8 + n + 140_000 + row.lateral as u32);
            Transform::from_xyz(point.x, terrain.height(point) - 0.05, point.y)
                .with_rotation(Quat::from_rotation_y(random(0) * TAU))
                .with_scale(Vec3::splat(0.85 + 0.4 * random(1)))
        })
        .collect()
}

/// A rock pillar at `spot`, turned at random, on the lowest ground under
/// it (the sea's bottom, where it stands in the sea), sunk a little; `half`
/// its width and depth.
fn pillar_placed(track: &Track, terrain: &Terrain, spot: &Spot, half: Vec2) -> Transform {
    let (spot, _) = spot.points(track);
    let random = random01((spot.x * 7.0 + spot.y * 13.0) as i32 as u32);
    let rotation = Quat::from_rotation_y(random * TAU);
    let ground = lowest_ground(terrain, spot, rotation, half);
    Transform::from_xyz(spot.x, ground - ROCK_SUNK, spot.y).with_rotation(rotation)
}

/// A rock arch at `spot`, its opening to the road, on the lowest ground
/// under its legs, sunk a little; `half` its length and depth.
fn arch_placed(track: &Track, terrain: &Terrain, spot: &Spot, half: Vec2) -> Transform {
    let (spot, road) = spot.points(track);
    let rotation = facing(road - spot);
    let ground = lowest_ground(terrain, spot, rotation, half);
    Transform::from_xyz(spot.x, ground - ROCK_SUNK, spot.y).with_rotation(rotation)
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
    use motorust_engine::world::prop_pack::bounds;

    /// The props' pack's pieces, read as the game reads it.
    fn pack() -> Vec<(String, Mesh)> {
        crate::game::register();
        read(motorust_engine::content::file(&format!(
            "models/{PACK}/props.bin"
        )))
        .meshes
        .into_iter()
        .map(|piece| (piece.name, piece.mesh))
        .collect()
    }

    fn names() -> Vec<String> {
        pack().into_iter().map(|(name, _)| name).collect()
    }

    /// Half a piece's width and depth, and its height.
    fn size(name: &str) -> (Vec2, f32) {
        let (_, mesh) = pack().into_iter().find(|(piece, _)| piece == name).unwrap();
        let (low, high) = bounds(&mesh);
        (
            Vec2::new(high.x - low.x, high.z - low.z) / 2.0,
            high.y - low.y,
        )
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
        for name in PALMS
            .into_iter()
            .chain([SUNFLOWER, TOTEM, BUSH, FLOWERS, PILLAR, ARCH])
        {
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

    #[test]
    fn bushes_stand_on_land_and_tulips_on_grass() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let bushes: Vec<Transform> = island
            .bushes
            .iter()
            .flat_map(|row| bush_spots(&track, &terrain, row))
            .collect();
        let flowers: Vec<Transform> = island
            .flowers
            .iter()
            .flat_map(|row| flower_spots(&track, &terrain, row))
            .collect();
        assert!(
            bushes.len() > 30 && flowers.len() > 30,
            "{} bushes, {} clumps",
            bushes.len(),
            flowers.len()
        );
        for placed in &bushes {
            let at = placed.translation.xz();
            assert!(terrain.height(at) >= terrain.water_level(at) + 1.0);
        }
        for placed in &flowers {
            assert_eq!(terrain.ground(placed.translation.xz()), Ground::Grass);
        }
        // Clear of the road's walls.
        for placed in bushes.iter().chain(&flowers) {
            let distance = track.nearest(placed.translation.xz()).distance;
            assert!(
                distance > WALL_DISTANCE + 2.0,
                "a bush or clump {distance} m from the road"
            );
        }
    }

    #[test]
    fn rocks_stand_on_their_ground_clear_of_the_road_rising_over_the_sea() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let (pillar, pillar_height) = size(PILLAR);
        let (arch, arch_height) = size(ARCH);
        let rocks = island
            .pillars
            .iter()
            .map(|spot| {
                (
                    pillar_placed(&track, &terrain, spot, pillar),
                    pillar,
                    pillar_height,
                    spot,
                )
            })
            .chain(island.arches.iter().map(|spot| {
                (
                    arch_placed(&track, &terrain, spot, arch),
                    arch,
                    arch_height,
                    spot,
                )
            }));
        let mut count = 0;
        for (placed, half, height, spot) in rocks {
            let what = format!("the rock at {} {:?}", spot.along, spot.side);
            let at = placed.translation.xz();
            // Its foot under the ground at its corners and middle: none of it
            // hangs in the air.
            for (sx, sz) in [
                (-1.0, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
                (-1.0, 1.0),
                (0.0, 0.0),
            ] {
                let corner = placed.rotation * Vec3::new(sx * half.x, 0.0, sz * half.y);
                let ground = terrain.height(at + Vec2::new(corner.x, corner.z));
                assert!(placed.translation.y <= ground, "{what} on its ground");
            }
            // Well over the water, and off the road.
            let top = placed.translation.y + height;
            assert!(
                top > terrain.water_level(at) + 8.0,
                "{what} rises over the water"
            );
            let distance = track.nearest(at).distance;
            assert!(
                distance - half.max_element() > WALL_DISTANCE + 2.0,
                "{what} clear of the road"
            );
            count += 1;
        }
        assert_eq!(count, 7);
    }

    #[test]
    fn the_arch_opens_to_the_road() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        for spot in island.arches {
            let placed = arch_placed(&track, &terrain, spot, size(ARCH).0);
            assert!(
                faces(&placed, &track) > 0.95,
                "the arch at {} faces the road",
                spot.along
            );
        }
    }
}
