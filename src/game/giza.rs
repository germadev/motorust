//! What stands round Arenas de Giza's circuit ([`Giza`]): the pyramids; the
//! temple's gate over the start, two sloping towers with their flagpoles
//! either side of a lintel; the avenue before it, between small sphinxes and
//! colonnades, some of their columns fallen, to two colossi and the great
//! sphinx; obelisks, tombs, and blocks left lying round the outside of the
//! bends; and the village by the river, the track its street: houses of mud
//! brick, the market's stalls, and cloths hung from side to side for their
//! shade, with the feluccas past it.
//!
//! Meshy's models of Egypt (`docs/egypt-props.md`) are in the pack `egypt`
//! (`tools/import_egypt.py`). What has none is built here, in code: the great
//! pyramids, course upon course of limestone, the tombs, the cloths, the
//! jars, and the gate's plinths and flagpoles. The sand, its dunes and the
//! track are the engine's; what a motocross track has beside it, the theme
//! `motocross`'s ([`super::motocross`]).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"giza": (...)`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::mirror::MirrorPoint;
use motorust_engine::world::prop_pack::{PropPack, spot};
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Prop, Row, Scenery, Spot};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::textures::MASONRY;
use motorust_engine::world::themes::Theme;

/// The folder of its models (`assets/models/egypt/`).
const PACK: &str = "egypt";

/// The colours of its stones, as tints over the masonry's texture:
/// limestone, that of the pyramids' last casing, and sandstone.
const LIMESTONE: Color = Color::srgb(1.32, 1.14, 0.84);
const CASING: Color = Color::srgb(1.5, 1.38, 1.12);
const SANDSTONE: Color = Color::srgb(1.36, 1.08, 0.74);
/// And of what is not masonry: gilding, the faded paint of the
/// temple's bands, and its flagpoles.
const GOLD: Color = Color::srgb(0.9, 0.68, 0.26);
const PAINT_BLUE: Color = Color::srgb(0.2, 0.36, 0.46);
const PAINT_RED: Color = Color::srgb(0.52, 0.2, 0.13);
const CEDAR: Color = Color::srgb(0.32, 0.2, 0.12);
/// How far what stands on the ground goes into it (m).
const SUNK: f32 = 0.5;
/// How many courses each repetition of the masonry's texture has.
const TEXTURE_COURSES: f32 = 8.0;

/// A pyramid's courses: how high each is (m), how far the edge of one may
/// stand out or in (m), and how far down into the ground they go (m).
const COURSE: f32 = 1.3;
const UNEVEN: f32 = 0.22;
const BURIED: f32 = 6.0;
/// Its tip is gone, down to this much of its base across.
const TIP: f32 = 0.045;

/// The plinth under each tower of the temple's gate (m): its corners from
/// the gate's middle, on one side, down into the ground, which falls away
/// either side of the track there.
const PLINTH: (Vec3, Vec3) = (Vec3::new(7.25, -3.0, -6.4), Vec3::new(22.05, 0.55, 6.4));
/// Where the flagpoles of the temple's gate stand (m): how far from its
/// middle, across and along the track, and how high they are.
const FLAGPOLES: Vec3 = Vec3::new(12.45, 6.05, 30.0);

/// Egypt, round a motocross track.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Giza {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pyramids: &'static [Pyramid],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<GizaModel>],
    /// Rows of colonnades, each of four columns under their lintel and one
    /// fallen.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub columns: &'static [Row],
    /// Rows of small ram-headed sphinxes on their plinths, facing the track.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub sphinxes: &'static [Row],
    /// The village: rows of mud-brick houses, most with their doors to the
    /// track; of market stalls; and of cloths hung over it, for
    /// their shade (a row's side and lateral say nothing of these).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub houses: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub stalls: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub shades: &'static [Row],
    /// Rows of palms, two date palms for each doum palm: none in the water.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub palms: &'static [Row],
    /// Rows of blocks of stone, lying about.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub blocks: &'static [Row],
    /// Rows of fallen columns, half in the sand, each lying its own way.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub fallen: &'static [Row],
    /// Rows of acacias, each alone on the dunes, some way either side of it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub acacias: &'static [Row],
}

/// A pyramid, its sides to the four points of the compass.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pyramid {
    pub center: Vec2,
    /// How wide its base is and how high it was, whole (m).
    pub base: f32,
    pub height: f32,
    /// How much of it, from its tip down, still has its smooth casing.
    #[serde(default)]
    pub cased: f32,
    /// Whether it is the model: its blocks are a fourteenth of its height,
    /// right for a small one, but a great one looks small with them. The
    /// others are built here, course by course.
    #[serde(default)]
    pub model: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum GizaModel {
    /// The temple's gate, over the track, a model.
    Gate,
    /// A model too.
    Obelisk,
    /// A flat-topped tomb with sloping sides.
    Mastaba,
    /// Models: the great sphinx, a seated colossus, the head of a greater one
    /// fallen on the sand, a camel lying down, a boat of the river, afloat on
    /// it, a tent of the Bedouin, a well, a shaduf (its bucket to its right),
    /// and an old expedition truck (its cab to its left).
    Sphinx,
    Colossus,
    Head,
    Camel,
    Felucca,
    Tent,
    Well,
    Shaduf,
    Truck,
}

impl GizaModel {
    /// Its piece's name in the pack, if it is a model.
    fn piece(self) -> Option<&'static str> {
        match self {
            GizaModel::Sphinx => Some("eg_sphinx"),
            GizaModel::Colossus => Some("eg_colossus"),
            GizaModel::Head => Some("eg_statue_head"),
            GizaModel::Camel => Some("eg_camel"),
            GizaModel::Felucca => Some("eg_felucca"),
            GizaModel::Tent => Some(TENT),
            GizaModel::Well => Some(WELL),
            GizaModel::Shaduf => Some(SHADUF),
            GizaModel::Truck => Some("eg_expedition_truck"),
            GizaModel::Gate => Some("eg_temple_pylon"),
            GizaModel::Obelisk => Some("eg_obelisk"),
            GizaModel::Mastaba => None,
        }
    }
}

/// The texture's place at `u` metres along a wall and `v` up it, its blocks
/// `size` times as big as a fortress's.
fn uv(u: f32, v: f32, size: f32) -> Vec2 {
    Vec2::new(u / (MASONRY.x * size), -v / (MASONRY.y * size))
}

/// A block standing on its foot in `frame`: from `low` to `high`, its top
/// as much further in on each side as `inset` says (across and deep, out if
/// negative), its stones `size` times as big as the texture's.
fn block(
    mesh: &mut MeshBuilder,
    frame: &Transform,
    (low, high): (Vec3, Vec3),
    inset: Vec2,
    size: f32,
    color: Color,
) {
    block_from(mesh, frame, (low, high), inset, size, Vec2::ZERO, color);
}

/// The same, its texture beginning `from` metres along it and up it, so that
/// blocks one on the other do not all have their joints in line.
fn block_from(
    mesh: &mut MeshBuilder,
    frame: &Transform,
    (low, high): (Vec3, Vec3),
    inset: Vec2,
    size: f32,
    from: Vec2,
    color: Color,
) {
    let uv = |u: f32, v: f32, size: f32| uv(u + from.x, v + from.y, size);
    let at = |x: f32, y: f32, z: f32| frame.transform_point(Vec3::new(x, y, z));
    let facing = |v: Vec3| frame.rotation * v;
    let (ix, iz) = (inset.x, inset.y);
    let tall = high.y - low.y;
    for (z0, z1, way) in [(low.z, low.z + iz, -1.0), (high.z, high.z - iz, 1.0)] {
        mesh.quad(
            [
                (at(low.x, low.y, z0), uv(low.x, 0.0, size)),
                (at(high.x, low.y, z0), uv(high.x, 0.0, size)),
                (at(high.x - ix, high.y, z1), uv(high.x - ix, tall, size)),
                (at(low.x + ix, high.y, z1), uv(low.x + ix, tall, size)),
            ],
            facing(Vec3::Z * way),
            color,
        );
    }
    for (x0, x1, way) in [(low.x, low.x + ix, -1.0), (high.x, high.x - ix, 1.0)] {
        mesh.quad(
            [
                (at(x0, low.y, low.z), uv(low.z, 0.0, size)),
                (at(x0, low.y, high.z), uv(high.z, 0.0, size)),
                (at(x1, high.y, high.z - iz), uv(high.z - iz, tall, size)),
                (at(x1, high.y, low.z + iz), uv(low.z + iz, tall, size)),
            ],
            facing(Vec3::X * way),
            color,
        );
    }
    for (y, x, z, way) in [(high.y, ix, iz, 1.0), (low.y, 0.0, 0.0, -1.0)] {
        mesh.quad(
            [
                (low.x + x, low.z + z),
                (high.x - x, low.z + z),
                (high.x - x, high.z - z),
                (low.x + x, high.z - z),
            ]
            .map(|(x, z)| (at(x, y, z), uv(x, z, size))),
            facing(Vec3::Y * way),
            color,
        );
    }
}

/// How high the foot of `pyramid` is: the lowest ground under its edges.
fn foot(terrain: &Terrain, pyramid: &Pyramid) -> f32 {
    let half = pyramid.base / 2.0;
    (0..32)
        .map(|k| {
            let share = (k % 8) as f32 / 4.0 - 1.0;
            let edge = match k / 8 {
                0 => Vec2::new(share, -1.0),
                1 => Vec2::new(1.0, share),
                2 => Vec2::new(-share, 1.0),
                _ => Vec2::new(-1.0, -share),
            };
            terrain.height(pyramid.center + half * edge)
        })
        .fold(f32::MAX, f32::min)
}

/// A pyramid's mesh, its foot at `ground`: its courses, one upon the other,
/// each a block of the texture high, and its casing, where it is left,
/// standing a little out of them.
fn pyramid_mesh(pyramid: &Pyramid, ground: f32) -> Mesh {
    let mut mesh = MeshBuilder::default();
    let frame = Transform::from_xyz(pyramid.center.x, ground, pyramid.center.y);
    // Its blocks, a course each.
    let size = COURSE * TEXTURE_COURSES / MASONRY.y;
    let slope = pyramid.base / 2.0 / pyramid.height;
    let half_at = |up: f32| pyramid.base / 2.0 - slope * up;
    let top = pyramid.height * (1.0 - TIP);
    let cased = pyramid.height * (1.0 - pyramid.cased);
    let courses = (top / COURSE) as usize;
    let seed = (pyramid.base * 7.0) as u32;
    let mut up = 0.0;
    for k in 0..courses {
        let low = if k == 0 { -BURIED } else { up };
        up = (k + 1) as f32 * COURSE;
        if up > cased {
            up = up.min(cased);
        }
        let uneven = UNEVEN * (2.0 * random01(seed + k as u32) - 1.0);
        let half = half_at(k as f32 * COURSE) + uneven;
        // Broad, faint bands: courses of better or worse stone.
        let shade = 0.92 + 0.16 * random01(seed * 3 + k as u32 / 3);
        let stone = LIMESTONE.to_srgba() * shade;
        let from = Vec2::new(
            37.0 * random01(seed * 5 + k as u32),
            k as f32 * COURSE + (low - k as f32 * COURSE).min(0.0),
        );
        block_from(
            &mut mesh,
            &frame,
            (Vec3::new(-half, low, -half), Vec3::new(half, up, half)),
            Vec2::ZERO,
            size,
            from,
            stone.into(),
        );
        if up >= cased {
            break;
        }
    }
    if pyramid.cased > 0.0 {
        let (low, high) = (half_at(cased) + 0.9, half_at(top) + 0.5);
        block(
            &mut mesh,
            &frame,
            (Vec3::new(-low, cased - 0.4, -low), Vec3::new(low, top, low)),
            Vec2::splat(low - high),
            size,
            CASING,
        );
    }
    mesh.build()
}

/// The flagpoles of the temple's gate, two against each face of it, before
/// the niches its towers have for them, with their pennants.
fn flagpoles(plain: &mut MeshBuilder, frame: &Transform) {
    let (out, face, tall) = (FLAGPOLES.x, FLAGPOLES.y, FLAGPOLES.z);
    for side in [1.0, -1.0] {
        for front in [1.0, -1.0] {
            let at = |x: f32, up: f32| frame.transform_point(Vec3::new(x, up, front * face));
            let x = side * out;
            plain.beam(at(x, -1.0), at(x, tall), 0.36, 0.36, CEDAR);
            plain.beam(at(x, tall), at(x, tall + 0.7), 0.2, 0.2, GOLD);
            let color = if side * front > 0.0 {
                PAINT_RED
            } else {
                PAINT_BLUE
            };
            for way in [1.0, -1.0] {
                plain.triangle(
                    [
                        (at(x, tall - 0.2), Vec2::ZERO),
                        (at(x, tall - 2.6), Vec2::ZERO),
                        (at(x + 4.4, tall - 1.2), Vec2::ZERO),
                    ],
                    frame.rotation * Vec3::Z * way,
                    color,
                );
            }
        }
    }
}

/// A flat-topped tomb, its door on the side it faces.
fn mastaba(stone: &mut MeshBuilder, plain: &mut MeshBuilder, frame: &Transform) {
    let half = Vec3::new(9.0, 5.2, 5.5);
    block(
        stone,
        frame,
        (
            Vec3::new(-half.x, -1.5, -half.z),
            Vec3::new(half.x, half.y, half.z),
        ),
        Vec2::splat(1.3),
        2.0,
        LIMESTONE,
    );
    for z in [-1.0, 1.0] {
        let (a, b) = match z > 0.0 {
            true => (half.z - 1.2, half.z - 0.3),
            false => (0.3 - half.z, 1.2 - half.z),
        };
        let dark = Color::srgb(0.12, 0.09, 0.07);
        block(
            plain,
            frame,
            (Vec3::new(-0.8, -0.5, a), Vec3::new(0.8, 2.4, b)),
            Vec2::ZERO,
            1.0,
            dark,
        );
    }
}

/// The piles of blocks of `row`: turned any way, some bigger than others, a
/// little in the sand.
fn stones(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    (row_points(track, row).into_iter().enumerate())
        .map(|(k, (index, point))| {
            let random = |n: u32| random01(k as u32 * 53 + index as u32 * 7 + n);
            Transform::from_xyz(point.x, terrain.height(point) - 0.35, point.y)
                .with_rotation(Quat::from_rotation_y(random(0) * TAU))
                .with_scale(Vec3::splat(0.55 + 0.5 * random(1)))
        })
        .collect()
}

/// The village's house and the market's stalls, one after another along a
/// row, and the date palm: their pieces in the pack.
const HOUSE: &str = "eg_mudbrick_house";
const STALLS: [&str; 3] = [
    "eg_market_stall",
    "eg_market_stall_blue",
    "eg_market_stall_ochre",
];
const JARS: &str = "eg_water_jars";
const PALM: &str = "date_palm";
const DOUM: &str = "doum_palm";
const ACACIA: &str = "acacia_desert";
/// A row of columns under a lintel, one fallen at its end; a small ram-headed
/// sphinx; a pile of blocks of stone; a fallen column, broken in three; a
/// tent; and a pyramid.
const COLONNADE: &str = "eg_colonnade";
const RAM: &str = "eg_sphinx_small";
const BLOCKS: &str = "eg_stone_blocks";
const FALLEN: &str = "eg_column_fallen";
const TENT: &str = "eg_bedouin_tent";
const WELL: &str = "eg_well";
const SHADUF: &str = "eg_shaduf";
/// Those drawn whole from afar too: of few triangles and many loose parts,
/// that come to splinters with fewer.
const WHOLE: [&str; 7] = [BLOCKS, FALLEN, TENT, WELL, SHADUF, DOUM, ACACIA];
/// How high a fallen column is, lying on level ground (m).
const FALLEN_HIGH: f32 = 4.3;
const PYRAMID: &str = "eg_pyramid";
/// The plaster of the houses, as tints of their model's.
const PLASTERS: [Color; 4] = [
    Color::srgb(1.0, 1.0, 1.0),
    Color::srgb(1.06, 1.08, 1.12),
    Color::srgb(0.88, 0.84, 0.8),
    Color::srgb(1.0, 0.92, 0.84),
];
/// The cloths hung over the street, and the clay of the jars.
const CLOTHS: [Color; 5] = [
    Color::srgb(0.62, 0.2, 0.14),
    Color::srgb(0.2, 0.4, 0.48),
    Color::srgb(0.78, 0.56, 0.2),
    Color::srgb(0.42, 0.2, 0.3),
    Color::srgb(0.3, 0.42, 0.26),
];
const LINEN: Color = Color::srgb(0.86, 0.8, 0.68);
/// The cloths over the street (m): how high they hang from their poles, how
/// much lower their middle is, how long each is along the track, and how far
/// past the walls the poles stand.
const SHADE_HIGH: f32 = 8.6;
const SHADE_SAG: f32 = 1.1;
const SHADE_LONG: f32 = 4.6;
const SHADE_PAST: f32 = 0.9;

/// Where what is in `row` stands and how it is turned, its front
/// (+Z) to the track, on the lowest ground round it, `half` across and deep.
fn to_the_track(track: &Track, terrain: &Terrain, row: &Row, half: Vec2) -> Vec<Transform> {
    row_points(track, row)
        .into_iter()
        .map(|(index, point)| {
            let away = track.offset_point(index, 0.0) - point;
            let turned = Quat::from_rotation_y(away.x.atan2(away.y));
            let ground = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, z)| {
                    let corner = turned * Vec3::new(x * half.x, 0.0, z * half.y);
                    terrain.height(point + corner.xz())
                })
                .into_iter()
                .fold(f32::MAX, f32::min);
            Transform::from_xyz(point.x, ground, point.y).with_rotation(turned)
        })
        .collect()
}

/// The cloth over the street at lap index `index`: hung between two poles
/// either side and sagging, in one colour or striped with linen.
fn shade(plain: &mut MeshBuilder, track: &Track, terrain: &Terrain, index: usize, seed: u32) {
    const ACROSS: usize = 10;
    let (middle, heading) = track.pose_at(index);
    let ahead = Quat::from_rotation_y(heading) * Vec3::NEG_Z;
    let left = Quat::from_rotation_y(heading) * Vec3::NEG_X;
    let ground = track.surface_point(index, 0.0).y;
    let half = track.wall_at(index) + SHADE_PAST;
    let at = |side: f32, up: f32, along: f32| {
        Vec3::new(middle.x, ground + up, middle.y) + left * side * half + ahead * along
    };
    let long = SHADE_LONG / 2.0;
    for side in [-1.0, 1.0] {
        for along in [-long, long] {
            let head = at(side, SHADE_HIGH + 0.15, along);
            let foot = Vec3::new(head.x, terrain.height(head.xz()) - 0.6, head.z);
            plain.beam(foot, head, 0.16, 0.16, CEDAR);
        }
    }
    let color = CLOTHS[(seed as usize * 7 + 2) % CLOTHS.len()];
    let striped = seed % 2 == 1;
    let hang = |k: usize| {
        let side = 2.0 * k as f32 / ACROSS as f32 - 1.0;
        (side, SHADE_HIGH - SHADE_SAG * (1.0 - side * side))
    };
    for k in 0..ACROSS {
        let ((a, up_a), (b, up_b)) = (hang(k), hang(k + 1));
        let color = if striped && k % 2 == 1 { LINEN } else { color };
        for way in [1.0, -1.0] {
            let lift = 0.015 * way;
            plain.quad(
                [
                    at(a, up_a + lift, -long),
                    at(b, up_b + lift, -long),
                    at(b, up_b + lift, long),
                    at(a, up_a + lift, long),
                ]
                .map(|p| (p, Vec2::ZERO)),
                Vec3::Y * way,
                color,
            );
        }
    }
}

/// The houses of a row, each of its own size (its doors' and all), and
/// which it is: some a little back from the others, none nearer the track,
/// and one in four with its side to it.
fn houses(track: &Track, terrain: &Terrain, row: &Row) -> Vec<(Transform, u32)> {
    let seed = row.span.from as u32 * 3 + (row.side.sign() > 0.0) as u32 * 101;
    to_the_track(track, terrain, row, Vec2::splat(3.6))
        .into_iter()
        .enumerate()
        .map(|(k, mut frame)| {
            let seed = seed + 17 * k as u32;
            let random = |n: u32| random01(seed * 11 + n);
            let back = frame.rotation * Vec3::NEG_Z * 1.2 * random(1);
            frame.translation += back;
            if side_on(seed) {
                let way = if random(2) < 0.5 { 1.0 } else { -1.0 };
                frame.rotate_local_y(way * FRAC_PI_2);
            }
            frame.scale = Vec3::new(
                0.95 + 0.2 * random(3),
                0.88 + 0.34 * random(4),
                0.95 + 0.2 * random(5),
            );
            (frame, seed)
        })
        .collect()
}

/// Whether house `seed` stands with its side to the track.
fn side_on(seed: u32) -> bool {
    random01(seed * 11 + 6) < 0.25
}

/// The stalls of a row: some show the riders their other side, which has
/// its rug and its sacks too, and none is quite straight.
fn stalls(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    let seed = row.span.from as u32;
    let mut all = to_the_track(track, terrain, row, Vec2::new(1.8, 1.35));
    for (k, frame) in all.iter_mut().enumerate() {
        let random = |n: u32| random01(seed + 29 * k as u32 + n);
        let half = if random(1) < 0.35 { PI } else { 0.0 };
        frame.rotate_local_y(half + 0.2 * (random(2) - 0.5));
    }
    all
}

/// The colonnades of a row, along the track, some with their fallen column
/// at one end and some at the other.
fn colonnades(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    let seed = row.span.from as u32 * 5 + (row.side.sign() > 0.0) as u32;
    let mut all = to_the_track(track, terrain, row, Vec2::new(8.6, 1.6));
    for (k, frame) in all.iter_mut().enumerate() {
        if random01(seed + 97 * k as u32) < 0.5 {
            frame.rotate_local_y(PI);
        }
        frame.translation.y -= 0.25;
    }
    all
}

/// The fallen columns of a row, each lying its own way along the slope of the
/// sand, rolled over as it fell and sunk as far as its shaft lies in it: its
/// capital is wider.
fn fallen(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    /// From its middle towards its ends (m), and how deep it is.
    const REACH: f32 = 3.0;
    const DEEP: f32 = 1.2;
    let seed = row.span.from as u32 * 7 + (row.side.sign() > 0.0) as u32;
    row_points(track, row)
        .into_iter()
        .enumerate()
        .map(|(k, (_, point))| {
            let random = |n: u32| random01(seed + 41 * k as u32 + n);
            let scale = 0.85 + 0.3 * random(1);
            let yaw = Quat::from_rotation_y(TAU * random(2));
            let out = (yaw * Vec3::Z).xz() * REACH * scale;
            let (head, foot) = (terrain.height(point + out), terrain.height(point - out));
            let pitch = -((head - foot) / (2.0 * REACH * scale)).atan();
            // Rolled about its own middle, which is half its height up.
            let axis = Vec3::Y * FALLEN_HIGH / 2.0;
            let roll = Quat::from_rotation_z(TAU * random(3));
            let lying = yaw * Quat::from_rotation_x(pitch);
            let ground = Vec3::new(point.x, (head + foot) / 2.0 - DEEP * scale, point.y);
            Transform::from_translation(ground + lying * (axis - roll * axis) * scale)
                .with_rotation(lying * roll)
                .with_scale(Vec3::splat(scale))
        })
        .collect()
}

/// The small sphinxes of a row, their plinths a little in the sand.
fn rams(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    let mut all = to_the_track(track, terrain, row, Vec2::new(0.8, 2.2));
    for frame in &mut all {
        frame.translation.y -= 0.1;
    }
    all
}

/// Where the model of `pyramid`, of `size` as made, stands, `ground` high, and
/// how big it is there:
/// not all with the same face to the south.
fn pyramid_placed(pyramid: &Pyramid, ground: f32, size: Vec3) -> Transform {
    let quarter = (pyramid.base * 7.0) as u32 % 4;
    Transform::from_xyz(pyramid.center.x, ground - 0.5, pyramid.center.y)
        .with_rotation(Quat::from_rotation_y(quarter as f32 * FRAC_PI_2))
        .with_scale(Vec3::new(
            pyramid.base / size.x,
            pyramid.height / size.y,
            pyramid.base / size.z,
        ))
}

/// The jars by the houses of a row, at a corner of most of those with their
/// doors to the track.
fn jars(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    houses(track, terrain, row)
        .into_iter()
        .filter(|&(_, seed)| !side_on(seed) && random01(seed * 11 + 7) > 0.3)
        .map(|(house, seed)| {
            let random = |n: u32| random01(seed * 11 + n);
            let at = house.transform_point(Vec3::new(-4.6, 0.0, 1.9)).xz();
            Transform::from_xyz(at.x, terrain.height(at) - 0.06, at.y)
                .with_rotation(Quat::from_rotation_y(random(8) * TAU))
                .with_scale(Vec3::splat(0.75 + 0.25 * random(9)))
        })
        .collect()
}

/// The acacias of a row, up to 9 m nearer or farther than it says.
fn acacias(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    (row_points(track, row).into_iter().enumerate())
        .map(|(k, (index, point))| {
            let random = |n: u32| random01(k as u32 * 8 + n + 91_000 + row.span.from as u32);
            let out = (point - track.offset_point(index, 0.0)).normalize_or_zero();
            let point = point + out * 18.0 * (random(0) - 0.5);
            Transform::from_xyz(point.x, terrain.height(point) - 0.35, point.y)
                .with_rotation(Quat::from_rotation_y(random(1) * TAU))
                .with_scale(Vec3::splat(0.8 + 0.5 * random(2)))
        })
        .collect()
}

/// The palms of a row, turned and sized each its own way, and which each is:
/// none in the water.
fn palms(track: &Track, terrain: &Terrain, row: &Row) -> Vec<(Transform, &'static str)> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, point))| terrain.height(*point) >= terrain.water_level(*point) + 1.0)
        .map(|(k, (_, point))| {
            let random = |n: u32| random01(k as u32 * 8 + n + 73_000 + row.lateral as u32);
            let (name, size) = if k % 3 == 1 {
                (DOUM, 0.8 + 0.3 * random(1))
            } else {
                (PALM, 0.62 + 0.38 * random(1))
            };
            let placed = Transform::from_xyz(point.x, terrain.height(point) - 0.25, point.y)
                .with_rotation(Quat::from_rotation_y(random(0) * TAU))
                .with_scale(Vec3::splat(size));
            (placed, name)
        })
        .collect()
}

/// Spawns the model `name` in `material`, lighter from afar.
fn spawn_model(
    world: &mut ChildSpawnerCommands,
    pack: &PropPack,
    name: &str,
    material: &Handle<StandardMaterial>,
    placed: Transform,
    mirrored: &mut Vec<MirrorPoint>,
) {
    let piece = pack.piece(name);
    let mut model = world.spawn((MeshMaterial3d(material.clone()), placed));
    if WHOLE.contains(&name) {
        model.insert(Mesh3d(piece.mesh.clone()));
    } else {
        model.insert(piece.drawn());
    }
    mirrored.extend(piece.surface.iter().map(|point| point.placed(&placed)));
}

/// Where `prop` stands: on its ground, or over the track.
fn placed(track: &Track, terrain: &Terrain, prop: &Prop<GizaModel>) -> Transform {
    let (position, turned) = spot(track, prop);
    let ground = match prop.spot {
        Spot::Over { along } => track.surface_point(track.index_at(along), 0.0).y,
        _ if prop.model == GizaModel::Felucca => terrain.water_level(position),
        _ => terrain.height(position),
    };
    // A model's foot is not quite flat: a little of it is under the sand.
    let sunk = match prop.model {
        GizaModel::Sphinx | GizaModel::Colossus => SUNK,
        // (It came with sand of its own round it, of another colour.)
        GizaModel::Head => 0.9,
        GizaModel::Camel => 0.12,
        // (Its draught.)
        GizaModel::Felucca => 0.9,
        // (Its rugs lie on the sand.)
        GizaModel::Tent => 0.0,
        GizaModel::Well | GizaModel::Shaduf => 0.3,
        GizaModel::Truck => 0.12,
        GizaModel::Gate => 0.4,
        GizaModel::Obelisk => 0.3,
        GizaModel::Mastaba => 0.0,
    };
    Transform::from_xyz(position.x, ground - sunk * prop.scale, position.y)
        .with_rotation(turned)
        .with_scale(Vec3::splat(prop.scale))
}

/// How much ground a prop takes round its middle (m).
fn reach(model: GizaModel) -> f32 {
    match model {
        GizaModel::Gate => 0.0,
        GizaModel::Obelisk => 4.0,
        GizaModel::Mastaba => 12.0,
        GizaModel::Sphinx => 21.0,
        GizaModel::Colossus => 7.0,
        GizaModel::Head => 8.0,
        GizaModel::Camel => 1.7,
        GizaModel::Felucca => 7.0,
        GizaModel::Tent => 7.0,
        GizaModel::Well => 2.2,
        GizaModel::Shaduf | GizaModel::Truck => 4.0,
    }
}

impl Giza {
    /// What of the village is built here: the jars by its doors and the
    /// cloths over its street.
    fn village(&self, track: &Track, terrain: &Terrain) -> MeshBuilder {
        let mut plain = MeshBuilder::default();
        for row in self.shades {
            for (k, (index, _)) in row_points(track, row).into_iter().enumerate() {
                shade(&mut plain, track, terrain, index, k as u32);
            }
        }
        plain
    }

    /// The rest of it but the pyramids: what is of masonry, and what is not.
    fn meshes(&self, track: &Track, terrain: &Terrain) -> (MeshBuilder, MeshBuilder) {
        let (mut stone, mut plain) = (MeshBuilder::default(), MeshBuilder::default());
        for prop in self.props {
            let frame = placed(track, terrain, prop);
            match prop.model {
                GizaModel::Gate => {
                    let (low, high) = PLINTH;
                    let mirrored = |p: Vec3, x: f32| Vec3::new(x, p.y, p.z);
                    let left = (mirrored(low, -high.x), mirrored(high, -low.x));
                    for corners in [(low, high), left] {
                        block(&mut stone, &frame, corners, Vec2::ZERO, 2.0, SANDSTONE);
                    }
                    flagpoles(&mut plain, &frame);
                }
                GizaModel::Mastaba => mastaba(&mut stone, &mut plain, &frame),
                // (Models, spawned one by one.)
                GizaModel::Obelisk
                | GizaModel::Sphinx
                | GizaModel::Colossus
                | GizaModel::Head
                | GizaModel::Camel
                | GizaModel::Felucca
                | GizaModel::Tent
                | GizaModel::Well
                | GizaModel::Shaduf
                | GizaModel::Truck => {}
            }
        }
        (stone, plain)
    }
}

impl Giza {
    /// The ground each thing by the track stands on, and no more: for the
    /// people who watch to stand between them.
    pub fn standing(&self, track: &Track, terrain: &Terrain) -> Vec<Footprint> {
        let mut taken = Vec::new();
        let mut stand = |frame: &Transform, reach: f32| taken.push((frame.translation.xz(), reach));
        for prop in self.props {
            if prop.model != GizaModel::Gate {
                stand(
                    &placed(track, terrain, prop),
                    0.8 * reach(prop.model) * prop.scale,
                );
            }
        }
        for row in self.houses {
            for (frame, _) in houses(track, terrain, row) {
                stand(&frame, 4.6);
            }
            jars(track, terrain, row)
                .iter()
                .for_each(|frame| stand(frame, 0.8));
        }
        for row in self.stalls {
            stalls(track, terrain, row)
                .iter()
                .for_each(|frame| stand(frame, 2.2));
        }
        for row in self.sphinxes {
            rams(track, terrain, row)
                .iter()
                .for_each(|frame| stand(frame, 2.2));
        }
        for row in self.palms {
            palms(track, terrain, row)
                .iter()
                .for_each(|(frame, _)| stand(frame, 0.7));
        }
        for row in self.acacias {
            acacias(track, terrain, row)
                .iter()
                .for_each(|frame| stand(frame, 0.8));
        }
        for row in self.blocks {
            stones(track, terrain, row)
                .iter()
                .for_each(|frame| stand(frame, 2.0));
        }
        for row in self.fallen {
            fallen(track, terrain, row)
                .iter()
                .for_each(|frame| stand(frame, 4.5));
        }
        for row in self.columns {
            for frame in colonnades(track, terrain, row) {
                for along in [-6.0, -3.0, 0.0, 3.0, 6.0] {
                    let at = Transform::from_translation(frame.transform_point(Vec3::X * along));
                    stand(&at, 2.6);
                }
            }
        }
        taken
    }
}

impl Theme for Giza {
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
        let masonry = assets.materials.add(StandardMaterial {
            base_color_texture: Some(assets.textures.masonry.clone()),
            perceptual_roughness: 0.95,
            reflectance: 0.2,
            ..default()
        });
        let mut taken = Vec::new();
        for pyramid in self.pyramids {
            if pyramid.model {
                let pack = assets.packs.get(PACK);
                let piece = pack.piece(PYRAMID);
                let placed =
                    pyramid_placed(pyramid, foot(terrain, pyramid), piece.high - piece.low);
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, PYRAMID, &pack.material, placed, mirrored);
                taken.push((pyramid.center, 0.75 * pyramid.base));
                continue;
            }
            let mesh = pyramid_mesh(pyramid, foot(terrain, pyramid));
            world.spawn((
                Mesh3d(assets.meshes.add(mesh)),
                MeshMaterial3d(masonry.clone()),
            ));
            taken.push((pyramid.center, 0.75 * pyramid.base));
        }
        let (stone, plain) = self.meshes(track, terrain);
        if !stone.is_empty() {
            world.spawn((
                Mesh3d(assets.meshes.add(stone.build())),
                MeshMaterial3d(masonry),
            ));
        }
        let painted = assets.materials.add(StandardMaterial {
            perceptual_roughness: 0.75,
            reflectance: 0.3,
            ..default()
        });
        for mesh in [plain, self.village(track, terrain)] {
            if !mesh.is_empty() {
                world.spawn((
                    Mesh3d(assets.meshes.add(mesh.build())),
                    MeshMaterial3d(painted.clone()),
                ));
            }
        }
        let pack = assets.packs.get(PACK);
        for prop in self.props {
            let frame = placed(track, terrain, prop);
            if let Some(name) = prop.model.piece() {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, name, &pack.material, frame, mirrored);
            }
            let reach = reach(prop.model) * prop.scale;
            taken.push((frame.translation.xz(), reach + 1.5));
        }
        let plaster = (assets.materials.get(&pack.material).cloned()).unwrap_or_default();
        let plasters = PLASTERS.map(|tint| {
            assets.materials.add(StandardMaterial {
                base_color: tint,
                ..plaster.clone()
            })
        });
        for row in self.houses {
            for (frame, seed) in houses(track, terrain, row) {
                let tint = (random01(seed * 11 + 12) * PLASTERS.len() as f32) as usize;
                let plaster = &plasters[tint.min(PLASTERS.len() - 1)];
                spawn_model(world, pack, HOUSE, plaster, frame, &mut assets.mirrored);
                taken.push((frame.translation.xz(), 5.5));
            }
        }
        for row in self.stalls {
            for (k, frame) in stalls(track, terrain, row).into_iter().enumerate() {
                let name = STALLS[k % STALLS.len()];
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, name, &pack.material, frame, mirrored);
                taken.push((frame.translation.xz(), 2.8));
            }
        }
        for row in self.sphinxes {
            for frame in rams(track, terrain, row) {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, RAM, &pack.material, frame, mirrored);
                taken.push((frame.translation.xz(), 3.0));
            }
        }
        for row in self.palms {
            for (frame, name) in palms(track, terrain, row) {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, name, &pack.material, frame, mirrored);
                taken.push((frame.translation.xz(), 3.0));
            }
        }
        for row in self.houses {
            for frame in jars(track, terrain, row) {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, JARS, &pack.material, frame, mirrored);
                taken.push((frame.translation.xz(), 1.5));
            }
        }
        for row in self.acacias {
            for frame in acacias(track, terrain, row) {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, ACACIA, &pack.material, frame, mirrored);
                taken.push((frame.translation.xz(), 3.0));
            }
        }
        for row in self.columns {
            for frame in colonnades(track, terrain, row) {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, COLONNADE, &pack.material, frame, mirrored);
                for along in [-6.0, 0.0, 6.0] {
                    let at = frame.transform_point(Vec3::X * along);
                    taken.push((at.xz(), 4.0));
                }
            }
        }
        for row in self.blocks {
            for frame in stones(track, terrain, row) {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, BLOCKS, &pack.material, frame, mirrored);
                taken.push((frame.translation.xz(), 2.5));
            }
        }
        for row in self.fallen {
            for frame in fallen(track, terrain, row) {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, FALLEN, &pack.material, frame, mirrored);
                taken.push((frame.translation.xz(), 5.0));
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

    /// Every circuit with this theme, with its track and its ground.
    fn each(check: impl Fn(&Giza, &Track, &Terrain)) {
        let mut some = false;
        for circuit in CIRCUITS.iter() {
            let Some(theme) = circuit.scenery.themes.get::<Giza>() else {
                continue;
            };
            some = true;
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            check(theme, &track, &terrain);
        }
        assert!(some, "a circuit has it");
    }

    fn points(mesh: MeshBuilder) -> Vec<Vec3> {
        of(&mesh.build())
    }

    fn of(mesh: &Mesh) -> Vec<Vec3> {
        (mesh.attribute(Mesh::ATTRIBUTE_POSITION))
            .and_then(|all| all.as_float3())
            .expect("it has points")
            .iter()
            .map(|&p| Vec3::from(p))
            .collect()
    }

    #[test]
    fn nothing_of_egypt_stands_in_the_bikes_way() {
        each(|theme, track, terrain| {
            let (stone, plain) = theme.meshes(track, terrain);
            let village = theme.village(track, terrain);
            for p in [stone, plain, village].into_iter().flat_map(points) {
                let nearest = track.nearest(p.xz());
                let up = p.y - track.height_beside(&nearest);
                let clear = nearest.distance > track.wall_at(nearest.index) + 0.3;
                assert!(clear || !(-1.0..=6.8).contains(&up), "{p}, {up} m up");
            }
        });
    }

    /// The points of a piece of the pack.
    fn piece(name: &str) -> Vec<Vec3> {
        crate::game::register();
        let path = format!("models/{PACK}/props.bin");
        let pack = read(motorust_engine::content::file(&path));
        let piece = pack.meshes.into_iter().find(|piece| piece.name == name);
        of(&piece
            .unwrap_or_else(|| panic!("no {name} in the pack"))
            .mesh)
    }

    #[test]
    fn its_models_stand_on_the_ground_clear_of_the_track_and_the_sphinx_faces_the_riders() {
        each(|theme, track, terrain| {
            let models = || {
                theme
                    .props
                    .iter()
                    .filter(|prop| prop.model.piece().is_some())
            };
            assert!(models().any(|prop| prop.model == GizaModel::Sphinx));
            for prop in models() {
                let points = piece(prop.model.piece().unwrap());
                let low = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                assert!(low.abs() < 0.01, "{low}");
                let frame = placed(track, terrain, prop);
                for p in points.iter().map(|&p| frame.transform_point(p)) {
                    let nearest = track.nearest(p.xz());
                    let past = nearest.distance - track.wall_at(nearest.index);
                    if prop.model == GizaModel::Gate {
                        // The track goes through it: under its lintel, high
                        // over the camera, and between its towers.
                        let up = p.y - track.height_beside(&nearest);
                        assert!(past > 1.0 || up > 12.0, "{past} m past, {up} m up");
                        if p.y < frame.translation.y + 0.1 {
                            let buried = terrain.height(p.xz()) - p.y;
                            assert!(buried > PLINTH.0.y + 0.3, "{buried} m at {p}");
                            assert!(buried < 1.5, "{buried} m at {p}");
                        }
                        continue;
                    }
                    let least = if prop.model == GizaModel::Sphinx {
                        3.0
                    } else {
                        1.0
                    };
                    assert!(past > least, "{past} m past the tape at {p}");
                    if prop.model == GizaModel::Felucca {
                        // Afloat, with water under it.
                        let deep = terrain.water_level(p.xz()) - terrain.height(p.xz());
                        assert!(deep > 1.0, "{deep} m of water at {p}");
                    } else if p.y < frame.translation.y + 0.1 {
                        let buried = terrain.height(p.xz()) - p.y;
                        assert!((-0.1..1.5).contains(&buried), "{buried} m at {p}");
                    }
                    let out = p.xz().distance(frame.translation.xz());
                    assert!(out < reach(prop.model) * prop.scale, "{out}");
                }
                if prop.model == GizaModel::Shaduf {
                    // On the bank, its bucket over the water.
                    let bucket = frame.transform_point(Vec3::X * 2.2).xz();
                    let deep = terrain.water_level(bucket) - terrain.height(bucket);
                    assert!(deep > 0.0, "{deep} m of water at {bucket}");
                }
                if prop.model == GizaModel::Sphinx {
                    // Down the avenue, from the middle of it.
                    let riders = track.offset_point(track.index_at(150.0), 0.0);
                    let looks = (frame.rotation * Vec3::Z).xz();
                    let to = (riders - frame.translation.xz()).normalize();
                    assert!(looks.dot(to) > 0.95, "{looks} to {to}");
                }
            }
        });
    }

    /// The ridden lap's longest flights rise some 3 m, and the camera flies 3 m
    /// over the bike.
    #[test]
    fn the_blocks_lie_on_the_ground_clear_of_the_track() {
        let blocks = piece(BLOCKS);
        each(|theme, track, terrain| {
            let all: Vec<_> = (theme.blocks.iter())
                .flat_map(|row| stones(track, terrain, row))
                .collect();
            assert!(all.len() > 40, "{}", all.len());
            for (k, frame) in all.iter().enumerate() {
                for p in blocks.iter().map(|&p| frame.transform_point(p)) {
                    let nearest = track.nearest(p.xz());
                    let past = nearest.distance - track.wall_at(nearest.index);
                    assert!(past > 1.0, "{past} m past the tape at {p}");
                    if p.y < frame.translation.y + 0.05 {
                        let buried = terrain.height(p.xz()) - p.y;
                        assert!((-0.1..1.5).contains(&buried), "{buried} m at {p}");
                    }
                }
                for other in &all[k + 1..] {
                    assert!((frame.translation - other.translation).xz().length() > 5.0);
                }
            }
        });
    }

    #[test]
    fn the_fallen_columns_lie_in_the_sand_clear_of_the_track_and_of_the_other_stones() {
        let (column, colonnade, blocks) = (piece(FALLEN), piece(COLONNADE), piece(BLOCKS));
        // What is of its shaft alone, away from its capital.
        let wide = |p: &Vec3| Vec2::new(p.x, p.y - FALLEN_HIGH / 2.0).length();
        let shaft: Vec<Vec3> = (column.iter().copied())
            .filter(|p| wide(p) < 0.7 * FALLEN_HIGH / 2.0)
            .collect();
        assert!(shaft.len() > 100 && shaft.len() < column.len());
        each(|theme, track, terrain| {
            let all: Vec<_> = (theme.fallen.iter())
                .flat_map(|row| fallen(track, terrain, row))
                .collect();
            assert!(all.len() > 8, "{}", all.len());
            let stood = (theme.columns.iter())
                .flat_map(|row| colonnades(track, terrain, row))
                .flat_map(|frame| (colonnade.iter()).map(move |&p| frame.transform_point(p).xz()));
            let stones = (theme.blocks.iter())
                .flat_map(|row| stones(track, terrain, row))
                .flat_map(|frame| blocks.iter().map(move |&p| frame.transform_point(p).xz()));
            let others: Vec<Vec2> = stood.chain(stones).collect();
            for (k, frame) in all.iter().enumerate() {
                let lies = |p: &Vec3| frame.transform_point(*p);
                for p in column.iter().map(lies) {
                    let nearest = track.nearest(p.xz());
                    let past = nearest.distance - track.wall_at(nearest.index);
                    assert!(past > 1.5, "{past} m past the tape at {p}");
                }
                // Either end of its shaft is in the sand, and not all of it.
                for end in [1.0, -1.0] {
                    let over: Vec<f32> = (shaft.iter())
                        .filter(|p| p.z * end > 0.8)
                        .map(lies)
                        .map(|p| p.y - terrain.height(p.xz()))
                        .collect();
                    let low = over.iter().copied().fold(f32::MAX, f32::min);
                    let high = over.iter().copied().fold(f32::MIN, f32::max);
                    assert!(
                        (-1.3..0.0).contains(&low),
                        "{low} m at {}",
                        frame.translation
                    );
                    assert!(high > 1.0, "{high} m at {}", frame.translation);
                }
                let near = (others.iter())
                    .flat_map(|other| column.iter().map(|p| lies(p).xz().distance(*other)))
                    .fold(f32::MAX, f32::min);
                assert!(
                    near > 0.8,
                    "{near} m from other stones at {}",
                    frame.translation
                );
                for other in &all[k + 1..] {
                    assert!((frame.translation - other.translation).xz().length() > 9.0);
                }
            }
        });
    }

    #[test]
    fn the_acacias_stand_alone_on_dry_sand_clear_of_the_track() {
        let acacia = piece(ACACIA);
        each(|theme, track, terrain| {
            let all: Vec<_> = (theme.acacias.iter())
                .flat_map(|row| acacias(track, terrain, row))
                .collect();
            assert!(all.len() > 15, "{}", all.len());
            // What else stands there, and how much ground it takes.
            let props = (theme.props.iter()).map(|prop| {
                let at = placed(track, terrain, prop).translation.xz();
                (at, reach(prop.model) * prop.scale)
            });
            let rows = [
                (theme.fallen, 5.0),
                (theme.blocks, 2.0),
                (theme.columns, 10.0),
                (theme.houses, 5.0),
                (theme.palms, 3.0),
            ];
            let rows = rows.into_iter().flat_map(|(rows, reach)| {
                (rows.iter().flat_map(|row| row_points(track, row)))
                    .map(move |(_, point)| (point, reach))
            });
            let others: Vec<(Vec2, f32)> = props.chain(rows).collect();
            for (k, frame) in all.iter().enumerate() {
                let at = frame.translation.xz();
                assert!(
                    terrain.height(at) > terrain.water_level(at) + 1.0,
                    "wet at {at}"
                );
                for p in acacia.iter().map(|&p| frame.transform_point(p)) {
                    let nearest = track.nearest(p.xz());
                    let past = nearest.distance - track.wall_at(nearest.index);
                    assert!(past > 4.0, "{past} m past the tape at {p}");
                }
                for (other, reach) in &others {
                    let apart = at.distance(*other) - reach;
                    assert!(apart > 3.0, "{apart} m from what is at {other}, at {at}");
                }
                for other in &all[k + 1..] {
                    assert!(at.distance(other.translation.xz()) > 14.0, "two at {at}");
                }
            }
        });
    }

    #[test]
    fn no_cloth_hangs_over_a_jump() {
        each(|theme, track, _| {
            assert!(!theme.shades.is_empty());
            for (index, _) in theme.shades.iter().flat_map(|row| row_points(track, row)) {
                assert_eq!(
                    track.jump_beside(&track.nearest(track.pose_at(index).0)),
                    0.0
                );
            }
        });
    }

    #[test]
    fn the_village_s_houses_stalls_and_palms_stand_apart_on_the_ground_clear_of_the_track() {
        let house = piece(HOUSE);
        let (palm, doum, jar) = (piece(PALM), piece(DOUM), piece(JARS));
        let stall = STALLS.map(piece);
        each(|theme, track, terrain| {
            let clear = |points: &[Vec3], frame: &Transform, past: f32| {
                for p in points.iter().map(|&p| frame.transform_point(p)) {
                    let nearest = track.nearest(p.xz());
                    let out = nearest.distance - track.wall_at(nearest.index);
                    let up = p.y - track.height_beside(&nearest);
                    assert!(out > past || up > 6.8, "{out} m past the tape at {p}");
                    if p.y < frame.translation.y + 0.1 {
                        let buried = terrain.height(p.xz()) - p.y;
                        assert!((-0.2..1.5).contains(&buried), "{buried} m at {p}");
                    }
                }
            };
            let rows = || theme.houses.iter().map(|row| houses(track, terrain, row));
            let all: Vec<_> = rows().flatten().collect();
            assert!(all.len() > 20, "{}", all.len());
            for (k, (frame, _)) in all.iter().enumerate() {
                clear(&house, frame, 2.0);
                for (other, _) in &all[k + 1..] {
                    let apart = frame.translation.xz().distance(other.translation.xz());
                    assert!(apart > 8.0, "{apart} m apart at {}", frame.translation);
                }
            }
            for row in theme.stalls {
                for (k, frame) in stalls(track, terrain, row).iter().enumerate() {
                    clear(&stall[k % STALLS.len()], frame, 0.5);
                    for (house, _) in &all {
                        let apart = frame.translation.xz().distance(house.translation.xz());
                        assert!(
                            apart > 4.2,
                            "{apart} m from a house at {}",
                            frame.translation
                        );
                    }
                }
            }
            let beside: Vec<_> = (theme.houses.iter())
                .flat_map(|row| jars(track, terrain, row))
                .collect();
            assert!(beside.len() > 8, "{}", beside.len());
            for frame in &beside {
                clear(&jar, frame, 1.0);
                for p in jar.iter().map(|&p| frame.transform_point(p)) {
                    for (house, _) in &all {
                        // (7.2 m wide and 5.8 deep.)
                        let p = house.compute_affine().inverse().transform_point3(p).abs();
                        assert!(
                            p.x > 3.5 || p.z > 2.8,
                            "in a house at {}",
                            frame.translation
                        );
                    }
                }
            }
            let camels = || (theme.props.iter()).filter(|prop| prop.model == GizaModel::Camel);
            assert!(camels().count() > 5);
            for camel in camels() {
                let at = placed(track, terrain, camel).translation.xz();
                for (house, _) in &all {
                    let apart = at.distance(house.translation.xz());
                    assert!(apart > 6.0, "a camel {apart} m from a house at {at}");
                }
            }
            let palms: Vec<_> = (theme.palms.iter())
                .flat_map(|row| palms(track, terrain, row))
                .collect();
            assert!(palms.len() > 40, "{}", palms.len());
            assert!(palms.iter().filter(|(_, name)| *name == DOUM).count() > 10);
            for (frame, name) in &palms {
                clear(if *name == DOUM { &doum } else { &palm }, frame, 0.5);
                for (house, _) in &all {
                    let apart = frame.translation.xz().distance(house.translation.xz());
                    assert!(
                        apart > 5.0,
                        "{apart} m from a house at {}",
                        frame.translation
                    );
                }
            }
        });
    }

    #[test]
    fn a_pyramid_stands_on_its_ground_clear_of_the_track_as_high_as_it_is() {
        let model = piece(PYRAMID);
        let bounds = |points: &[Vec3]| {
            let low = points.iter().copied().reduce(Vec3::min).unwrap();
            (low, points.iter().copied().reduce(Vec3::max).unwrap())
        };
        each(|theme, track, terrain| {
            assert!(!theme.pyramids.is_empty());
            for pyramid in theme.pyramids {
                let ground = foot(terrain, pyramid);
                let all = if pyramid.model {
                    let (low, high) = bounds(&model);
                    let frame = pyramid_placed(pyramid, ground, high - low);
                    model.iter().map(|&p| frame.transform_point(p)).collect()
                } else {
                    of(&pyramid_mesh(pyramid, ground))
                };
                let top = all.iter().map(|p| p.y).fold(f32::MIN, f32::max) - ground;
                assert!(
                    (0.9 * pyramid.height..=pyramid.height).contains(&top),
                    "{top}"
                );
                for corner in all.iter().filter(|p| p.y < ground) {
                    let here = terrain.height(corner.xz());
                    assert!(corner.y < here, "off the ground at {corner}");
                    assert!(
                        here - ground < 7.0,
                        "buried {} m at {corner}",
                        here - ground
                    );
                    let nearest = track.nearest(corner.xz());
                    assert!(nearest.distance > 30.0, "{corner}");
                }
            }
        });
    }

    #[test]
    fn the_small_sphinxes_lie_between_the_colonnades_and_the_track_and_face_it() {
        let (ram, colonnade) = (piece(RAM), piece(COLONNADE));
        each(|theme, track, terrain| {
            let all: Vec<_> = (theme.sphinxes.iter())
                .flat_map(|row| rams(track, terrain, row))
                .collect();
            assert!(all.len() > 40, "{}", all.len());
            let stones: Vec<Vec2> = (theme.columns.iter())
                .flat_map(|row| colonnades(track, terrain, row))
                .flat_map(|frame| {
                    colonnade
                        .iter()
                        .map(move |&p| frame.transform_point(p).xz())
                })
                .collect();
            for (k, frame) in all.iter().enumerate() {
                let at = frame.translation.xz();
                let nearest = track.nearest(at);
                let to = (track.offset_point(nearest.index, 0.0) - at).normalize();
                assert!((frame.rotation * Vec3::Z).xz().dot(to) > 0.96);
                for p in ram.iter().map(|&p| frame.transform_point(p)) {
                    let nearest = track.nearest(p.xz());
                    let past = nearest.distance - track.wall_at(nearest.index);
                    assert!(past > 1.0, "{past} m past the tape at {p}");
                    if p.y < frame.translation.y + 0.05 {
                        let buried = terrain.height(p.xz()) - p.y;
                        assert!((-0.05..0.8).contains(&buried), "{buried} m at {p}");
                    }
                }
                let near = stones
                    .iter()
                    .map(|p| p.distance(at))
                    .fold(f32::MAX, f32::min);
                assert!(near > 1.8, "{near} m from the columns at {at}");
                for other in &all[k + 1..] {
                    assert!(at.distance(other.translation.xz()) > 4.0);
                }
            }
        });
    }

    #[test]
    fn the_colonnades_stand_on_the_ground_apart_and_clear_of_the_track() {
        let colonnade = piece(COLONNADE);
        each(|theme, track, terrain| {
            let all: Vec<_> = (theme.columns.iter())
                .flat_map(|row| colonnades(track, terrain, row))
                .collect();
            assert!(all.len() > 20, "{}", all.len());
            for (k, frame) in all.iter().enumerate() {
                for p in colonnade.iter().map(|&p| frame.transform_point(p)) {
                    let nearest = track.nearest(p.xz());
                    let past = nearest.distance - track.wall_at(nearest.index);
                    assert!(past > 2.0, "{past} m past the tape at {p}");
                    if p.y < frame.translation.y + 0.1 {
                        let buried = terrain.height(p.xz()) - p.y;
                        assert!((-0.1..1.8).contains(&buried), "{buried} m at {p}");
                    }
                }
                for other in &all[k + 1..] {
                    let apart = frame.translation.distance(other.translation);
                    assert!(apart > 8.0, "{apart} m apart at {}", frame.translation);
                }
            }
        });
    }
}
