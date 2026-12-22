//! What stands round Arenas de Giza's circuit ([`Giza`]): the pyramids,
//! course upon course of limestone; the temple's gate over the start, two
//! sloping towers with their flagpoles either side of a lintel; the avenue
//! of columns before it, some of them broken; obelisks, tombs, and blocks
//! left lying round the outside of the bends; and the village by the river,
//! the track its street: houses of mud brick, the market's stalls, and
//! cloths hung from side to side for their shade.
//!
//! Meshy's models of Egypt (`docs/egypt-props.md`) are in the pack `egypt`
//! (`tools/import_egypt.py`) as they are made: the great sphinx, the
//! village's houses, its market's stalls, the camels and the date palms so
//! far. The rest is built here, in code, until theirs are. The sand, its dunes and
//! the track are the engine's; what a motocross track has beside it, the
//! theme `motocross`'s ([`super::motocross`]).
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
/// And of what is not masonry: red granite, gilding, the faded paint of the
/// temple's bands, and its flagpoles.
const GRANITE: Color = Color::srgb(0.5, 0.29, 0.22);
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

/// The temple's gate (m): how far past the bikes' walls its towers begin,
/// how wide, deep and high each is, and how much each side slopes in.
const GATE_PAST: f32 = 1.1;
const TOWER: Vec3 = Vec3::new(13.0, 6.4, 19.0);
const BATTER: f32 = 1.5;
/// Its lintel: how high over the track its foot is, how high and deep it is.
const LINTEL: Vec3 = Vec3::new(9.6, 3.0, 4.6);

/// Egypt, round a motocross track.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Giza {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pyramids: &'static [Pyramid],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<GizaModel>],
    /// Rows of columns, a lintel over those that still stand side by side.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub columns: &'static [Row],
    /// The village: rows of mud-brick houses, most with their doors to the
    /// track; of market stalls; and of cloths hung over it, for
    /// their shade (a row's side and lateral say nothing of these).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub houses: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub stalls: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub shades: &'static [Row],
    /// Rows of date palms: none in the water.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub palms: &'static [Row],
    /// Rows of blocks of stone, lying about.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub blocks: &'static [Row],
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
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum GizaModel {
    /// The temple's gate, over the track.
    Gate,
    Obelisk,
    /// A flat-topped tomb with sloping sides.
    Mastaba,
    /// Models: the great sphinx, and a camel lying down.
    Sphinx,
    Camel,
}

impl GizaModel {
    /// Its piece's name in the pack, if it is a model.
    fn piece(self) -> Option<&'static str> {
        match self {
            GizaModel::Sphinx => Some("eg_sphinx"),
            GizaModel::Camel => Some("eg_camel"),
            GizaModel::Gate | GizaModel::Obelisk | GizaModel::Mastaba => None,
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

/// The temple's gate over a track whose walls stand `wall` metres from its
/// middle, in `frame` (x across, y up): what of it is masonry, and what is
/// painted.
fn gate(stone: &mut MeshBuilder, plain: &mut MeshBuilder, frame: &Transform, wall: f32) {
    let inner = wall + GATE_PAST;
    let deep = TOWER.y / 2.0;
    for side in [1.0, -1.0] {
        let span = |a: f32, b: f32| (side * a).min(side * b)..(side * a).max(side * b);
        let part = |mesh: &mut MeshBuilder,
                    x: std::ops::Range<f32>,
                    y: (f32, f32),
                    z: f32,
                    inset: f32,
                    color: Color| {
            block(
                mesh,
                frame,
                (Vec3::new(x.start, y.0, -z), Vec3::new(x.end, y.1, z)),
                Vec2::splat(inset),
                2.0,
                color,
            );
        };
        // The tower, its sides sloping in; a band of paint under its cornice,
        // which flares out over it.
        let outer = inner + TOWER.x;
        let tall = TOWER.z;
        part(
            stone,
            span(inner, outer),
            (-3.0, tall),
            deep,
            BATTER,
            SANDSTONE,
        );
        let (a, b, z) = (inner + BATTER, outer - BATTER, deep - BATTER);
        part(
            plain,
            span(a - 0.12, b + 0.12),
            (tall - 0.9, tall - 0.55),
            z + 0.12,
            0.0,
            PAINT_RED,
        );
        part(
            plain,
            span(a - 0.1, b + 0.1),
            (tall - 0.5, tall - 0.1),
            z + 0.1,
            0.0,
            PAINT_BLUE,
        );
        part(stone, span(a, b), (tall, tall + 1.3), z, -0.8, SANDSTONE);
        part(
            stone,
            span(a - 0.8, b + 0.8),
            (tall + 1.3, tall + 1.75),
            z + 0.8,
            0.0,
            SANDSTONE,
        );
        // The jamb the lintel rests on.
        part(
            stone,
            span(inner - 0.5, inner + 2.4),
            (-3.0, LINTEL.x),
            LINTEL.z / 2.0,
            0.0,
            SANDSTONE,
        );
        // Two flagpoles against each face of it, with their pennants.
        for face in [1.0, -1.0] {
            for share in [0.28, 0.72] {
                let x = side * (inner + share * TOWER.x);
                let at = |up: f32, out: f32| {
                    frame.transform_point(Vec3::new(x, up, face * (deep + 0.35 + out)))
                };
                plain.beam(at(-0.5, 0.0), at(tall + 6.0, 0.0), 0.34, 0.34, CEDAR);
                plain.beam(at(tall + 6.0, 0.0), at(tall + 6.7, 0.0), 0.2, 0.2, GOLD);
                let cloth = |up: f32, along: f32| {
                    frame.transform_point(Vec3::new(x + along, up, face * (deep + 0.35)))
                };
                let color = if share < 0.5 { PAINT_RED } else { PAINT_BLUE };
                for way in [1.0, -1.0] {
                    plain.triangle(
                        [
                            (cloth(tall + 5.8, 0.0), Vec2::ZERO),
                            (cloth(tall + 3.6, 0.0), Vec2::ZERO),
                            (cloth(tall + 4.9, 4.2), Vec2::ZERO),
                        ],
                        frame.rotation * Vec3::Z * way,
                        color,
                    );
                }
            }
        }
    }
    // The lintel, its cornice, and the gilded disc of the sun on it.
    let (foot, high, z) = (LINTEL.x, LINTEL.y, LINTEL.z / 2.0);
    let x = inner + 0.6;
    let across = |mesh: &mut MeshBuilder, y: (f32, f32), z: f32, inset: Vec2, color: Color| {
        block(
            mesh,
            frame,
            (Vec3::new(-x, y.0, -z), Vec3::new(x, y.1, z)),
            inset,
            2.0,
            color,
        );
    };
    across(stone, (foot, foot + high), z, Vec2::ZERO, SANDSTONE);
    across(
        plain,
        (foot + 0.1, foot + 0.35),
        z + 0.06,
        Vec2::ZERO,
        PAINT_BLUE,
    );
    across(
        plain,
        (foot + high - 0.3, foot + high - 0.05),
        z + 0.06,
        Vec2::ZERO,
        PAINT_RED,
    );
    across(
        stone,
        (foot + high, foot + high + 0.9),
        z,
        Vec2::new(0.0, -0.6),
        SANDSTONE,
    );
    across(
        stone,
        (foot + high + 0.9, foot + high + 1.2),
        z + 0.6,
        Vec2::ZERO,
        SANDSTONE,
    );
    for face in [1.0, -1.0] {
        let middle = Vec3::new(0.0, foot + high / 2.0, face * (z + 0.12));
        let rim = |k: usize| {
            let turn = k as f32 / 20.0 * TAU;
            middle + 0.95 * Vec3::new(turn.cos(), turn.sin(), 0.0)
        };
        for k in 0..20 {
            plain.triangle(
                [middle, rim(k), rim(k + 1)].map(|p| (frame.transform_point(p), Vec2::ZERO)),
                frame.rotation * Vec3::Z * face,
                GOLD,
            );
        }
        // Its wings, feather upon feather.
        for side in [1.0, -1.0] {
            for (k, color) in [PAINT_BLUE, PAINT_RED, GOLD].into_iter().enumerate() {
                let k = k as f32;
                let y = foot + high / 2.0 + 0.5 - 0.36 * k;
                let corner = |x: f32, y: f32| {
                    let p = Vec3::new(side * x, y, face * (z + 0.08));
                    (frame.transform_point(p), Vec2::ZERO)
                };
                plain.quad(
                    [
                        corner(1.0, y - 0.3),
                        corner(5.6 - 1.1 * k, y - 0.12),
                        corner(6.0 - 1.1 * k, y),
                        corner(1.0, y),
                    ],
                    frame.rotation * Vec3::Z * face,
                    color,
                );
            }
        }
    }
}

/// An obelisk of red granite, its tip gilded, `frame`'s ground at its foot.
fn obelisk(stone: &mut MeshBuilder, plain: &mut MeshBuilder, frame: &Transform) {
    let square =
        |half: f32, y: (f32, f32)| (Vec3::new(-half, y.0, -half), Vec3::new(half, y.1, half));
    block(
        stone,
        frame,
        square(2.1, (-SUNK, 1.0)),
        Vec2::ZERO,
        2.0,
        SANDSTONE,
    );
    block(
        stone,
        frame,
        square(1.7, (1.0, 1.8)),
        Vec2::ZERO,
        2.0,
        SANDSTONE,
    );
    block(
        plain,
        frame,
        square(1.2, (1.8, 18.6)),
        Vec2::splat(0.42),
        1.0,
        GRANITE,
    );
    block(
        plain,
        frame,
        square(0.8, (18.6, 20.6)),
        Vec2::splat(0.78),
        1.0,
        GOLD,
    );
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

/// A column's outline, from its foot to its open flower: how high and how
/// far from its middle (m).
const COLUMN: [(f32, f32); 11] = [
    (-SUNK, 1.4),
    (0.4, 1.4),
    (0.45, 1.08),
    (1.0, 1.14),
    (6.9, 0.9),
    (7.0, 1.02),
    (7.5, 1.02),
    (7.6, 0.9),
    (8.6, 1.12),
    (9.4, 1.62),
    (9.6, 1.66),
];
/// The block on top of it, and the lintel between two (m).
const ABACUS: (f32, f32) = (1.0, 10.1);
const ARCHITRAVE: (f32, f32) = (0.85, 11.3);
const COLUMN_SIDES: usize = 14;
/// How many of them are broken.
const BROKEN: f32 = 0.34;

/// How much of column `k` of a row is left: all of it, or up to so many
/// metres.
fn left_of(k: usize, seed: u32) -> Option<f32> {
    let roll = random01(seed + 97 * k as u32);
    (roll < BROKEN).then(|| 1.6 + 4.6 * roll / BROKEN)
}

/// A column in `frame`, whole or broken off `at` so many metres.
fn column(stone: &mut MeshBuilder, frame: &Transform, broken: Option<f32>) {
    let height = broken.unwrap_or(f32::MAX);
    let ring = |k: usize| k as f32 / COLUMN_SIDES as f32 * TAU;
    // Broken off aslant.
    let cut = |turn: f32| height + 0.55 * (turn + 0.7).cos();
    let mut outline: Vec<(f32, f32)> = COLUMN.to_vec();
    if broken.is_some() {
        outline.retain(|&(up, _)| up < height - 0.8);
        outline.push((height, 1.02));
    }
    for (k, pair) in outline.windows(2).enumerate() {
        let ((y0, r0), (y1, r1)) = (pair[0], pair[1]);
        let last = k + 2 == outline.len();
        let slope = (r0 - r1) / (y1 - y0).max(1e-3);
        for s in 0..COLUMN_SIDES {
            let point = |s: usize, up: bool| {
                let turn = ring(s);
                let (r, y) = if up { (r1, y1) } else { (r0, y0) };
                let y = if broken.is_some() && up && last {
                    cut(turn)
                } else {
                    y
                };
                let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                (
                    frame.transform_point(out * r + Vec3::Y * y),
                    frame.rotation * (out + Vec3::Y * slope).normalize(),
                    uv(turn, y, 1.6),
                )
            };
            // The bands under its flower, painted once.
            let color = match k {
                5 => Color::srgb(1.0, 0.78, 0.62),
                7 | 8 => Color::srgb(1.12, 1.06, 0.82),
                _ => SANDSTONE,
            };
            let corners = [
                point(s, false),
                point(s + 1, false),
                point(s + 1, true),
                point(s, true),
            ];
            stone.smooth_quad(corners, if broken.is_some() { SANDSTONE } else { color });
        }
    }
    if broken.is_some() {
        let middle = frame.transform_point(Vec3::Y * height);
        for s in 0..COLUMN_SIDES {
            let rim = |s: usize| {
                let turn = ring(s);
                let p = Vec3::new(1.02 * turn.cos(), cut(turn), 1.02 * turn.sin());
                (frame.transform_point(p), uv(p.x, p.z, 1.6))
            };
            stone.triangle(
                [(middle, Vec2::ZERO), rim(s), rim(s + 1)],
                Vec3::Y,
                LIMESTONE,
            );
        }
    } else {
        let (half, top) = ABACUS;
        block(
            stone,
            frame,
            (Vec3::new(-half, 9.6, -half), Vec3::new(half, top, half)),
            Vec2::ZERO,
            2.0,
            SANDSTONE,
        );
    }
}

/// Where the columns of `row` stand, facing along it, and what is left of
/// each.
fn columns(track: &Track, terrain: &Terrain, row: &Row) -> Vec<(Transform, Option<f32>)> {
    let seed = (row.span.from as u32) * 5 + (row.side.sign() > 0.0) as u32;
    row_points(track, row)
        .into_iter()
        .enumerate()
        .map(|(k, (index, point))| {
            let turned = Quat::from_rotation_y(track.pose_at(index).1);
            let at = Transform::from_xyz(point.x, terrain.height(point), point.y);
            (at.with_rotation(turned), left_of(k, seed))
        })
        .collect()
}

/// The blocks of `row`: lying this way and that, one now and then on two
/// others.
fn stones(track: &Track, terrain: &Terrain, row: &Row) -> Vec<(Transform, Vec3)> {
    let mut all = Vec::new();
    for (k, (index, point)) in row_points(track, row).into_iter().enumerate() {
        let random = |n: u32| random01(k as u32 * 53 + index as u32 * 7 + n);
        let size = Vec3::new(
            1.7 + 0.9 * random(1),
            1.1 + 0.5 * random(2),
            1.3 + 0.5 * random(3),
        );
        let turned = track.pose_at(index).1 + std::f32::consts::FRAC_PI_2 + 0.9 * (random(4) - 0.5);
        let ground = terrain.height(point) - 0.15;
        let at = |up: f32, turn: f32| {
            Transform::from_xyz(point.x, ground + up, point.y)
                .with_rotation(Quat::from_rotation_y(turned + turn))
        };
        all.push((at(0.0, 0.0), size));
        if random(5) < 0.4 {
            let upper = size * Vec3::new(0.8, 0.85, 0.85);
            all.push((at(size.y - 0.02, 0.8 * (random(6) - 0.5)), upper));
        }
    }
    all
}

/// The village's house and the market's stalls, one after another along a
/// row, and the date palm: their pieces in the pack.
const HOUSE: &str = "eg_mudbrick_house";
const STALLS: [&str; 3] = [
    "eg_market_stall",
    "eg_market_stall_blue",
    "eg_market_stall_ochre",
];
const PALM: &str = "date_palm";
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
const CLAY: Color = Color::srgb(0.6, 0.34, 0.22);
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

/// A round thing in `frame`, turned to `outline` (how high, how far out).
fn turned(mesh: &mut MeshBuilder, frame: &Transform, outline: &[(f32, f32)], color: Color) {
    const SIDES: usize = 9;
    for pair in outline.windows(2) {
        let ((y0, r0), (y1, r1)) = (pair[0], pair[1]);
        let normal = Vec2::new(y1 - y0, r0 - r1).normalize_or(Vec2::X);
        let point = |s: usize, r: f32, y: f32| {
            let turn = s as f32 / SIDES as f32 * TAU;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            (
                frame.transform_point(out * r + Vec3::Y * y),
                frame.rotation * (out * normal.x + Vec3::Y * normal.y),
                Vec2::ZERO,
            )
        };
        for s in 0..SIDES {
            let corners = [
                point(s, r0, y0),
                point(s + 1, r0, y0),
                point(s + 1, r1, y1),
                point(s, r1, y1),
            ];
            mesh.smooth_quad(corners, color);
        }
    }
}

/// A clay water jar, `size` metres high, at `at` in `frame`.
fn jar(plain: &mut MeshBuilder, frame: &Transform, at: Vec3, size: f32) {
    let outline = [
        (0.0, 0.14),
        (0.35, 0.36),
        (0.6, 0.34),
        (0.82, 0.15),
        (0.92, 0.14),
        (1.0, 0.2),
        (0.98, 0.0),
    ]
    .map(|(up, out)| (up * size, out * size));
    let place = *frame * Transform::from_translation(at);
    turned(plain, &place, &outline, CLAY);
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

/// The date palms of a row, turned and sized each its own way: none in the
/// water.
fn palms(track: &Track, terrain: &Terrain, row: &Row) -> Vec<Transform> {
    row_points(track, row)
        .into_iter()
        .enumerate()
        .filter(|(_, (_, point))| terrain.height(*point) >= terrain.water_level(*point) + 1.0)
        .map(|(k, (_, point))| {
            let random = |n: u32| random01(k as u32 * 8 + n + 73_000 + row.lateral as u32);
            Transform::from_xyz(point.x, terrain.height(point) - 0.25, point.y)
                .with_rotation(Quat::from_rotation_y(random(0) * TAU))
                .with_scale(Vec3::splat(0.62 + 0.38 * random(1)))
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
    world.spawn((piece.drawn(), MeshMaterial3d(material.clone()), placed));
    mirrored.extend(piece.surface.iter().map(|point| point.placed(&placed)));
}

/// Where `prop` stands: on its ground, or over the track.
fn placed(track: &Track, terrain: &Terrain, prop: &Prop<GizaModel>) -> Transform {
    let (position, turned) = spot(track, prop);
    let ground = match prop.spot {
        Spot::Over { along } => track.surface_point(track.index_at(along), 0.0).y,
        _ => terrain.height(position),
    };
    // A model's foot is not quite flat: a little of it is under the sand.
    let sunk = match prop.model {
        GizaModel::Sphinx => SUNK,
        GizaModel::Camel => 0.12,
        GizaModel::Gate | GizaModel::Obelisk | GizaModel::Mastaba => 0.0,
    };
    Transform::from_xyz(position.x, ground - sunk, position.y)
        .with_rotation(turned)
        .with_scale(Vec3::splat(prop.scale))
}

/// How much ground a prop takes round its middle (m).
fn reach(model: GizaModel) -> f32 {
    match model {
        GizaModel::Gate => 0.0,
        GizaModel::Obelisk => 3.5,
        GizaModel::Mastaba => 12.0,
        GizaModel::Sphinx => 21.0,
        GizaModel::Camel => 1.7,
    }
}

impl Giza {
    /// What of the village is built here: the jars by its doors and the
    /// cloths over its street.
    fn village(&self, track: &Track, terrain: &Terrain) -> MeshBuilder {
        let mut plain = MeshBuilder::default();
        for row in self.houses {
            for (frame, seed) in houses(track, terrain, row) {
                let random = |n: u32| random01(seed * 11 + n);
                // (Its door is right of its middle.)
                let some = if side_on(seed) { 0.0 } else { 4.0 * random(7) };
                for k in 0..some as u32 {
                    let at = Vec3::new(-0.3 - 0.62 * k as f32, 0.0, 3.0);
                    jar(&mut plain, &frame, at, 0.65 + 0.4 * random(8 + k));
                }
            }
        }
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
                    let wall = match prop.spot {
                        Spot::Over { along } => track.wall_at(track.index_at(along)),
                        _ => track.wall(),
                    };
                    gate(&mut stone, &mut plain, &frame, wall);
                }
                GizaModel::Obelisk => obelisk(&mut stone, &mut plain, &frame),
                GizaModel::Mastaba => mastaba(&mut stone, &mut plain, &frame),
                // (Models, spawned one by one.)
                GizaModel::Sphinx | GizaModel::Camel => {}
            }
        }
        for row in self.columns {
            let all = columns(track, terrain, row);
            for (frame, broken) in &all {
                column(&mut stone, frame, *broken);
            }
            for pair in all.windows(2) {
                let [(a, None), (b, None)] = pair else {
                    continue;
                };
                // (Not over a gap in the row.)
                if a.translation.distance(b.translation) < 1.5 * row.every {
                    let (half, top) = ARCHITRAVE;
                    let up = Vec3::Y * (ABACUS.1 + top) / 2.0;
                    stone.beam(
                        a.translation + up,
                        b.translation + up,
                        2.0 * half,
                        top - ABACUS.1,
                        SANDSTONE,
                    );
                }
            }
        }
        for row in self.blocks {
            for (frame, size) in stones(track, terrain, row) {
                let half = size / 2.0;
                block(
                    &mut stone,
                    &frame,
                    (
                        Vec3::new(-half.x, 0.0, -half.z),
                        Vec3::new(half.x, size.y, half.z),
                    ),
                    Vec2::splat(0.06),
                    4.0,
                    LIMESTONE,
                );
            }
        }
        (stone, plain)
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
        for row in self.palms {
            for frame in palms(track, terrain, row) {
                let mirrored = &mut assets.mirrored;
                spawn_model(world, pack, PALM, &pack.material, frame, mirrored);
                taken.push((frame.translation.xz(), 3.0));
            }
        }
        for row in self.columns {
            taken.extend(
                (columns(track, terrain, row).iter())
                    .map(|(frame, _)| (frame.translation.xz(), 3.0)),
            );
        }
        for row in self.blocks {
            taken.extend(
                (stones(track, terrain, row).iter())
                    .map(|(frame, _)| (frame.translation.xz(), 2.5)),
            );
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
                    let least = if prop.model == GizaModel::Sphinx {
                        3.0
                    } else {
                        1.0
                    };
                    assert!(past > least, "{past} m past the tape at {p}");
                    if p.y < frame.translation.y + 0.1 {
                        let buried = terrain.height(p.xz()) - p.y;
                        assert!((-0.1..1.5).contains(&buried), "{buried} m at {p}");
                    }
                    let out = p.xz().distance(frame.translation.xz());
                    assert!(out < reach(prop.model) * prop.scale, "{out}");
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
        let palm = piece(PALM);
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
            for frame in &palms {
                clear(&palm, frame, 0.5);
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
        each(|theme, track, terrain| {
            assert!(!theme.pyramids.is_empty());
            for pyramid in theme.pyramids {
                let ground = foot(terrain, pyramid);
                let all = of(&pyramid_mesh(pyramid, ground));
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
    fn of_each_row_of_columns_some_are_broken_and_some_whole() {
        each(|theme, track, terrain| {
            for row in theme.columns {
                let all = columns(track, terrain, row);
                let broken = all.iter().filter(|(_, left)| left.is_some()).count();
                assert!(
                    broken > 0 && broken < all.len(),
                    "{broken} of {}",
                    all.len()
                );
            }
        });
    }
}
