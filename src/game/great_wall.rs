//! What stands on the Great Wall's circuit and round it ([`GreatWall`]): the
//! watchtowers and the fortress the road goes through, on their bases of
//! masonry; the banners over the road, on the towers' faces or between two
//! poles; the war banners along the battlements; the ruined and the beacon
//! towers, the pavilions, the scaffold and the stairway beside the wall; the
//! village and its terraces in the valley; and other stretches of the wall
//! winding over the mountains round about, with their towers.
//!
//! The props are Meshy's models, in the pack `great_wall` ([`PACK`], prepared
//! by `tools/import_wall.py`, see `docs/motocross-props.md`). The wall the
//! bikes ride, its deck and its battlements, is the engine's
//! (`BridgeStyle::Rampart`).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"great_wall": (...)`.

use bevy::prelude::*;

use crate::game::mine::spawn_piece;
use motorust_engine::geometry::random01;
use motorust_engine::track::{SURFACE_Y, Track};
use motorust_engine::world::Assets3d;
use motorust_engine::world::lettering::sign_image;
use motorust_engine::world::prop_pack::{PropPack, spot};
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::road::rampart::{PARAPET, THICK};
use motorust_engine::world::scenery::{BridgeStyle, Gantry, Prop, Row, Scenery, Spot};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::textures::MASONRY;
use motorust_engine::world::themes::Theme;

/// The pack of its props, in `assets/models/`.
const PACK: &str = "great_wall";
/// How far what stands on the ground goes into it (m), so that no gap shows
/// under it where the ground is not quite level.
const SUNK: f32 = 0.1;
/// The base of a tower over the road: how far past the tower it goes (m),
/// how much further out for each metre down, and how far into the ground
/// (m).
const BASE_PAST: f32 = 0.35;
const BASE_BATTER: f32 = 0.09;
const BASE_FOOTING: f32 = 2.5;
/// The gold the banners are lettered in.
const GOLD: Color = Color::srgb(0.93, 0.74, 0.3);
/// A banner between two poles (m): how high its foot and its head are over
/// the deck, and how high the poles; and their red lacquer.
const BETWEEN_POLES: (f32, f32, f32) = (6.6, 8.9, 9.8);
const LACQUER: Color = Color::srgb(0.36, 0.07, 0.05);
/// How far a banner's cloth sags and swells (m).
const SWELL: f32 = 0.16;

/// The Great Wall and its surroundings.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GreatWall {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<WallModel>],
    /// Rows of war banners, on the battlements: besides them, one stands at
    /// either side of each jump's lip, so that it is seen coming.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub banners: &'static [Row],
    /// Other stretches of the wall, over the mountains round about.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub far_walls: &'static [FarWall],
}

/// A stretch of the wall nobody rides, following the ground through these
/// points (x, z), with a tower every so many metres.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FarWall {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub points: &'static [Vec2],
    pub towers_every: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum WallModel {
    Watchtower,
    Fortress,
    RuinedTower,
    BeaconTower,
    Stairway,
    Pavilion,
    Paifang,
    BannerPole,
    StoneLion,
    WarDrum,
    SupplyCart,
    Scaffold,
    VillageHouse,
    TerraceSteps,
}

impl WallModel {
    #[cfg(test)]
    pub const ALL: [WallModel; 14] = [
        WallModel::Watchtower,
        WallModel::Fortress,
        WallModel::RuinedTower,
        WallModel::BeaconTower,
        WallModel::Stairway,
        WallModel::Pavilion,
        WallModel::Paifang,
        WallModel::BannerPole,
        WallModel::StoneLion,
        WallModel::WarDrum,
        WallModel::SupplyCart,
        WallModel::Scaffold,
        WallModel::VillageHouse,
        WallModel::TerraceSteps,
    ];

    /// Its piece's name in the pack.
    pub fn name(self) -> &'static str {
        match self {
            WallModel::Watchtower => "wall_watchtower",
            WallModel::Fortress => "wall_gate_fortress",
            WallModel::RuinedTower => "wall_ruined_tower",
            WallModel::BeaconTower => "wall_beacon_tower",
            WallModel::Stairway => "wall_stair_ramp",
            WallModel::Pavilion => "wall_pavilion",
            WallModel::Paifang => "wall_paifang",
            WallModel::BannerPole => "wall_banner_pole",
            WallModel::StoneLion => "wall_stone_lion",
            WallModel::WarDrum => "wall_war_drum",
            WallModel::SupplyCart => "wall_supply_cart",
            WallModel::Scaffold => "wall_scaffold",
            WallModel::VillageHouse => "wall_village_house",
            WallModel::TerraceSteps => "wall_terrace_steps",
        }
    }

    /// Whether it stands over the road on the wall, and so on a base of its
    /// own down to the ground.
    fn is_a_tower_over_the_road(self) -> bool {
        matches!(self, WallModel::Watchtower | WallModel::Fortress)
    }

    /// Where a banner hangs on it where the road goes through it.
    fn banner(self) -> Option<Hung> {
        match self {
            WallModel::Watchtower => Some((9.6, 7.0, 9.0, 5.55)),
            WallModel::Fortress => Some((11.5, 9.5, 11.9, 7.65)),
            WallModel::Paifang => Some((9.0, 7.3, 9.0, 0.35)),
            _ => None,
        }
    }
}

/// Where a banner hangs before what holds it: how wide it is, how high its
/// foot and its head are, and how far before its middle it hangs (m).
type Hung = (f32, f32, f32, f32);

/// Whether the lap is on the wall at point `index` of its centre line.
fn on_the_wall(track: &Track, scenery: &Scenery, index: usize) -> bool {
    let (along, lap) = (track.lap_along_at(index), track.lap_length());
    scenery
        .bridges
        .iter()
        .any(|bridge| bridge.style == BridgeStyle::Rampart && bridge.span.contains(along, lap))
}

/// The lowest the road is `reach` metres either side of `along` it.
fn lowest_road(track: &Track, along: f32, reach: f32) -> f32 {
    let steps = (reach / track.step_length()).ceil() as i32;
    (-steps..=steps)
        .map(|k| {
            let index = track.index_at(along + k as f32 * track.step_length());
            track.surface_point(index, 0.0).y
        })
        .fold(f32::MAX, f32::min)
}

/// How high the ground is at the lowest of the corners of what stands at
/// `position`, `reach` metres out each way.
fn lowest(terrain: &Terrain, position: Vec2, reach: f32) -> f32 {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .into_iter()
        .map(|(x, z)| terrain.height(position + 0.7 * reach * Vec2::new(x, z)))
        .fold(terrain.height(position), f32::min)
}

/// Where `prop` stands, `half` metres out from its middle across and along:
/// over the road, on it; on the masonry before the battlements, where the
/// road narrows; or on the ground.
fn placed(
    track: &Track,
    terrain: &Terrain,
    scenery: &Scenery,
    prop: &Prop<WallModel>,
    half: Vec2,
) -> Transform {
    let (position, rotation) = spot(track, prop);
    let foot = match prop.spot {
        Spot::Over { along } => {
            let index = track.index_at(along);
            match prop.model.is_a_tower_over_the_road() || on_the_wall(track, scenery, index) {
                true => lowest_road(track, along, half.y) + SURFACE_Y,
                false => track.surface_point(index, 0.0).y - SUNK,
            }
        }
        Spot::Road { along, lateral }
            if on_the_wall(track, scenery, track.index_at(along))
                && lateral.abs() < track.wall() + THICK =>
        {
            track.surface_point(track.index_at(along), lateral).y + PARAPET - 0.02
        }
        _ => lowest(terrain, position, half.max_element()) - SUNK,
    };
    Transform::from_xyz(position.x, foot, position.y)
        .with_rotation(rotation)
        .with_scale(Vec3::splat(prop.scale))
}

/// Half of what `model` takes across and along (m), as made.
fn half_of(pack: &PropPack, model: WallModel) -> Vec2 {
    let piece = pack.piece(model.name());
    ((piece.high - piece.low) / 2.0).xz()
}

/// The base of a tower `placed` over the road, `half` metres out from its
/// middle each way: masonry from its foot down into the ground.
fn base(mesh: &mut MeshBuilder, terrain: &Terrain, placed: &Transform, half: Vec2) {
    let half = half + BASE_PAST;
    let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)].map(|(x, z)| {
        let top = placed.transform_point(Vec3::new(x * half.x, -0.03, z * half.y));
        let under = top.y - terrain.height(top.xz()) + BASE_FOOTING;
        let under = under.max(0.5);
        let out = BASE_BATTER * under;
        let foot = Vec3::new(x * (half.x + out), -0.03 - under, z * (half.y + out));
        (top, placed.transform_point(foot), under)
    });
    let middle = placed.translation;
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let facing = (a.0 + b.0) / 2.0 - middle;
        let long = a.0.distance(b.0);
        let uv = |u: f32, down: f32| Vec2::new(u, down) / MASONRY;
        mesh.quad(
            [
                (a.0, uv(0.0, 0.0)),
                (b.0, uv(long, 0.0)),
                (b.1, uv(long, b.2)),
                (a.1, uv(0.0, a.2)),
            ],
            Vec3::new(facing.x, 0.0, facing.z),
            Color::srgb(0.88, 0.88, 0.86),
        );
    }
    mesh.quad(
        corners.map(|(top, ..)| (top, top.xz() / MASONRY)),
        Vec3::Y,
        Color::srgb(0.9, 0.9, 0.88),
    );
}

/// A banner's cloth, facing the riders before `frame` (a point of it as
/// `across`, to their left, `up` and `before` it, in metres), swelling a
/// little in the wind.
fn cloth(frame: &Transform, (width, foot, head, before): Hung) -> Mesh {
    const PIECES: usize = 14;
    let mut mesh = MeshBuilder::default();
    let at = |k: usize, up: f32| {
        let share = k as f32 / PIECES as f32;
        let swell = SWELL * (share * 9.0 + 0.8).sin() * (share * std::f32::consts::PI).sin();
        let hang = if up <= foot { 1.0 } else { 0.35 };
        let across = width * (0.5 - share);
        frame.transform_point(Vec3::new(across, up, -before - swell.abs() * hang))
    };
    let facing = frame.rotation * Vec3::NEG_Z;
    for k in 0..PIECES {
        let u = |k: usize| k as f32 / PIECES as f32;
        mesh.quad(
            [
                (at(k, foot), Vec2::new(u(k), 1.0)),
                (at(k + 1, foot), Vec2::new(u(k + 1), 1.0)),
                (at(k + 1, head), Vec2::new(u(k + 1), 0.0)),
                (at(k, head), Vec2::new(u(k), 0.0)),
            ],
            facing,
            Color::WHITE,
        );
    }
    mesh.build()
}

/// Which prop over the road the banner of `gantry` hangs on, if any does.
fn hung_on(
    props: &'static [Prop<WallModel>],
    gantry: &Gantry,
) -> Option<(&'static Prop<WallModel>, Hung)> {
    props.iter().find_map(|prop| match prop.spot {
        Spot::Over { along } if (along - gantry.along).abs() < 1.0 => {
            prop.model.banner().map(|banner| (prop, banner))
        }
        _ => None,
    })
}

/// How a far stretch of the wall is built (m): how long each piece of it is,
/// how far its faces are from its middle, how high its deck stands over the
/// ground, how far into the ground it goes, and its merlons' height, the
/// share of each piece one takes, and their thickness.
const FAR_PIECE: f32 = 5.0;
const FAR_HALF: f32 = 3.4;
const FAR_HIGH: f32 = 5.5;
const FAR_FOOTING: f32 = 3.0;
const FAR_MERLON: (f32, f32, f32) = (1.5, 0.6, 0.6);

/// The line of a far stretch: a smooth curve through its points, every
/// [`FAR_PIECE`] metres, its deck following the ground smoothly over it.
fn far_line(wall: &FarWall, terrain: &Terrain) -> Vec<Vec3> {
    let points = wall.points;
    let last = points.len() as isize - 1;
    let at = |k: isize| points[k.clamp(0, last) as usize];
    let mut dense = vec![];
    for k in 0..last {
        let [a, b, c, d] = [k - 1, k, k + 1, k + 2].map(at);
        let steps = (b.distance(c) / 1.0).ceil().max(1.0) as usize;
        dense.extend((0..steps).map(|i| {
            let t = i as f32 / steps as f32;
            // Catmull-Rom's.
            0.5 * (2.0 * b
                + (c - a) * t
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                + (3.0 * b - a - 3.0 * c + d) * t * t * t)
        }));
    }
    dense.push(at(last));
    let mut line = vec![dense[0]];
    for &point in &dense {
        if point.distance(line[line.len() - 1]) >= FAR_PIECE {
            line.push(point);
        }
    }
    // Over the highest of the ground across it, and smoothed along it.
    let ground: Vec<f32> = (0..line.len())
        .map(|k| {
            let ahead = line[(k + 1).min(line.len() - 1)] - line[k.saturating_sub(1)];
            let across = ahead.normalize_or_zero().perp() * FAR_HALF;
            [-1.0, 0.0, 1.0]
                .map(|side| terrain.height(line[k] + across * side))
                .into_iter()
                .fold(f32::MIN, f32::max)
        })
        .collect();
    line.iter()
        .enumerate()
        .map(|(k, point)| {
            let near = &ground[k.saturating_sub(4)..(k + 5).min(ground.len())];
            let mean = near.iter().sum::<f32>() / near.len() as f32;
            let deck = mean.max(ground[k] - FAR_HIGH / 2.0) + FAR_HIGH;
            Vec3::new(point.x, deck, point.y)
        })
        .collect()
}

/// A far stretch of the wall along `line`: its body, its deck and its
/// merlons, plain, to be seen from afar.
fn far_mesh(line: &[Vec3], terrain: &Terrain) -> Mesh {
    let mut mesh = MeshBuilder::default();
    let across = |k: usize| {
        let ahead = line[(k + 1).min(line.len() - 1)] - line[k.saturating_sub(1)];
        let side = Vec3::new(ahead.z, 0.0, -ahead.x);
        side.normalize_or_zero()
    };
    let uv = |u: f32, v: f32| Vec2::new(u, v) / MASONRY;
    for k in 0..line.len() - 1 {
        let u = [k, k + 1].map(|k| k as f32 * FAR_PIECE);
        let shade = 0.82 + 0.16 * random01(k as u32 / 3 * 17 + 5);
        let stone = Color::srgb(shade, shade, 0.98 * shade);
        for side in [1.0, -1.0] {
            let out = across(k) * side;
            let end = |j: usize| {
                let top = line[j] + across(j) * side * FAR_HALF;
                let ground = terrain.height(top.xz()).min(top.y - 0.5) - FAR_FOOTING;
                (top, Vec3::new(top.x, ground, top.z) + out * 0.3)
            };
            let (a, b) = (end(k), end(k + 1));
            mesh.quad(
                [
                    (a.0, uv(u[0], 0.0)),
                    (b.0, uv(u[1], 0.0)),
                    (b.1, uv(u[1], b.0.y - b.1.y)),
                    (a.1, uv(u[0], a.0.y - a.1.y)),
                ],
                out,
                stone,
            );
            // A merlon: its two faces, its ends and its top.
            let (high, share, thick) = FAR_MERLON;
            let at = |t: f32, inward: f32, up: f32| {
                a.0.lerp(b.0, t) - out * inward + Vec3::Y * (up - 0.1)
            };
            for (inward, facing) in [(0.0, out), (thick, -out)] {
                mesh.quad(
                    [(0.0, 0.0), (share, 0.0), (share, high), (0.0, high)]
                        .map(|(t, up)| (at(t, inward, up), uv(u[0] + t * FAR_PIECE, -up))),
                    facing,
                    stone,
                );
            }
            let ahead = (b.0 - a.0).normalize_or_zero();
            for (t, facing) in [(0.0, -ahead), (share, ahead)] {
                mesh.quad(
                    [(0.0, 0.0), (thick, 0.0), (thick, high), (0.0, high)]
                        .map(|(inward, up)| (at(t, inward, up), uv(inward, -up))),
                    facing,
                    stone,
                );
            }
            mesh.quad(
                [(0.0, 0.0), (share, 0.0), (share, thick), (0.0, thick)]
                    .map(|(t, inward)| (at(t, inward, high), uv(t * FAR_PIECE, inward))),
                Vec3::Y,
                stone,
            );
        }
        let edge = |j: usize, side: f32| line[j] + across(j) * side * FAR_HALF;
        mesh.quad(
            [
                (edge(k, -1.0), uv(u[0], 0.0)),
                (edge(k + 1, -1.0), uv(u[1], 0.0)),
                (edge(k + 1, 1.0), uv(u[1], 2.0 * FAR_HALF)),
                (edge(k, 1.0), uv(u[0], 2.0 * FAR_HALF)),
            ],
            Vec3::Y,
            stone,
        );
    }
    mesh.build()
}

/// Where the towers of a far stretch along `line` stand, one every `every`
/// metres of it, looking along it.
fn far_towers(line: &[Vec3], every: f32) -> Vec<Transform> {
    let pieces = (every / FAR_PIECE).max(1.0) as usize;
    (0..line.len() - 1)
        .step_by(pieces)
        .map(|k| {
            let ahead = line[(k + 1).min(line.len() - 1)] - line[k.saturating_sub(1)];
            let turned = Quat::from_rotation_y(ahead.x.atan2(ahead.z));
            // (Its passage down on the deck.)
            Transform::from_translation(line[k] - Vec3::Y * 0.4).with_rotation(turned)
        })
        .collect()
}

impl Theme for GreatWall {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let packs = assets.packs;
        let pack = packs.get(PACK);
        let mut taken = Vec::new();
        let mut masonry = MeshBuilder::default();
        for prop in self.props {
            let half = half_of(pack, prop.model) * prop.scale;
            let placed = placed(track, terrain, scenery, prop, half);
            spawn_piece(world, pack, prop.model.name(), placed, &mut assets.mirrored);
            if matches!(prop.spot, Spot::Over { .. }) && prop.model.is_a_tower_over_the_road() {
                base(&mut masonry, terrain, &placed, half);
            }
            taken.push((placed.translation.xz(), half.max_element() + 1.5));
        }
        let stone = assets.materials.add(StandardMaterial {
            base_color_texture: Some(assets.textures.masonry.clone()),
            perceptual_roughness: 0.92,
            reflectance: 0.25,
            ..default()
        });
        // The war banners, on the parapets.
        for placed in on_the_battlements(track, scenery, self.banners) {
            let name = WallModel::BannerPole.name();
            spawn_piece(world, pack, name, placed, &mut assets.mirrored);
        }
        // The banners over the road.
        let mut poles = MeshBuilder::default();
        for gantry in scenery.gantries.iter().filter(|gantry| !gantry.drawn) {
            let (frame, size) = match hung_on(self.props, gantry) {
                Some((prop, size)) => {
                    let half = half_of(pack, prop.model) * prop.scale;
                    (placed(track, terrain, scenery, prop, half), size)
                }
                None => {
                    let index = track.index_at(gantry.along);
                    let over: Prop<WallModel> = Prop {
                        model: WallModel::BannerPole,
                        spot: Spot::Over {
                            along: gantry.along,
                        },
                        scale: 1.0,
                        turn: 0.0,
                        lean: 0.0,
                        facing_riders: false,
                    };
                    let (position, turned) = spot(track, &over);
                    let ground = track.surface_point(index, 0.0).y;
                    let frame =
                        Transform::from_xyz(position.x, ground, position.y).with_rotation(turned);
                    let out = track.wall() + THICK / 2.0;
                    let (foot, head, tall) = BETWEEN_POLES;
                    for side in [1.0, -1.0] {
                        let at = |up: f32| frame.transform_point(Vec3::new(side * out, up, 0.0));
                        poles.beam(at(-0.5), at(tall), 0.24, 0.24, LACQUER);
                        poles.beam(at(tall), at(tall + 0.35), 0.36, 0.36, GOLD);
                    }
                    let at = |side: f32| frame.transform_point(Vec3::new(side * out, head, 0.0));
                    poles.beam(at(-1.0), at(1.0), 0.14, 0.14, LACQUER);
                    (frame, (2.0 * out - 0.5, foot, head, 0.02))
                }
            };
            let (width, foot, head, _) = size;
            let image = sign_image(
                gantry.text.unwrap_or(""),
                GOLD,
                None,
                gantry.color,
                Some(GOLD),
                width / (head - foot),
            );
            world.spawn((
                Mesh3d(assets.meshes.add(cloth(&frame, size))),
                MeshMaterial3d(assets.materials.add(StandardMaterial {
                    base_color_texture: Some(assets.images.add(image)),
                    perceptual_roughness: 0.95,
                    reflectance: 0.15,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                })),
            ));
        }
        if !poles.is_empty() {
            world.spawn((
                Mesh3d(assets.meshes.add(poles.build())),
                MeshMaterial3d(assets.materials.add(StandardMaterial {
                    perceptual_roughness: 0.55,
                    ..default()
                })),
            ));
        }
        for wall in self.far_walls {
            let line = far_line(wall, terrain);
            world.spawn((
                Mesh3d(assets.meshes.add(far_mesh(&line, terrain))),
                MeshMaterial3d(stone.clone()),
            ));
            let half = half_of(pack, WallModel::Watchtower);
            for placed in far_towers(&line, wall.towers_every) {
                let name = WallModel::Watchtower.name();
                spawn_piece(world, pack, name, placed, &mut assets.mirrored);
                base(&mut masonry, terrain, &placed, half);
            }
            taken.extend(line.iter().map(|point| (point.xz(), FAR_HALF + 3.0)));
        }
        if !masonry.is_empty() {
            world.spawn((
                Mesh3d(assets.meshes.add(masonry.build())),
                MeshMaterial3d(stone),
            ));
        }
        taken
    }
}

/// The lips of the lap's jumps, by the points of its centre line: where each
/// goes up no more.
fn lips(track: &Track) -> impl Iterator<Item = usize> + '_ {
    let count = track.sample_count();
    (0..count).filter(move |&index| {
        let [before, here, after] =
            [index + count - 1, index, index + 1].map(|index| track.jump_at(index % count));
        here - before > 0.05 && after - here < 0.05
    })
}

/// Where the war banners of `rows` and those of the jumps stand: on the
/// parapet, their cloth across the road for the riders to see, none where the
/// road is off the wall nor where it narrows.
fn on_the_battlements(track: &Track, scenery: &Scenery, rows: &[Row]) -> Vec<Transform> {
    let out = track.wall() + THICK / 2.0;
    let in_rows = rows.iter().flat_map(|row| {
        let side = row.side.sign();
        row_points(track, row)
            .into_iter()
            .map(move |(index, _)| (index, side))
    });
    let at_lips = lips(track).flat_map(|index| [(index, 1.0), (index, -1.0)]);
    in_rows
        .chain(at_lips)
        .filter(|&(index, _)| {
            on_the_wall(track, scenery, index) && track.wall_at(index) > track.wall() - 0.05
        })
        .map(|(index, side)| {
            let along = index as f32 * track.step_length();
            let pole: Prop<WallModel> = Prop {
                model: WallModel::BannerPole,
                spot: Spot::Over { along },
                scale: 1.0,
                turn: 0.0,
                lean: 0.0,
                facing_riders: false,
            };
            let (_, turned) = spot(track, &pole);
            let foot = track.surface_point(index, side * out);
            Transform::from_translation(foot + Vec3::Y * (PARAPET - 0.05)).with_rotation(turned)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;
    use motorust_engine::bike::model::imported::read;
    use motorust_engine::circuits::Circuit;

    /// Each piece of the pack: its name and its points.
    fn pieces() -> Vec<(String, Vec<Vec3>)> {
        crate::game::register();
        read(motorust_engine::content::file(&format!(
            "models/{PACK}/props.bin"
        )))
        .meshes
        .into_iter()
        .map(|piece| {
            let points = piece
                .mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|positions| positions.as_float3())
                .expect("a prop has its points")
                .iter()
                .map(|&p| Vec3::from(p))
                .collect();
            (piece.name, points)
        })
        .collect()
    }

    fn points(pieces: &[(String, Vec<Vec3>)], model: WallModel) -> &[Vec3] {
        &pieces
            .iter()
            .find(|(name, _)| name == model.name())
            .unwrap_or_else(|| panic!("no {} in the pack", model.name()))
            .1
    }

    /// Half of what a model takes across and along.
    fn half(points: &[Vec3]) -> Vec2 {
        let low = points.iter().copied().reduce(Vec3::min).unwrap();
        let high = points.iter().copied().reduce(Vec3::max).unwrap();
        ((high - low) / 2.0).xz()
    }

    fn circuit() -> (&'static Circuit, &'static GreatWall, Track, Terrain) {
        let circuit = CIRCUITS
            .iter()
            .find(|circuit| circuit.name_en == "The Great Wall")
            .expect("it is a circuit");
        let theme = circuit.scenery.themes.get::<GreatWall>().expect("its wall");
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        (circuit, theme, track, terrain)
    }

    #[test]
    fn every_prop_is_in_the_pack_on_the_ground() {
        let pieces = pieces();
        for model in WallModel::ALL {
            let points = points(&pieces, model);
            let low = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!(low.abs() < 0.01, "{}: {low}", model.name());
        }
    }

    #[test]
    fn the_bikes_go_through_the_towers_and_do_not_fly_through_them() {
        let pieces = pieces();
        let (circuit, theme, track, terrain) = circuit();
        let mut towers = 0;
        let mut wrong = vec![];
        for prop in theme.props {
            let Spot::Over { along } = prop.spot else {
                continue;
            };
            towers += 1;
            let points = points(&pieces, prop.model);
            let half = half(points);
            let placed = placed(&track, &terrain, &circuit.scenery, prop, half);
            // A rider and their bike, with room over them: less by the walls,
            // where a passage's arch comes down.
            let mut least = [f32::MAX; 2];
            for &point in points {
                let point = placed.transform_point(point);
                let nearest = track.nearest(point.xz());
                let over = point.y - track.height_beside(&nearest);
                let share = nearest.distance / track.wall_at(nearest.index);
                if share < 1.0 {
                    let by_the_wall = usize::from(share > 0.6);
                    least[by_the_wall] = least[by_the_wall].min(over);
                }
            }
            if least[0] < 4.5 || least[1] < 3.8 {
                wrong.push(format!("{:?} at {along}: {least:?} m clear", prop.model));
            }
            // On no jump, and with none just before it to fly into it from.
            for before in 0..(2.0 * half.y + 25.0) as i32 {
                let index = track.index_at(along + half.y - before as f32);
                assert!(
                    track.jump_at(index) < 0.05,
                    "{:?} at {along}, {before} m past a jump",
                    prop.model
                );
            }
        }
        assert!(towers >= 5, "{towers}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn what_stands_by_the_wall_is_clear_of_it_and_on_the_ground() {
        let pieces = pieces();
        let (circuit, theme, track, terrain) = circuit();
        let mut wrong = vec![];
        for prop in theme.props {
            let half = half(points(&pieces, prop.model)) * prop.scale;
            let placed = placed(&track, &terrain, &circuit.scenery, prop, half);
            // How far past the road's edge its nearest corner is.
            let clear = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)]
                .map(|(x, z)| {
                    let corner = placed.translation.xz()
                        + (placed.rotation * Vec3::new(x * half.x, 0.0, z * half.y)).xz();
                    let nearest = track.nearest(corner);
                    nearest.distance - track.wall_at(nearest.index)
                })
                .into_iter()
                .fold(f32::MAX, f32::min);
            let sunk = terrain.height(placed.translation.xz()) - placed.translation.y;
            let (least, on_the_ground) = match prop.spot {
                Spot::Over { .. } => continue,
                Spot::Road { lateral, .. } if lateral.abs() < track.wall() + THICK => (0.0, false),
                _ => (THICK, true),
            };
            if clear < least || (on_the_ground && !(0.0..4.5).contains(&sunk)) {
                wrong.push(format!(
                    "{:?} at {:?}: {clear} m from the road, {sunk} m into the slope",
                    prop.model, prop.spot
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn each_jump_on_the_wall_has_its_banners_and_each_gantry_its_cloth() {
        let (circuit, theme, track, _) = circuit();
        let lips: Vec<usize> = lips(&track).collect();
        let jumps: usize = circuit.layout.jumps.iter().map(|jump| jump.count).sum();
        assert_eq!(lips.len(), jumps);
        let poles = on_the_battlements(&track, &circuit.scenery, &[]);
        let on_it = lips
            .iter()
            .filter(|&&index| on_the_wall(&track, &circuit.scenery, index))
            .count();
        assert!(on_it > 8, "{on_it}");
        assert_eq!(poles.len(), 2 * on_it);
        for pole in &poles {
            let nearest = track.nearest(pole.translation.xz());
            assert!(nearest.distance > track.wall());
        }
        // Its checkpoints hang where the road goes through something,
        // and the line's banner between two poles.
        let hung = |along: f32| {
            let gantry = circuit
                .scenery
                .gantries
                .iter()
                .find(|gantry| gantry.along == along)
                .expect("a gantry there");
            assert!(!gantry.drawn, "the engine draws none");
            hung_on(theme.props, gantry).is_some()
        };
        for gantry in circuit.scenery.gantries {
            assert_eq!(hung(gantry.along), gantry.along > 0.0, "{}", gantry.along);
        }
    }

    #[test]
    fn the_far_walls_stand_on_their_mountains_far_from_the_road() {
        let (_, theme, track, terrain) = circuit();
        assert!(theme.far_walls.len() >= 2);
        let mut wrong = vec![];
        for (k, wall) in theme.far_walls.iter().enumerate() {
            let line = far_line(wall, &terrain);
            assert!(line.len() > 60, "{}", line.len());
            assert!(far_towers(&line, wall.towers_every).len() >= 3);
            // Never in the ground, nor high over it but across a gully; no
            // steeper than the old walls' steepest stairs; and out of the way.
            for pair in line.windows(2) {
                let up = pair[0].y - terrain.height(pair[0].xz());
                let grade = (pair[1].y - pair[0].y) / pair[0].xz().distance(pair[1].xz());
                let away = track.distance_to_centerline(pair[0].xz());
                if !(2.0..20.0).contains(&up) || grade.abs() > 1.4 || away < 90.0 {
                    wrong.push(format!(
                        "wall {k} at {}: {up} m up, grade {grade}, {away} m from the road",
                        pair[0]
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
