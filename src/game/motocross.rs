//! What stands by a motocross track ([`Motocross`]): its arch and its
//! finish tower, the start gate, the paddock (tents, vans, motorhomes, a
//! food truck, toilets, light towers), the bleachers and the announcer's
//! tower, the marshals' stands at the jumps, the machines that keep the
//! track and their heaps of earth, and, in rows along it, the bales of hay,
//! the stacks of tyres and the barriers.
//!
//! Round the outside of its bends, boards of made-up sponsors, and over it
//! inflatable arches with a name on them: built here ([`boards`], [`Arch`]).
//! And the people who watch, on the bleachers and behind the tape
//! ([`people`]).
//!
//! The rest are Meshy's models, in the pack `motocross` ([`PACK`], prepared by
//! `tools/import_motocross.py`, see `docs/motocross-props.md`). The track
//! itself, its jumps and its tape are the engine's.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"motocross": (...)`.

use bevy::prelude::*;

use crate::game::giza::Giza;
use crate::game::mine::spawn_piece;
use crate::game::people::{self, Benches, Crowd, Dress};
use motorust_engine::geometry::{forward, random01};
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::lettering::sign_image;
use motorust_engine::world::prop_pack::{facing, spot};
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Prop, Row, Scenery, Side, Span, Spot};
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
    /// Stretches with sponsors' boards, just past where the bikes go: the
    /// circuit's `walls` say `Bare` there, or `Bank`, behind them.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub boards: &'static [Boards],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub arches: &'static [Arch],
    /// People on their feet along it; the bleachers have theirs.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub crowds: &'static [Crowd],
    /// What they all wear.
    #[serde(default)]
    pub dress: Dress,
}

/// The benches of the bleachers, from the lowest: how high each is and how
/// far to the front of their middle (m), as the model has them.
const BENCHES: Benches = Benches {
    rows: &[
        (0.88, 1.36),
        (1.26, 0.68),
        (1.67, 0.0),
        (2.1, -0.68),
        (2.58, -1.28),
    ],
    half: 3.05,
};

/// Sponsors' boards on one side of a stretch of the track.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boards {
    pub span: Span,
    pub side: Side,
}

/// An inflatable arch over the track, `text` across its top on both sides.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arch {
    pub along: f32,
    pub text: String,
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

/// The made-up sponsors on the boards, each with its letters' colour and its
/// board's (sRGB): none is, nor looks like, a real one.
pub(crate) const SPONSORS: [(&str, Color, Color); 5] = [
    (
        "MOTORUST",
        Color::srgb(0.93, 0.92, 0.88),
        Color::srgb(0.62, 0.13, 0.09),
    ),
    (
        "TERRAL",
        Color::srgb(0.12, 0.2, 0.42),
        Color::srgb(0.9, 0.89, 0.85),
    ),
    (
        "A FONDO!",
        Color::srgb(0.1, 0.1, 0.11),
        Color::srgb(0.86, 0.62, 0.12),
    ),
    (
        "LODO 88",
        Color::srgb(0.93, 0.92, 0.88),
        Color::srgb(0.12, 0.27, 0.55),
    ),
    (
        "VALLE MX",
        Color::srgb(0.6, 0.13, 0.09),
        Color::srgb(0.9, 0.89, 0.85),
    ),
];
/// A board: how long, how high and how thick it is, how far past the bikes'
/// wall its face stands and how far it goes into the ground (m).
const BOARD: Vec3 = Vec3::new(3.6, 0.9, 0.2);
const BOARD_OUT: f32 = 0.08;
const BOARD_SUNK: f32 = 0.15;

/// Where the boards of `run` stand: the feet of each one's face, from its
/// start to its end along the track, and which way is out. None beside a
/// jump.
fn boards(track: &Track, run: &Boards) -> Vec<(Vec3, Vec3, Vec3)> {
    let count = (run.span.length(track.lap_length()) / BOARD.x).round() as usize;
    let foot = |k: usize| {
        let index = track.index_at(run.span.from + k as f32 * BOARD.x);
        let lateral = run.side.sign() * (track.wall_at(index) + BOARD_OUT);
        (index, track.surface_point(index, lateral))
    };
    (0..count)
        .map(|k| (foot(k), foot(k + 1)))
        .filter(|((from, _), (to, _))| track.jump_at(*from).max(track.jump_at(*to)) < BESIDE_A_JUMP)
        .map(|((index, a), (_, b))| {
            let middle = track.surface_point(index, 0.0);
            let across = (b - a).cross(Vec3::Y).normalize_or_zero();
            (a, b, across * across.dot(a - middle).signum())
        })
        .collect()
}

/// The faces of the boards of every run, sponsor by sponsor, and the rest of
/// all of them.
fn board_meshes(track: &Track, runs: &[Boards]) -> ([MeshBuilder; 5], MeshBuilder) {
    let mut faces: [MeshBuilder; 5] = Default::default();
    let mut bodies = MeshBuilder::default();
    for (r, run) in runs.iter().enumerate() {
        for (k, (a, b, out)) in boards(track, run).into_iter().enumerate() {
            // Two of each together, as they are put up.
            let sponsor = (k / 2 + r) % SPONSORS.len();
            let paper = SPONSORS[sponsor].2;
            let (low, high) = (Vec3::Y * -BOARD_SUNK, Vec3::Y * BOARD.y);
            // Read from the track: ahead is to the right on its left side.
            let (start, end) = match run.side {
                Side::Left => (0.0, 1.0),
                Side::Right => (1.0, 0.0),
            };
            faces[sponsor].quad(
                [
                    (a, Vec2::new(start, 1.0)),
                    (b, Vec2::new(end, 1.0)),
                    (b + high, Vec2::new(end, 0.0)),
                    (a + high, Vec2::new(start, 0.0)),
                ],
                -out,
                Color::WHITE,
            );
            let back = out * BOARD.z;
            let mut plain = |corners: [Vec3; 4], facing: Vec3| {
                bodies.quad(corners.map(|p| (p, Vec2::ZERO)), facing, paper);
            };
            plain([a + low, b + low, b, a], -out);
            plain(
                [a + high, b + high, b + high + back, a + high + back],
                Vec3::Y,
            );
            plain(
                [
                    a + low + back,
                    b + low + back,
                    b + high + back,
                    a + high + back,
                ],
                out,
            );
            for (p, facing) in [(a, a - b), (b, b - a)] {
                plain([p + low, p + low + back, p + high + back, p + high], facing);
            }
        }
    }
    (faces, bodies)
}

/// An inflatable arch: how far from the middle of the track the middle of
/// each of its legs stands, how high the middle of its top, how thick it is
/// (m, half of it), and how much thinner at the seams between its
/// chambers, of which it has these many, in two colours.
const ARCH_HALF: f32 = 7.75;
const ARCH_HIGH: f32 = 7.4;
const ARCH_THICK: f32 = 0.85;
const ARCH_SEAM: f32 = 0.1;
const ARCH_CHAMBERS: usize = 13;
const ARCH_COLOURS: [Color; 2] = [Color::srgb(0.78, 0.33, 0.08), Color::srgb(0.9, 0.89, 0.85)];
/// Its lettering: how much of the arch it takes (rad, from the ground on
/// the left to that on the right), and how far round the tube either side
/// of its face (rad).
const ARCH_TEXT: (f32, f32) = (0.98, std::f32::consts::PI - 0.98);
const ARCH_TEXT_ROUND: f32 = 0.72;

/// A piece of a surface with its normals smooth: `at` says each of its
/// points and which way it faces there, both of its coordinates from 0 to 1.
fn patch(
    mesh: &mut MeshBuilder,
    (across, along): (usize, usize),
    color: Color,
    at: impl Fn(f32, f32) -> (Vec3, Vec3),
) {
    let corner = |i: usize, j: usize| {
        let uv = Vec2::new(i as f32 / across as f32, j as f32 / along as f32);
        let (point, normal) = at(uv.x, uv.y);
        (point, normal, uv)
    };
    for i in 0..across {
        for j in 0..along {
            let corners = [
                corner(i, j),
                corner(i + 1, j),
                corner(i + 1, j + 1),
                corner(i, j + 1),
            ];
            mesh.smooth_quad(corners, color);
        }
    }
}

/// The point of the arch `t` round it (rad, from the left foot) and `v`
/// round its tube (0 outwards, a quarter turn back towards those who come),
/// `thick` from its middle, and which way it faces: x to the right, y up,
/// z back.
fn arch_point(t: f32, v: f32, thick: f32) -> (Vec3, Vec3) {
    let middle = Vec3::new(-ARCH_HALF * t.cos(), ARCH_HIGH * t.sin(), 0.0);
    let out = Vec3::new(-t.cos() / ARCH_HALF, t.sin() / ARCH_HIGH, 0.0).normalize();
    let facing = out * v.cos() + Vec3::Z * v.sin();
    (middle + facing * thick, facing)
}

/// The arch's tube, chamber by chamber, and its lettering's two faces.
fn arch_meshes() -> (Mesh, Mesh) {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    // (Its feet a little into the ground.)
    let (from, to) = (-0.07, PI + 0.07);
    let chamber = (to - from) / ARCH_CHAMBERS as f32;
    let thick = |t: f32| {
        let seam = ((t - from) / chamber * PI).sin().abs();
        ARCH_THICK - ARCH_SEAM * (1.0 - seam.sqrt())
    };
    let mut tube = MeshBuilder::default();
    for k in 0..ARCH_CHAMBERS {
        patch(&mut tube, (6, 18), ARCH_COLOURS[k % 2], |u, v| {
            let t = from + (k as f32 + u) * chamber;
            arch_point(t, v * TAU, thick(t))
        });
    }
    let mut text = MeshBuilder::default();
    for face in [1.0, -1.0] {
        patch(&mut text, (24, 6), Color::WHITE, |u, v| {
            // From left to right for whoever looks at it.
            let share = if face > 0.0 { u } else { 1.0 - u };
            let t = ARCH_TEXT.0 + share * (ARCH_TEXT.1 - ARCH_TEXT.0);
            let round = face * (FRAC_PI_2 + ARCH_TEXT_ROUND * (2.0 * v - 1.0));
            arch_point(t, round, ARCH_THICK + 0.02)
        });
    }
    (tube.build(), text.build())
}

/// Where an arch stands: over the track, on its ground.
fn arch_placed(track: &Track, arch: &Arch) -> Transform {
    let index = track.index_at(arch.along);
    let ahead = forward(track.pose_at(index).1);
    Transform::from_translation(track.surface_point(index, 0.0))
        .looking_to(Vec3::new(ahead.x, 0.0, ahead.y), Vec3::Y)
}

impl Motocross {
    fn spawn_boards(&self, world: &mut ChildSpawnerCommands, track: &Track, assets: &mut Assets3d) {
        if self.boards.is_empty() {
            return;
        }
        let printed = StandardMaterial {
            perceptual_roughness: 0.65,
            reflectance: 0.3,
            ..default()
        };
        let (faces, bodies) = board_meshes(track, self.boards);
        for (face, (name, ink, paper)) in faces.into_iter().zip(SPONSORS) {
            if face.is_empty() {
                continue;
            }
            let print = sign_image(name, ink, None, paper, None, BOARD.x / BOARD.y);
            let material = StandardMaterial {
                base_color_texture: Some(assets.images.add(print)),
                ..printed.clone()
            };
            world.spawn((
                Mesh3d(assets.meshes.add(face.build())),
                MeshMaterial3d(assets.materials.add(material)),
            ));
        }
        if !bodies.is_empty() {
            world.spawn((
                Mesh3d(assets.meshes.add(bodies.build())),
                MeshMaterial3d(assets.materials.add(printed)),
            ));
        }
    }

    /// The inflatable arches, and the ground their legs take.
    fn spawn_arches(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        if self.arches.is_empty() {
            return Vec::new();
        }
        let (tube, text) = arch_meshes();
        let (tube, text) = (assets.meshes.add(tube), assets.meshes.add(text));
        let cloth = StandardMaterial {
            perceptual_roughness: 0.55,
            reflectance: 0.35,
            ..default()
        };
        let plain = assets.materials.add(cloth.clone());
        let mut taken = Vec::new();
        for arch in self.arches {
            let (ink, paper) = (Color::srgb(0.12, 0.2, 0.42), ARCH_COLOURS[1]);
            let long = (ARCH_TEXT.1 - ARCH_TEXT.0) * (ARCH_HALF + ARCH_HIGH) / 2.0;
            let high = 2.0 * ARCH_TEXT_ROUND * ARCH_THICK;
            let print = sign_image(&arch.text, ink, None, paper, None, long / high);
            let printed = assets.materials.add(StandardMaterial {
                base_color_texture: Some(assets.images.add(print)),
                ..cloth.clone()
            });
            let placed = arch_placed(track, arch);
            world.spawn((Mesh3d(tube.clone()), MeshMaterial3d(plain.clone()), placed));
            world.spawn((Mesh3d(text.clone()), MeshMaterial3d(printed), placed));
            for side in [-1.0, 1.0] {
                let leg = placed.transform_point(Vec3::X * side * ARCH_HALF);
                taken.push((leg.xz(), ARCH_THICK + 1.0));
            }
        }
        taken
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

impl Motocross {
    /// The people: those on each of the bleachers, and those along the
    /// track by stretches, clear of what stands there (`reach_of` a model,
    /// from its middle).
    fn people(
        &self,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        reach_of: impl Fn(MxModel) -> f32,
    ) -> Vec<Vec<people::Place>> {
        let mut lots = Vec::new();
        let mut taken = Vec::new();
        for (k, prop) in self.props.iter().enumerate() {
            let reach = reach_of(prop.model) * prop.scale;
            let placed = placed(track, terrain, prop, reach);
            if prop.model == MxModel::Bleachers {
                lots.push(people::seated(&placed, &BENCHES, k as u32 + 1));
            }
            if !matches!(prop.spot, Spot::Over { .. }) {
                taken.push((placed.translation.xz(), reach));
            }
        }
        for row in self.rows {
            let reach = reach_of(row.model);
            let placed = row_placed(track, terrain, row, reach);
            taken.extend(placed.iter().map(|at| (at.translation.xz(), reach)));
        }
        if let Some(giza) = scenery.themes.get::<Giza>() {
            taken.extend(giza.standing(track, terrain));
        }
        for (k, crowd) in self.crowds.iter().enumerate() {
            lots.extend(people::stood(track, terrain, crowd, k as u32 + 1, &taken));
        }
        lots
    }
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
        scenery: &Scenery,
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
        self.spawn_boards(world, track, assets);
        taken.extend(self.spawn_arches(world, track, assets));
        let cloth = assets.materials.add(people::cloth());
        for lot in self.people(track, terrain, scenery, reach_of) {
            people::spawn(world, &lot, self.dress, &cloth, assets);
            // (No tree among them.)
            taken.extend((lot.iter().step_by(3)).map(|place| (place.frame.translation.xz(), 1.2)));
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;
    use crate::game::jungle::Jungle;
    use crate::game::supercross::Supercross;
    use motorust_engine::bike::model::imported::read;
    use motorust_engine::world::prop_pack::bounds;
    use motorust_engine::world::road::{bank, wall_style};
    use motorust_engine::world::scenery::WallStyle;
    use motorust_engine::world::terrain::SEA_LEVEL;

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
            // Nor in a bank of earth.
            let off_the_banks = |model: MxModel, placed: &Transform| {
                for corner in corners(&pieces, model, placed) {
                    let nearest = track.nearest(corner);
                    let side = match nearest.lateral > 0.0 {
                        true => Side::Left,
                        false => Side::Right,
                    };
                    let along = track.along(&nearest);
                    let style = wall_style(&circuit.scenery, track.lap_length(), along, side);
                    let past = track.wall_at(nearest.index) + bank::REACH;
                    assert!(
                        style != Some(WallStyle::Bank) || nearest.distance > past - 0.5,
                        "{}: {model:?} stands in the bank at {along}",
                        circuit.name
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
                    off_the_banks(prop.model, &placed);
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
                    off_the_banks(row.model, placed);
                }
            }
        }
        assert!(placed_some, "a circuit has it");
    }

    #[test]
    fn the_boards_stand_round_the_bends_just_past_the_bikes_where_no_tape_is() {
        let mut stood = 0;
        for circuit in CIRCUITS.iter() {
            let Some(theme) = circuit.scenery.themes.get::<Motocross>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let lap = track.lap_length();
            for run in theme.boards {
                let all = boards(&track, run);
                assert!(
                    !all.is_empty(),
                    "{}: none at {}",
                    circuit.name,
                    run.span.from
                );
                stood += all.len();
                for (a, b, out) in all {
                    let along = track.along(&track.nearest(a.lerp(b, 0.5).xz()));
                    let style = wall_style(&circuit.scenery, lap, along, run.side);
                    assert!(
                        matches!(style, Some(WallStyle::Bare | WallStyle::Bank)),
                        "{}: {style:?} with the boards at {along}",
                        circuit.name
                    );
                    // Its middle too, on the inside of a bend's chord.
                    let nearest = track.nearest(a.lerp(b, 0.5).xz());
                    let past = nearest.distance - track.wall_at(nearest.index);
                    assert!((-0.12..0.3).contains(&past), "{past} m past at {along}");
                    let further = track.nearest((a.lerp(b, 0.5) + out).xz());
                    assert!(further.distance > nearest.distance, "facing out at {along}");
                }
            }
            // And nowhere is left bare without them.
            for index in 0..track.sample_count() {
                let along = index as f32 * track.step_length();
                for side in [Side::Left, Side::Right] {
                    if wall_style(&circuit.scenery, lap, along, side) == Some(WallStyle::Bare) {
                        // (Or foam blocks, in a stadium.)
                        let blocks =
                            (circuit.scenery.themes.get::<Supercross>()).is_some_and(|stadium| {
                                (stadium.blocks.iter())
                                    .any(|run| run.side == side && run.span.contains(along, lap))
                            });
                        // (Or the stones of a city, in a forest.)
                        let stones = (circuit.scenery.themes.get::<Jungle>())
                            .is_some_and(|jungle| jungle.walls(along, lap));
                        assert!(
                            blocks
                                || stones
                                || (theme.boards.iter())
                                    .any(|run| run.side == side && run.span.contains(along, lap)),
                            "{}: nothing stands at {along}",
                            circuit.name
                        );
                    }
                }
            }
        }
        assert!(stood > 0, "a circuit has them");
    }

    #[test]
    fn an_inflatable_arch_stands_clear_of_the_bikes_on_no_jump() {
        let (tube, text) = arch_meshes();
        let points = |mesh: &Mesh| -> Vec<Vec3> {
            (mesh.attribute(Mesh::ATTRIBUTE_POSITION))
                .and_then(|all| all.as_float3())
                .expect("it has points")
                .iter()
                .map(|&p| Vec3::from(p))
                .collect()
        };
        let mut some = false;
        for circuit in CIRCUITS.iter() {
            let Some(theme) = circuit.scenery.themes.get::<Motocross>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            for arch in theme.arches {
                some = true;
                let index = track.index_at(arch.along);
                assert!(track.jump_at(index) < 0.01, "on no jump");
                let wall = track.wall_at(index);
                for p in points(&tube).into_iter().chain(points(&text)) {
                    // Nothing in a rider's way, on the ground or in the air.
                    assert!(p.x.abs() > wall || p.y > 2.6, "{p} over {}", arch.along);
                    assert!(p.x.abs() > 3.0 || p.y > 5.5, "{p} is low");
                }
            }
        }
        assert!(some, "a circuit has one");
        // Read from left to right from in front.
        let text = points(&text);
        assert!(text.iter().any(|p| p.z > 0.5) && text.iter().any(|p| p.z < -0.5));
    }

    #[test]
    fn people_watch_from_the_bleachers_and_behind_the_tape_clear_of_the_bikes() {
        let pieces = pieces();
        let mut watched = Vec::new();
        for circuit in CIRCUITS.iter() {
            let Some(theme) = circuit.scenery.themes.get::<Motocross>() else {
                continue;
            };
            if theme.crowds.is_empty() {
                continue;
            }
            let name = circuit.name;
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            let reach_of = |model| reach(&pieces, model);
            let lots = theme.people(&track, &terrain, &circuit.scenery, reach_of);
            let all: usize = lots.iter().map(Vec::len).sum();
            println!("{name}: {all} people in {} lots", lots.len());
            assert!((400..1600).contains(&all), "{name}: {all} people");
            for place in lots.iter().flatten() {
                let at = place.frame.translation.xz();
                let nearest = track.nearest(at);
                let edge = track.wall_at(nearest.index) + track.jump_beside(&nearest);
                assert!(nearest.distance > edge + 0.35, "{name}: one at {at}");
                // Not in a bank of earth, nor in the water.
                let side = match nearest.lateral > 0.0 {
                    true => Side::Left,
                    false => Side::Right,
                };
                let along = track.along(&nearest);
                let style = wall_style(&circuit.scenery, track.lap_length(), along, side);
                let past = track.wall_at(nearest.index) + bank::REACH;
                assert!(
                    style != Some(WallStyle::Bank) || nearest.distance > past,
                    "{name}: one in the bank at {along}"
                );
                assert!(
                    place.frame.translation.y > SEA_LEVEL + 0.25,
                    "{name}: one in the water at {along}"
                );
            }
            // Each stretch the circuit asks for has some.
            for (k, crowd) in theme.crowds.iter().enumerate() {
                let some = people::stood(&track, &terrain, crowd, k as u32 + 1, &[]);
                let some: usize = some.iter().map(Vec::len).sum();
                let long = crowd.span.length(track.lap_length());
                assert!(
                    some as f32 > 0.18 * long,
                    "{name}: {some} at {:?}",
                    crowd.span
                );
            }
            watched.push(name);
        }
        assert_eq!(watched.len(), 3, "{watched:?}");
    }

    #[test]
    fn the_benches_are_where_the_bleachers_have_them() {
        let (_, low, high) = pieces()
            .into_iter()
            .find(|(name, ..)| name == MxModel::Bleachers.name())
            .unwrap();
        assert!(BENCHES.half < high.x && -BENCHES.half > low.x);
        for pair in BENCHES.rows.windows(2) {
            let ((one, near), (other, far)) = (pair[0], pair[1]);
            assert!((0.3..0.55).contains(&(other - one)) && far < near);
        }
        let (last, back) = BENCHES.rows[BENCHES.rows.len() - 1];
        assert!(last < high.y && back > low.z);
    }
}
