//! The roadside of Loop Island ([`LoopIsland`]): its palms, its sunflowers
//! and its carved totem poles, its bushes and clumps of tulips, its rock
//! pillars of striped earth and its rock arch in the sea, its tiki torches,
//! its lighthouse on the islet, and its hot air balloons and floating
//! islands in the sky, Meshy's models.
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
//! sea, and the arch in the sea, its opening to the road; the torches in
//! rows, their flames lit; the lighthouse, its lantern lit; the balloons
//! drifting round in wide circles and the floating islands bobbing, the
//! wide one's waterfall flowing
//! ([`Drifting`], moved by [`LoopIslandPlugin`]); a wooden footbridge
//! across the lagoon from the road to the far bank; and its sailboat at
//! anchor in the bay, in place of the engine's.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use crate::game::desert::lowest_ground;
use crate::game::mine::spawn_piece;
use motorust_engine::geometry::random01;
use motorust_engine::track::{Track, WALL_DISTANCE};
use motorust_engine::world::Assets3d;
use motorust_engine::world::landmarks::Flowing;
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
/// The tiki torch, 2.5 m tall, and its flame (flat: put twice, crossed);
/// the lighthouse, 14 m tall, and its lantern's glass; the balloon, 18 m
/// tall to the foot of its basket.
const TORCH: &str = "li_tiki_torch";
const FLAME: &str = "li_tiki_flame";
const LIGHTHOUSE: &str = "li_lighthouse";
const LIGHTHOUSE_GLASS: &str = "li_lighthouse_glass";
const BALLOON: &str = "li_hot_air_balloon";
/// The floating islands, put in turn: one with a palm, 12 m across, a wide
/// one with a waterfall, 24 m, and a twin one, 14 m.
const FLOATING_ISLANDS: [&str; 3] = [
    "li_floating_island",
    FLOATING_ISLAND_WIDE,
    "li_floating_island_twin",
];
const FLOATING_ISLAND_WIDE: &str = "li_floating_island_wide";
/// The wide one's waterfall, a piece of its own in the island's frame, and
/// how tall each repetition of its water's texture is on it (m).
const FALLS: &str = "li_floating_island_falls";
const FALLS_TILE: f32 = 6.0;
/// How far a balloon drifts round from where it is put (m), and how long
/// a round takes it (s); how far the balloons and the islands rise and
/// fall (m), and in how long (s).
const BALLOON_ROUND: f32 = 40.0;
const BALLOON_ROUND_TIME: f32 = 240.0;
const BALLOON_BOB: f32 = 3.0;
const ISLAND_BOB: f32 = 1.5;
const BOB_TIME: f32 = 12.0;
/// The footbridge, 28 m long along Z, and how high its deck is at its ends
/// over its foot (m).
const FOOTBRIDGE: &str = "li_track_bridge";
const FOOTBRIDGE_DECK: f32 = 2.4;
/// The sailboat, 8 m long, its bow to -X, and how deep it sits (m): to the
/// red band round its hull.
const SAILBOAT: &str = "li_sailboat";
const SAILBOAT_DRAUGHT: f32 = 1.4;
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
const TORCH_ROOM: f32 = 0.8;

/// What a circuit's file says of Loop Island's roadside: its rows of
/// palms and of sunflowers, and its totems (as the engine's `palms`,
/// `sunflowers` and `totems`), and its rows of bushes and of tulips, its
/// rock pillars and its rock arches (where each stands), its rows of tiki
/// torches, its lighthouses (where each stands), its balloons and its
/// floating islands (where each floats), and its footbridges (where each
/// stands), and its sailboats (in place of the engine's `boats`).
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
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub torches: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub lighthouses: &'static [Vec2],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub balloons: &'static [Aloft],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub floating_islands: &'static [Aloft],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub footbridges: &'static [Spot],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub sailboats: &'static [Afloat],
}

/// A boat at anchor: where, and where its bow points (as the engine's
/// boats: its heading turns -Z, rad).
#[derive(Clone, Copy, Debug, serde::Deserialize)]
pub struct Afloat {
    pub position: Vec2,
    pub heading: f32,
}

/// Where something floats: `lateral` metres from the road's middle on
/// `side`, `along` the lap (m), `above` metres over the ground or the
/// water under it, whichever is higher.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
pub struct Aloft {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
    pub above: f32,
}

/// Something in the sky drifting round a circle `radius` metres wide about
/// `centre`, a round in `round_time` seconds (none if 0), and rising and
/// falling `bob` metres over and under it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Drifting {
    pub centre: Vec3,
    pub radius: f32,
    pub round_time: f32,
    pub bob: f32,
    /// Where in its round and its bob it starts (0..1).
    pub phase: f32,
}

impl Drifting {
    /// Where it is `time` seconds in.
    pub fn at(&self, time: f32) -> Vec3 {
        let round = if self.round_time > 0.0 {
            (time / self.round_time + self.phase) * TAU
        } else {
            self.phase * TAU
        };
        let bob = (time / BOB_TIME + self.phase) * TAU;
        self.centre
            + Vec3::new(
                self.radius * round.cos() - self.radius * (self.phase * TAU).cos(),
                self.bob * bob.sin(),
                self.radius * round.sin() - self.radius * (self.phase * TAU).sin(),
            )
    }
}

/// Loop Island's own systems: the balloons and the floating islands
/// drifting.
pub struct LoopIslandPlugin;

impl Plugin for LoopIslandPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, drift);
    }
}

/// Moves what drifts to where it is now.
pub fn drift(time: Res<Time>, mut drifting: Query<(&mut Transform, &Drifting)>) {
    let now = time.elapsed_secs();
    for (mut transform, drifting) in &mut drifting {
        transform.translation = drifting.at(now);
    }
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
        let footbridge = half(FOOTBRIDGE);
        for spot in self.footbridges {
            let placed = footbridge_placed(track, terrain, spot, footbridge);
            place(FOOTBRIDGE, placed, footbridge.max_element(), &mut taken);
        }
        for boat in self.sailboats {
            spawn_piece(
                world,
                pack,
                SAILBOAT,
                sailboat_placed(boat),
                &mut assets.mirrored,
            );
        }
        let flame = assets.materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.6, 0.15),
            emissive: LinearRgba::rgb(8.0, 3.5, 0.8),
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        let flame_mesh = pack.piece(FLAME).mesh.clone();
        for row in self.torches {
            for placed in torch_spots(track, terrain, row) {
                spawn_piece(world, pack, TORCH, placed, &mut assets.mirrored);
                for turn in [0.0, FRAC_PI_2] {
                    let crossed =
                        placed.with_rotation(placed.rotation * Quat::from_rotation_y(turn));
                    world.spawn((
                        crossed,
                        Mesh3d(flame_mesh.clone()),
                        MeshMaterial3d(flame.clone()),
                    ));
                }
                taken.push((placed.translation.xz(), TORCH_ROOM));
            }
        }
        let lantern = assets.materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.95, 0.75),
            emissive: LinearRgba::rgb(6.0, 5.2, 2.6),
            ..default()
        });
        let glass = pack.piece(LIGHTHOUSE_GLASS).mesh.clone();
        let lighthouse = half(LIGHTHOUSE);
        for &spot in self.lighthouses {
            let placed = lighthouse_placed(terrain, spot, lighthouse);
            spawn_piece(world, pack, LIGHTHOUSE, placed, &mut assets.mirrored);
            world.spawn((
                placed,
                Mesh3d(glass.clone()),
                MeshMaterial3d(lantern.clone()),
            ));
            taken.push((spot, lighthouse.max_element() + ROCK_MARGIN));
        }
        let floats = self
            .balloons
            .iter()
            .map(|aloft| {
                (
                    BALLOON,
                    aloft,
                    BALLOON_ROUND,
                    BALLOON_ROUND_TIME,
                    BALLOON_BOB,
                )
            })
            .chain(self.floating_islands.iter().enumerate().map(|(k, aloft)| {
                let name = FLOATING_ISLANDS[k % FLOATING_ISLANDS.len()];
                (name, aloft, 0.0, 0.0, ISLAND_BOB)
            }));
        // The wide island's waterfall, its water flowing down as the
        // engine's waterfalls' does (`Flowing`), its own texture laid on it
        // by height.
        let falls = assets
            .meshes
            .get(&pack.piece(FALLS).mesh)
            .map(flowing)
            .map(|mesh| assets.meshes.add(mesh));
        let water = assets.materials.add(StandardMaterial {
            base_color_texture: Some(assets.textures.falls.clone()),
            emissive: LinearRgba::rgb(0.08, 0.12, 0.18),
            perceptual_roughness: 0.2,
            reflectance: 0.5,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        for (k, (name, aloft, radius, round_time, bob)) in floats.enumerate() {
            let drifting = drifting(track, terrain, aloft, radius, round_time, bob, k as u32);
            let placed = Transform::from_translation(drifting.at(0.0))
                .with_rotation(Quat::from_rotation_y(drifting.phase * TAU));
            let mut island = world.spawn((
                Mesh3d(pack.piece(name).mesh.clone()),
                MeshMaterial3d(pack.material.clone()),
                placed,
                drifting,
            ));
            if let (FLOATING_ISLAND_WIDE, Some(falls)) = (name, &falls) {
                island.with_children(|island| {
                    island.spawn((
                        Mesh3d(falls.clone()),
                        MeshMaterial3d(water.clone()),
                        Transform::IDENTITY,
                        Flowing,
                    ));
                });
            }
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

/// The tiki torches of a row, on land a metre over the water, each turned
/// at random.
fn torch_spots(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, point))| terrain.height(*point) >= terrain.water_level(*point) + 1.0)
        .map(|(k, (_, point))| {
            let random = random01(k as u32 * 8 + 150_000 + row.lateral as u32);
            Transform::from_xyz(point.x, terrain.height(point) - 0.2, point.y)
                .with_rotation(Quat::from_rotation_y(random * TAU))
        })
        .collect()
}

/// A lighthouse at `spot`, turned at random, on the lowest ground under it,
/// sunk a little; `half` its width and depth.
fn lighthouse_placed(terrain: &Terrain, spot: Vec2, half: Vec2) -> Transform {
    let random = random01((spot.x * 7.0 + spot.y * 13.0) as i32 as u32);
    let rotation = Quat::from_rotation_y(random * TAU);
    let ground = lowest_ground(terrain, spot, rotation, half);
    Transform::from_xyz(spot.x, ground - ROCK_SUNK, spot.y).with_rotation(rotation)
}

/// A footbridge at `spot`, across from the road to the far bank, its deck
/// at its ends a metre over the water or on the banks there, whichever is
/// higher; `half` its width and length.
fn footbridge_placed(track: &Track, terrain: &Terrain, spot: &Spot, half: Vec2) -> Transform {
    let (spot, road) = spot.points(track);
    let rotation = facing(road - spot);
    let along = rotation * Vec3::Z * half.y;
    let deck = [spot + along.xz(), spot - along.xz(), spot]
        .into_iter()
        .map(|point| terrain.height(point).max(terrain.water_level(point) + 1.0))
        .fold(f32::NEG_INFINITY, f32::max);
    Transform::from_xyz(spot.x, deck - FOOTBRIDGE_DECK, spot.y).with_rotation(rotation)
}

/// Where a sailboat floats, its bow (-X) where the engine's boats' point,
/// sunk to its waterline.
fn sailboat_placed(boat: &Afloat) -> Transform {
    Transform::from_xyz(
        boat.position.x,
        SEA_LEVEL - SAILBOAT_DRAUGHT,
        boat.position.y,
    )
    .with_rotation(Quat::from_rotation_y(boat.heading - FRAC_PI_2))
}

/// A waterfall's sheet with its texture laid on it by height, a
/// repetition every [`FALLS_TILE`] metres down from its top and across, so
/// that, slid down, its water flows down it.
fn flowing(mesh: &Mesh) -> Mesh {
    let mut mesh = mesh.clone();
    let Some(positions) = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|positions| positions.as_float3())
        .map(<[[f32; 3]]>::to_vec)
    else {
        return mesh;
    };
    let top = positions
        .iter()
        .map(|p| p[1])
        .fold(f32::NEG_INFINITY, f32::max);
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[0] + p[2]) / FALLS_TILE, (top - p[1]) / FALLS_TILE])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh
}

/// How the `k`th thing in the sky drifts, from where it is put, `aloft`.
fn drifting(
    track: &Track,
    terrain: &Terrain,
    aloft: &Aloft,
    radius: f32,
    round_time: f32,
    bob: f32,
    k: u32,
) -> Drifting {
    let index = track.index_at(aloft.along);
    let point = track.offset_point(index, aloft.side.sign() * aloft.lateral);
    let under = terrain.height(point).max(terrain.water_level(point));
    Drifting {
        centre: Vec3::new(point.x, under + aloft.above, point.y),
        radius,
        round_time,
        bob,
        phase: random01(k * 8 + 160_000),
    }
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
            .chain([
                TORCH,
                FLAME,
                LIGHTHOUSE,
                LIGHTHOUSE_GLASS,
                BALLOON,
                FOOTBRIDGE,
            ])
            .chain(FLOATING_ISLANDS)
            .chain([FALLS])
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
        assert!(scenery.totems.is_empty() && scenery.boats.is_empty());
        assert_eq!(island.sailboats.len(), 1);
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

    #[test]
    fn torches_stand_on_land_past_the_walls() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let torches: Vec<Transform> = island
            .torches
            .iter()
            .flat_map(|row| torch_spots(&track, &terrain, row))
            .collect();
        assert!(torches.len() > 10, "{} torches", torches.len());
        for placed in torches {
            let at = placed.translation.xz();
            assert!(terrain.height(at) >= terrain.water_level(at) + 1.0);
            assert!(track.nearest(at).distance > WALL_DISTANCE + 1.5);
        }
    }

    #[test]
    fn the_lighthouse_stands_on_the_islet_over_the_sea() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let (half, _) = size(LIGHTHOUSE);
        assert_eq!(island.lighthouses.len(), 1);
        for &spot in island.lighthouses {
            let placed = lighthouse_placed(&terrain, spot, half);
            assert!(
                placed.translation.y > terrain.water_level(spot) + 3.0,
                "on the islet, over the sea"
            );
            assert!(track.nearest(spot).distance > 60.0, "out in the bay");
        }
    }

    #[test]
    fn balloons_and_islands_float_high_over_the_ground_as_they_drift() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let floats = island
            .balloons
            .iter()
            .map(|aloft| (aloft, BALLOON_ROUND, BALLOON_ROUND_TIME, BALLOON_BOB))
            .chain(
                island
                    .floating_islands
                    .iter()
                    .map(|aloft| (aloft, 0.0, 0.0, ISLAND_BOB)),
            );
        let mut count = 0;
        for (k, (aloft, radius, round_time, bob)) in floats.enumerate() {
            let drifting = drifting(&track, &terrain, aloft, radius, round_time, bob, k as u32);
            let start = drifting.at(0.0) - drifting.centre;
            assert!(start.xz().length() < 1e-3, "starts over where it is put");
            assert!(start.y.abs() <= bob + 1e-3, "within its bob of it");
            for step in 0..48 {
                let at = drifting.at(step as f32 * 10.0);
                let under = terrain.height(at.xz()).max(terrain.water_level(at.xz()));
                assert!(
                    at.y - under > 25.0,
                    "the one at {} high over the ground",
                    aloft.along
                );
            }
            count += 1;
        }
        assert_eq!(count, 6);
    }

    #[test]
    fn the_footbridge_crosses_the_lagoon_from_the_road_to_the_far_bank() {
        let (circuit, island) = island();
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let (half, _) = size(FOOTBRIDGE);
        assert_eq!(island.footbridges.len(), 1);
        for spot in island.footbridges {
            let placed = footbridge_placed(&track, &terrain, spot, half);
            let at = placed.translation.xz();
            assert!(faces(&placed, &track) > 0.95, "across from the road");
            assert!(
                terrain.height(at) < terrain.water_level(at) - 0.5,
                "over water"
            );
            let deck = placed.translation.y + FOOTBRIDGE_DECK;
            assert!(
                deck > terrain.water_level(at) + 0.8,
                "its deck over the water"
            );
            let along = placed.rotation * Vec3::Z * half.y;
            for end in [at + along.xz(), at - along.xz()] {
                assert!(
                    terrain.height(end) > terrain.water_level(end),
                    "an end on a bank"
                );
                assert!(
                    placed.translation.y < terrain.height(end),
                    "an end's piles in its bank"
                );
                assert!(
                    track.nearest(end).distance > WALL_DISTANCE + 2.0,
                    "clear of the wall"
                );
            }
        }
    }

    #[test]
    fn the_sailboat_floats_its_bow_where_the_engines_pointed() {
        let (_, island) = island();
        for boat in island.sailboats {
            let placed = sailboat_placed(boat);
            let bow = placed.rotation * Vec3::NEG_X;
            let engines = Quat::from_rotation_y(boat.heading) * Vec3::NEG_Z;
            assert!(
                bow.dot(engines) > 0.999,
                "its bow where the engine's pointed"
            );
            assert!(
                placed.translation.y < SEA_LEVEL - 1.0,
                "sunk to its waterline"
            );
        }
    }

    #[test]
    fn the_waterfalls_texture_is_laid_down_it_from_its_top() {
        let (_, mesh) = pack().into_iter().find(|(name, _)| name == FALLS).unwrap();
        let flowing = flowing(&mesh);
        let positions = flowing
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
            flowing.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("its texture laid on it");
        };
        let top = positions
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let bottom = positions.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        assert!(top - bottom > 8.0, "a sheet {} m tall", top - bottom);
        for (p, uv) in positions.iter().zip(uvs) {
            assert!((uv[1] - (top - p[1]) / FALLS_TILE).abs() < 1e-4);
        }
    }
}
