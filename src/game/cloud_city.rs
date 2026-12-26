//! What stands round Cloud City's circuit ([`CloudCity`]), the hover bikes'
//! over a sea of clouds at dawn: the white city on its terraces, with its
//! domes, its windmills and its winged statues, on colonnades one over
//! another; the pillars its roads through the air stand on; the cable cars
//! between its towers; the balloons, the airships and the gliders round it;
//! the masts of the storm; and the islands that float.
//!
//! Its models are Meshy's (`docs/cloud-city-props.md`), in the pack `clouds`
//! (`tools/import_clouds.py`). Made here, in code: the cables, the light of
//! the lamps and the fountains' water. The sea of clouds, the storm, the
//! rock and the sky are the engine's.
//!
//! What moves ([`CloudCityPlugin`]): the windmills' sails, all that flies,
//! and the cable cars, along their cables ([`Moving`]).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"cloud_city": (...)`.

use std::f32::consts::{PI, TAU};

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::stands::{Model, Scattered, placed, scattered};
use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::prop_pack::PropPack;
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Prop, Row, Scenery, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

/// The folder of its models (`assets/models/clouds/`).
const PACK: &str = "clouds";

/// A city high in the sky, round a circuit.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloudCity {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<CloudModel>],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rows: &'static [Scattered<CloudModel>],
    /// What flies, or floats in the air.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub flights: &'static [Flight],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub drifts: &'static [Drift],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub colonnades: &'static [Colonnade],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub circles: &'static [Circle],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub piers: &'static [Along],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub masts: &'static [Along],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub lamps: &'static [Along],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub cables: &'static [Cable],
}

/// Something in the air at `at`, its foot, headed one way: still but for a
/// slow sway or, with a `round`, flying round a circle that many metres from
/// `at`, once `every` so many seconds (the other way round, if negative).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flight {
    pub model: CloudModel,
    pub at: Vec3,
    #[serde(default)]
    pub heading: f32,
    #[serde(default = "one")]
    pub scale: f32,
    #[serde(default)]
    pub round: f32,
    #[serde(default = "a_minute")]
    pub every: f32,
}

fn one() -> f32 {
    1.0
}

fn a_minute() -> f32 {
    60.0
}

/// Things in the air along the track, one after another, each its own way
/// round, of its own size and as `high` as it falls to between two heights
/// over the clouds (m), up to `wander` metres farther out than the row says;
/// but none near a road.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drift {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub models: &'static [CloudModel],
    pub row: Row,
    pub high: (f32, f32),
    pub size: (f32, f32),
    #[serde(default)]
    pub wander: f32,
}

/// The square on top of a round terrace of the ground's: paved, `height`
/// metres up, out over its edge, where it falls away, on arcades, `tiers` of
/// them one under another.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colonnade {
    pub center: Vec2,
    pub radius: f32,
    pub height: f32,
    #[serde(default = "two")]
    pub tiers: u32,
}

fn two() -> u32 {
    2
}

/// Things on the ground round a circle, one every so many metres of it, their
/// fronts out; none where the ground falls away, nor by a road.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub models: &'static [CloudModel],
    pub every: f32,
    pub size: (f32, f32),
}

/// Something every so many metres of a stretch of the track.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Along {
    pub span: Span,
    pub every: f32,
}

/// A cable car's line, from tower to tower, with its cabins.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cable {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub towers: &'static [Vec2],
    pub cars: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum CloudModel {
    /// The city's: its gate, over the track, its great tower, a block of
    /// houses, a tower house, a windmill and its sails, an arcade, a pillar,
    /// a quay for what flies, a fountain, a winged statue on its column, a
    /// lighthouse, a lamp of the track's edge, a tree in its pot and a
    /// hanging garden.
    StartGate,
    Citadel,
    HouseBlock,
    HouseTower,
    Windmill,
    Sails,
    Arcade,
    Pillar,
    Quay,
    Fountain,
    Statue,
    Beacon,
    LightMarker,
    Cypress,
    Planter,
    /// The cable car's: a cabin (by the wheels it hangs from) and a tower.
    CableCar,
    CableTower,
    /// Floating: an island with a flat top, a rock with a tree on it, an
    /// arch of rock and a ring over the track.
    IslandBig,
    IslandSmall,
    RockArch,
    RingGate,
    /// Flying: a balloon, an airship, a ship, a glider and three birds.
    Balloon,
    Airship,
    SkyShip,
    Glider,
    Birds,
    /// The storm's: a mast for its lightning and a gate, over the track.
    StormRod,
    StormGate,
}

use CloudModel::*;

impl Model for CloudModel {
    fn piece(self) -> &'static str {
        match self {
            StartGate => "cl_start_gate",
            Citadel => "cl_citadel",
            HouseBlock => "cl_house_block",
            HouseTower => "cl_house_tower",
            Windmill => "cl_windmill",
            Sails => "cl_sails",
            Arcade => "cl_arcade",
            Pillar => "cl_pillar",
            Quay => "cl_quay",
            Fountain => "cl_fountain",
            Statue => "cl_statue",
            Beacon => "cl_beacon",
            LightMarker => "cl_light_marker",
            Cypress => "cl_cypress",
            Planter => "cl_planter",
            CableCar => "cl_cable_car",
            CableTower => "cl_cable_tower",
            IslandBig => "cl_island_big",
            IslandSmall => "cl_island_small",
            RockArch => "cl_rock_arch",
            RingGate => "cl_ring_gate",
            Balloon => "cl_balloon",
            Airship => "cl_airship",
            SkyShip => "cl_sky_ship",
            Glider => "cl_glider",
            Birds => "cl_birds",
            StormRod => "cl_storm_rod",
            StormGate => "cl_storm_gate",
        }
    }

    fn sunk(self) -> f32 {
        match self {
            StartGate | StormGate => 2.0,
            Citadel | Beacon => 1.0,
            HouseBlock | HouseTower | Windmill | Statue | CableTower | Fountain => 0.5,
            LightMarker | Cypress | Planter => 0.1,
            // (Its feet hang either side, the track between them.)
            RockArch => 9.0,
            // (The middle of it eight metres over the track.)
            RingGate => 23.0,
            _ => 0.0,
        }
    }

    fn reach(self) -> f32 {
        match self {
            StartGate | RockArch | RingGate | StormGate => 0.0,
            Citadel => 24.0,
            HouseBlock => 8.5,
            HouseTower => 7.5,
            Windmill | Beacon => 5.5,
            Sails => 12.0,
            Arcade => 15.0,
            Pillar => 9.2,
            Quay => 20.0,
            Fountain => 2.7,
            Statue => 3.6,
            LightMarker => 0.4,
            Cypress => 1.3,
            Planter => 4.2,
            CableCar => 1.7,
            CableTower => 4.7,
            IslandBig => 43.0,
            IslandSmall => 10.7,
            Balloon => 7.6,
            Airship => 35.0,
            SkyShip => 20.0,
            Glider => 4.6,
            Birds => 5.0,
            StormRod => 6.5,
        }
    }
}

/// How high a model is, for those that go under the track or over it (m).
#[cfg(test)]
fn tall(model: CloudModel) -> f32 {
    match model {
        IslandBig => 100.0,
        IslandSmall => 40.0,
        Balloon => 24.0,
        Airship => 26.0,
        SkyShip => 34.0,
        CableCar => 6.0,
        Pillar => PILLAR,
        _ => 5.0,
    }
}

/// Where a windmill's sails turn, as made: how high, and how far ahead of
/// its middle (m); where their own middle is, over their lowest point; and
/// how long they take to go round (s).
const HUB: (f32, f32) = (23.6, 5.1);
const SAILS_MIDDLE: f32 = 11.95;
const SAILS_EVERY: f32 = 19.0;

/// A pillar's height, how far under the road's deck its top is (m), and how
/// much wider those of the piers are than as made.
const PILLAR: f32 = 60.0;
const PIER_UNDER: f32 = 1.8;
const PIER_WIDE: f32 = 1.35;
/// How far under the clouds' level a pillar may begin (m).
const PIER_FOOT: f32 = 8.0;

/// How far from the track's middle, past its walls, its lamps are, and the
/// storm's masts, on pillars whose tops are this far under it (m).
const LAMP_OUT: f32 = 0.45;
const MAST_OUT: f32 = 11.0;
const MAST_UNDER: f32 = 5.0;
/// Where a lamp's light is, as made, and how big (m).
const LAMP_LIGHT: (f32, f32) = (2.74, 0.33);
const LAMP_GLOW: f32 = 7.0;

/// An arcade's length and height, and how far over the terrace's ground its
/// parapet stands (m).
const ARCADE: (f32, f32) = (30.0, 18.3);
const PARAPET: f32 = 1.1;
/// How much lower the ground has to be past a square's edge for there to be
/// an arcade (m), and how far past it that is.
const DROP: f32 = 9.0;
const PAST: f32 = 10.0;

/// How far under the ground the foot of what stands in a row may be, on
/// uneven ground (m).
const UNEVEN: f32 = 3.0;

/// A square's flagstones: how big each is, how far over the ground they lie
/// and how far from a road's walls they end (m), and their shades; and the
/// sea-green ring let into it, how far in from its edge.
const SLAB: f32 = 4.0;
const SLAB_LIFT: f32 = 0.12;
const SLAB_CLEAR: f32 = 0.8;
const SLABS: [Color; 3] = [
    Color::srgb(0.78, 0.755, 0.7),
    Color::srgb(0.73, 0.705, 0.65),
    Color::srgb(0.68, 0.655, 0.6),
];
const INLAY: (f32, Color) = (9.0, Color::srgb(0.38, 0.53, 0.51));

/// The cable cars': how high over a tower's foot the cables are, how far
/// either side of its middle, how much they sag, for each metre between
/// towers, how thick they are, how fast the cabins go (m/s), and how high
/// over a cabin's foot it hangs from (m).
const CABLE_UP: f32 = 30.2;
const CABLE_SIDE: f32 = 3.9;
const CABLE_SAG: f32 = 0.045;
const CABLE_THICK: f32 = 0.16;
const CAR_SPEED: f32 = 7.0;
const CAR_HANG: f32 = 5.7;

/// How far what floats sways up and down (m) and how often (s).
const SWAY: f32 = 1.1;
const SWAY_EVERY: f32 = 9.0;

/// The colours the balloons are dyed: over their own.
const DYES: [Color; 4] = [
    Color::WHITE,
    Color::srgb(1.0, 0.8, 0.66),
    Color::srgb(0.84, 0.88, 1.0),
    Color::srgb(1.0, 0.93, 0.72),
];

/// What moves of the city's, and how.
#[derive(Component, Clone, Debug)]
pub struct Moving {
    from: Transform,
    how: Motion,
}

#[derive(Clone, Debug, PartialEq)]
enum Motion {
    Still,
    /// Up and down, a little, begun at this share of it.
    Sways(f32),
    /// Round and round, as a windmill's sails, begun so (rad).
    Turns(f32),
    /// Round a circle so far from where it is said to be (m), every so many
    /// seconds, begun at this share of it.
    Flies {
        round: f32,
        every: f32,
        phase: f32,
    },
    /// Along a closed line of cable, begun so far along it (m).
    Rides {
        line: std::sync::Arc<Vec<Vec3>>,
        begun: f32,
    },
}

impl Moving {
    fn at(&self, now: f32) -> Transform {
        let from = self.from;
        match &self.how {
            Motion::Still => from,
            Motion::Sways(phase) => {
                let up = SWAY * (TAU * (now / SWAY_EVERY + phase)).sin();
                let turn = 0.05 * (TAU * (now / 31.0 + phase)).sin();
                Transform {
                    translation: from.translation + up * Vec3::Y,
                    rotation: from.rotation * Quat::from_rotation_y(turn),
                    ..from
                }
            }
            Motion::Turns(begun) => {
                let middle = Vec3::Y * SAILS_MIDDLE;
                let turn = Quat::from_rotation_z(-TAU * now / SAILS_EVERY + begun);
                from * Transform::from_translation(middle)
                    * Transform::from_rotation(turn)
                    * Transform::from_translation(-middle)
            }
            &Motion::Flies {
                round,
                every,
                phase,
            } => {
                let turn = TAU * (now / every + phase);
                let out = Vec3::new(turn.sin(), 0.0, turn.cos());
                let up = SWAY * (3.0 * turn).sin();
                // Its front (+Z) the way it goes, leaning into the turn.
                let ahead = every.signum() * Vec3::new(out.z, 0.0, -out.x);
                let lean = -every.signum() * (12.0 / round).min(0.35);
                Transform {
                    translation: from.translation + round * out + up * Vec3::Y,
                    rotation: Quat::from_rotation_y(ahead.x.atan2(ahead.z))
                        * Quat::from_rotation_z(lean),
                    scale: from.scale,
                }
            }
            Motion::Rides { line, begun } => {
                let (at, along) = on_line(line, begun + CAR_SPEED * now);
                Transform {
                    translation: at - CAR_HANG * from.scale.y * Vec3::Y,
                    rotation: Quat::from_rotation_y(along.x.atan2(along.z)),
                    scale: from.scale,
                }
            }
        }
    }
}

/// Where `along` metres of the closed `line` are, and which way it goes
/// there.
fn on_line(line: &[Vec3], along: f32) -> (Vec3, Vec3) {
    let next = |k: usize| line[(k + 1) % line.len()];
    let length: f32 = (0..line.len()).map(|k| line[k].distance(next(k))).sum();
    let mut left = along.rem_euclid(length.max(1e-3));
    for (k, &from) in line.iter().enumerate() {
        let piece = from.distance(next(k));
        if left <= piece {
            return (from.lerp(next(k), left / piece.max(1e-6)), next(k) - from);
        }
        left -= piece;
    }
    (line[0], next(0) - line[0])
}

/// Moves what moves.
pub struct CloudCityPlugin;

impl Plugin for CloudCityPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, go);
    }
}

fn go(time: Res<Time>, mut moving: Query<(&Moving, &mut Transform)>) {
    for (moving, mut transform) in &mut moving {
        *transform = moving.at(time.elapsed_secs());
    }
}

/// Something of the city's: which, and where, moving or not.
type Stood = (CloudModel, Moving);

fn still(model: CloudModel, from: Transform) -> Stood {
    let how = Motion::Still;
    (model, Moving { from, how })
}

/// Something at `at` with its front towards `front`.
fn facing(at: Vec3, front: Vec2) -> Transform {
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(front.x.atan2(front.y)))
}

/// Whether nothing `wide` metres round `point` is within the walls of any
/// road, whatever its height.
fn clear_of_roads(track: &Track, point: Vec2, wide: f32) -> bool {
    track.nearest(point).distance > track.wall() + wide
}

/// Every model of the city's, where it stands or flies.
fn stood(track: &Track, terrain: &Terrain, city: &CloudCity) -> Vec<Stood> {
    let mut all: Vec<Stood> = (city.props.iter())
        .map(|prop| (prop.model, placed(track, terrain, prop)))
        .chain(
            // (None half over an edge.)
            (city.rows.iter())
                .flat_map(|row| scattered(track, terrain, row))
                .filter(|(_, at)| terrain.height(at.translation.xz()) - at.translation.y < UNEVEN),
        )
        .map(|(model, from)| still(model, from))
        .collect();
    // The sails of each windmill, in front of it.
    let mills = all.iter().filter(|(model, _)| *model == Windmill);
    let sails: Vec<Stood> = mills
        .map(|(_, mill)| {
            let from = mill.from * Transform::from_xyz(0.0, HUB.0 - SAILS_MIDDLE, HUB.1);
            let begun = TAU * random01((from.translation.x.abs() * 13.0) as u32);
            let how = Motion::Turns(begun);
            (Sails, Moving { from, how })
        })
        .collect();
    all.extend(sails);
    all.extend(city.flights.iter().enumerate().map(flying));
    all.extend((city.drifts.iter()).flat_map(|drift| drifting(track, terrain, drift)));
    all.extend((city.colonnades.iter()).flat_map(|round| arcades(track, terrain, round)));
    all.extend((city.circles.iter()).flat_map(|circle| circled(track, terrain, circle)));
    all.extend((city.piers.iter()).flat_map(|piers| pillars(track, terrain, piers)));
    all.extend((city.masts.iter()).flat_map(|masts| rods(track, terrain, masts)));
    all.extend((city.lamps.iter()).flat_map(|lamps| markers(track, lamps)));
    all.extend((city.cables.iter()).flat_map(|cable| cable_cars(terrain, cable)));
    all
}

/// The `k`th of the flights.
fn flying((k, flight): (usize, &Flight)) -> Stood {
    let from = Transform::from_translation(flight.at)
        .with_rotation(Quat::from_rotation_y(PI + flight.heading))
        .with_scale(Vec3::splat(flight.scale));
    let phase = random01(k as u32 * 7 + 3);
    let how = match flight.round > 0.0 {
        true => Motion::Flies {
            round: flight.round,
            every: flight.every,
            phase,
        },
        // (Built onto a terrace.)
        false if flight.model == Quay => Motion::Still,
        false => Motion::Sways(phase),
    };
    (flight.model, Moving { from, how })
}

/// What is in the air along a stretch of the track.
fn drifting(track: &Track, terrain: &Terrain, drift: &Drift) -> Vec<Stood> {
    let row = &drift.row;
    let seed = row.span.from as u32 * 5 + (row.side.sign() > 0.0) as u32 * 1013;
    (row_points(track, row).into_iter().enumerate())
        .filter_map(|(k, (index, point))| {
            let random = |n: u32| random01(seed + 37 * k as u32 + n);
            let model = drift.models[k % drift.models.len()];
            let away = (point - track.offset_point(index, 0.0)).normalize_or_zero();
            let point = point + away * drift.wander * random(1);
            let scale = drift.size.0.lerp(drift.size.1, random(2));
            let wide = model.reach() * scale + SWAY;
            let clouds = terrain.water_level(point);
            let up = clouds + drift.high.0.lerp(drift.high.1, random(3));
            let land = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                .into_iter()
                .any(|out| terrain.height(point + wide * out) > up - 2.0);
            if land || !clear_of_roads(track, point, wide) {
                return None;
            }
            let from = Transform::from_xyz(point.x, up, point.y)
                .with_rotation(Quat::from_rotation_y(TAU * random(4)))
                .with_scale(Vec3::splat(scale));
            let how = Motion::Sways(random(5));
            Some((model, Moving { from, how }))
        })
        .collect()
}

/// The arcades under a square's edge, where the ground falls away.
fn arcades(track: &Track, terrain: &Terrain, square: &Colonnade) -> Vec<Stood> {
    // As many as go round it, each stretched to meet the next.
    let count = (PI / (0.5 * ARCADE.0 / square.radius).min(1.0).asin()).round() as usize;
    let apothem = square.radius * (PI / count as f32).cos();
    let long = 2.0 * square.radius * (PI / count as f32).sin();
    let mut all = Vec::new();
    for k in 0..count {
        let out = Vec2::from_angle(TAU * k as f32 / count as f32);
        let at = square.center + out * apothem;
        let ends = [-0.5, 0.0, 0.5].map(|share| at + out.perp() * long * share);
        let falls =
            (ends.iter()).all(|&end| terrain.height(end + out * PAST) < square.height - DROP);
        if !falls || ends.iter().any(|&end| !clear_of_roads(track, end, 1.5)) {
            continue;
        }
        for tier in 0..square.tiers {
            let up = square.height + PARAPET - (tier + 1) as f32 * (ARCADE.1 - 0.4);
            // Each tier a little out from the one over it.
            let at = at + out * (0.5 + 1.2 * tier as f32);
            let scale = Vec3::new(long / ARCADE.0 * (1.0 + 0.02 * tier as f32), 1.0, 1.0);
            let from = facing(Vec3::new(at.x, up, at.y), out).with_scale(scale);
            all.push(still(Arcade, from));
        }
    }
    all
}

/// The flagstones of the squares, a mesh: none on a road or by it, nor where
/// the ground stands over them (a higher terrace).
fn squares_mesh(track: &Track, terrain: &Terrain, squares: &[Colonnade]) -> Mesh {
    let mut mesh = MeshBuilder::default();
    for (number, square) in squares.iter().enumerate() {
        let level = square.height + SLAB_LIFT + 0.004 * number as f32;
        let reach = square.radius;
        let across = (reach / SLAB).ceil() as i32;
        for column in -across..across {
            for row in -across..across {
                let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(x, z)| {
                    let out = Vec2::new((column + x) as f32, (row + z) as f32) * SLAB;
                    // (Those at its edge drawn in to it.)
                    out.clamp_length_max(reach)
                });
                let middle = corners.iter().sum::<Vec2>() / 4.0;
                if middle.length() > reach - 0.3 {
                    continue;
                }
                let at = corners.map(|out| square.center + out);
                let shown = at.iter().all(|&point| {
                    let ground = terrain.height(point);
                    let inside = point.distance(square.center) < reach - 10.0;
                    ground < level + 0.3
                        && (ground > level - 1.5 || !inside)
                        && clear_of_roads(track, point, SLAB_CLEAR)
                });
                if !shown {
                    continue;
                }
                let ring = (reach - INLAY.0 - middle.length()).abs() < 0.5 * SLAB;
                let shade = random01(((column + 90) * 211 + row + 90) as u32);
                let color = match ring {
                    true => INLAY.1,
                    false => SLABS[(shade * SLABS.len() as f32) as usize % SLABS.len()],
                };
                mesh.quad(
                    at.map(|p| (Vec3::new(p.x, level, p.y), Vec2::ZERO)),
                    Vec3::Y,
                    color,
                );
            }
        }
    }
    mesh.build()
}

/// What stands round a circle.
fn circled(track: &Track, terrain: &Terrain, circle: &Circle) -> Vec<Stood> {
    let count = (TAU * circle.radius / circle.every).floor() as usize;
    (0..count)
        .filter_map(|k| {
            let random = |n: u32| random01(circle.radius as u32 * 43 + 29 * k as u32 + n);
            let model = circle.models[k % circle.models.len()];
            let scale = circle.size.0.lerp(circle.size.1, random(1));
            let out = Vec2::from_angle(TAU * (k as f32 + 0.3 * random(2)) / count as f32);
            let at = circle.center + out * circle.radius;
            let wide = 0.7 * model.reach() * scale;
            let level = terrain.height(at);
            let even = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                .into_iter()
                .all(|way| (terrain.height(at + wide * way) - level).abs() < 2.5);
            (even && clear_of_roads(track, at, 1.1 * model.reach() * scale)).then(|| {
                let foot = Vec3::new(at.x, level - model.sunk() * scale, at.y);
                still(model, facing(foot, out).with_scale(Vec3::splat(scale)))
            })
        })
        .collect()
}

/// The pillars from the clouds up to `top`, one on another; none, if there
/// is land there.
fn column(terrain: &Terrain, top: Vec3, wide: f32) -> Vec<Transform> {
    let clouds = terrain.water_level(top.xz());
    if terrain.height(top.xz()) > clouds {
        return Vec::new();
    }
    let mut feet = Vec::new();
    let mut up = top.y;
    while up > clouds - PIER_FOOT {
        up -= PILLAR;
        feet.push(Transform::from_xyz(top.x, up, top.z).with_scale(Vec3::new(wide, 1.0, wide)));
        // (The next one's roof inside this one's foot.)
        up += 5.0;
    }
    feet
}

/// The pillars under a road through the air, but over another road.
fn pillars(track: &Track, terrain: &Terrain, piers: &Along) -> Vec<Stood> {
    each(track, piers)
        .flat_map(|index| {
            // Under the lowest of the deck over it, which leans in a bend and
            // climbs.
            let wide = PIER_WIDE * Pillar.reach();
            let middle = track.surface_point(index, 0.0);
            let along = index as f32 * track.step_length();
            let low = [-wide, 0.0, wide]
                .into_iter()
                .flat_map(|on| [-wide, 0.0, wide].map(|side| (track.index_at(along + on), side)))
                .map(|(index, side)| track.surface_point(index, side).y)
                .fold(f32::MAX, f32::min);
            let top = middle.with_y(low - PIER_UNDER);
            let clear = [-1.0, 0.0, 1.0].into_iter().all(|side| {
                let at = track.offset_point(index, side * wide);
                !track.road_under(at, top.y)
            });
            match clear {
                true => column(terrain, top, PIER_WIDE),
                false => Vec::new(),
            }
        })
        .map(|from| still(Pillar, from))
        .collect()
}

/// The points of the lap at every so many metres of a stretch.
fn each<'a>(track: &'a Track, along: &Along) -> impl Iterator<Item = usize> + 'a {
    let (from, every) = (along.span.from, along.every);
    let count = (along.span.length(track.lap_length()) / every).floor() as usize;
    (0..count).map(move |k| track.index_at(from + (k as f32 + 0.5) * every))
}

/// The storm's masts, either side of the track by turns, on their pillars.
fn rods(track: &Track, terrain: &Terrain, masts: &Along) -> Vec<Stood> {
    (each(track, masts).enumerate())
        .flat_map(|(k, index)| {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let lateral = side * (track.wall() + MAST_OUT);
            let level = track.surface_point(index, 0.0).y - MAST_UNDER;
            let at = track.offset_point(index, lateral);
            let mast = Vec3::new(at.x, level - 2.0, at.y);
            let roof = Vec3::new(at.x, level + 1.5, at.y);
            (column(terrain, roof, 1.0).into_iter())
                .map(|from| still(Pillar, from))
                .chain([still(StormRod, Transform::from_translation(mast))])
        })
        .collect()
}

/// The lamps along both edges of the track.
fn markers(track: &Track, lamps: &Along) -> Vec<Stood> {
    each(track, lamps)
        .flat_map(|index| {
            [-1.0, 1.0].map(|side| {
                let at = track.surface_point(index, side * (track.wall() + LAMP_OUT));
                let to = track.offset_point(index, 0.0) - at.xz();
                still(LightMarker, facing(at - 0.1 * Vec3::Y, to))
            })
        })
        .collect()
}

/// The line of a cable car: from its first tower to the last and back by
/// the other side, sagging between them.
fn line_of(terrain: &Terrain, cable: &Cable) -> Vec<Vec3> {
    const PIECES: usize = 10;
    let there: Vec<Vec3> = (cable.towers.iter())
        .map(|&at| Vec3::new(at.x, terrain.height(at) - 0.5 + CABLE_UP, at.y))
        .collect();
    let mut line = Vec::new();
    let back: Vec<Vec3> = there.iter().rev().copied().collect();
    for way in [there, back] {
        for pair in way.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let right = (b - a).with_y(0.0).normalize_or_zero().cross(Vec3::Y);
            let sag = CABLE_SAG * a.distance(b);
            line.extend((0..=PIECES).map(|k| {
                let t = k as f32 / PIECES as f32;
                a.lerp(b, t) + CABLE_SIDE * right - 4.0 * sag * t * (1.0 - t) * Vec3::Y
            }));
        }
    }
    line
}

/// A cable car's towers and cabins.
fn cable_cars(terrain: &Terrain, cable: &Cable) -> Vec<Stood> {
    let line = std::sync::Arc::new(line_of(terrain, cable));
    let length: f32 = (line.iter().zip(line.iter().cycle().skip(1)))
        .map(|(a, b)| a.distance(*b))
        .sum();
    let towers = cable.towers.iter().enumerate().map(|(k, &at)| {
        let before = cable.towers[k.saturating_sub(1)];
        let after = cable.towers[(k + 1).min(cable.towers.len() - 1)];
        let foot = Vec3::new(at.x, terrain.height(at) - 0.5, at.y);
        still(CableTower, facing(foot, after - before))
    });
    let cars = (0..cable.cars).map(|k| {
        let begun = length * k as f32 / cable.cars as f32;
        let how = Motion::Rides {
            line: line.clone(),
            begun,
        };
        let from = Transform::default();
        (CableCar, Moving { from, how })
    });
    towers.chain(cars).collect()
}

/// All the cables, a mesh.
fn cables_mesh(terrain: &Terrain, cables: &[Cable]) -> Mesh {
    let mut mesh = MeshBuilder::default();
    for cable in cables {
        let line = line_of(terrain, cable);
        for pair in line.windows(2) {
            mesh.beam(pair[0], pair[1], CABLE_THICK, CABLE_THICK, Color::WHITE);
        }
    }
    mesh.build()
}

/// The lights of the lamps at `lamps`, a mesh: a lump of eight facets each.
fn lights_mesh(lamps: &[Transform]) -> Mesh {
    let mut mesh = MeshBuilder::default();
    let (up, wide) = LAMP_LIGHT;
    for lamp in lamps {
        let middle = *lamp * Vec3::new(0.0, up, 0.0);
        for top in [Vec3::Y, Vec3::NEG_Y] {
            for (a, b) in [
                (Vec3::X, Vec3::Z),
                (Vec3::Z, Vec3::NEG_X),
                (Vec3::NEG_X, Vec3::NEG_Z),
                (Vec3::NEG_Z, Vec3::X),
            ] {
                let corner = |out: Vec3| (middle + wide * out, Vec2::ZERO);
                let out = a + b + top;
                mesh.triangle([corner(top), corner(a), corner(b)], out, Color::WHITE);
            }
        }
    }
    mesh.build()
}

/// The water of a fountain, as made: from the lip of each of its bowls down
/// into the next, all round.
fn water_mesh() -> Mesh {
    const ROUND: usize = 14;
    /// Each fall's lip and foot: how far from the middle and how high (m).
    const FALLS: [[(f32, f32); 2]; 3] = [
        [(1.44, 5.32), (1.75, 3.75)],
        [(2.0, 3.86), (2.3, 2.35)],
        [(2.6, 2.42), (2.95, 0.05)],
    ];
    let mut mesh = MeshBuilder::default();
    for [lip, foot] in FALLS {
        for k in 0..ROUND {
            let out = |k: usize| Vec2::from_angle(TAU * k as f32 / ROUND as f32);
            let at = |k: usize, (away, up): (f32, f32)| {
                let out = out(k) * away;
                (Vec3::new(out.x, up, out.y), Vec2::ZERO)
            };
            let middle = out(k) + out(k + 1);
            mesh.quad(
                [at(k, lip), at(k + 1, lip), at(k + 1, foot), at(k, foot)],
                Vec3::new(middle.x, 0.3, middle.y),
                Color::WHITE,
            );
        }
    }
    mesh.build()
}

/// The balloons' materials: the pack's, dyed.
fn dyed(pack: &PropPack, assets: &mut Assets3d) -> [MeshMaterial3d<StandardMaterial>; 4] {
    let plain = (assets.materials.get(&pack.material).cloned()).unwrap_or_default();
    DYES.map(|dye| {
        MeshMaterial3d(assets.materials.add(StandardMaterial {
            base_color: dye,
            ..plain.clone()
        }))
    })
}

impl Theme for CloudCity {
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
        let pack = assets.packs.get(PACK);
        let plain = MeshMaterial3d(pack.material.clone());
        let balloons = dyed(pack, assets);
        let water = (
            Mesh3d(assets.meshes.add(water_mesh())),
            MeshMaterial3d(assets.materials.add(StandardMaterial {
                base_color: Color::srgba(0.86, 0.93, 0.96, 0.5),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.2,
                cull_mode: None,
                double_sided: true,
                ..default()
            })),
        );
        let mut taken = Vec::new();
        let mut lamps = Vec::new();
        for (k, (model, moving)) in stood(track, terrain, self).into_iter().enumerate() {
            let pack = assets.packs.get(PACK);
            let piece = pack.piece(model.piece());
            let from = moving.at(0.0);
            let lit = match model {
                Balloon => balloons[k % balloons.len()].clone(),
                _ => plain.clone(),
            };
            let mut spawned = world.spawn((piece.drawn(), lit, from));
            if moving.how != Motion::Still {
                spawned.insert(moving.clone());
            }
            match model {
                LightMarker => lamps.push(from),
                Fountain => {
                    world.spawn((water.clone(), from, NotShadowCaster));
                }
                _ => {}
            }
            let stands = terrain.height(from.translation.xz()) > from.translation.y - 1.0;
            if model.reach() > 0.0 && stands && moving.how == Motion::Still {
                let reach = model.reach() * from.scale.x;
                taken.push((from.translation.xz(), reach + 1.0));
            }
        }
        if !self.colonnades.is_empty() {
            let squares = squares_mesh(track, terrain, self.colonnades);
            world.spawn((
                Mesh3d(assets.meshes.add(squares)),
                MeshMaterial3d(assets.materials.add(StandardMaterial {
                    perceptual_roughness: 0.85,
                    reflectance: 0.3,
                    ..default()
                })),
            ));
        }
        if !lamps.is_empty() {
            world.spawn((
                Mesh3d(assets.meshes.add(lights_mesh(&lamps))),
                MeshMaterial3d(assets.materials.add(StandardMaterial {
                    base_color: Color::srgb(1.0, 0.86, 0.6),
                    emissive: Color::srgb(1.0, 0.72, 0.34).to_linear() * LAMP_GLOW,
                    ..default()
                })),
                NotShadowCaster,
            ));
        }
        if !self.cables.is_empty() {
            world.spawn((
                Mesh3d(assets.meshes.add(cables_mesh(terrain, self.cables))),
                MeshMaterial3d(assets.materials.add(StandardMaterial {
                    base_color: Color::srgb(0.16, 0.15, 0.14),
                    perceptual_roughness: 0.7,
                    ..default()
                })),
                NotShadowCaster,
            ));
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;

    /// The circuit, its terrain and its city.
    fn high() -> (Track, Terrain, &'static CloudCity) {
        let circuit = CIRCUITS
            .iter()
            .find(|circuit| circuit.scenery.themes.get::<CloudCity>().is_some())
            .expect("a circuit has it");
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let city = circuit.scenery.themes.get::<CloudCity>().unwrap();
        (track, terrain, city)
    }

    /// Every point of the lap within `wide` metres of `at` and its walls.
    fn roads_near(track: &Track, at: Vec2, wide: f32) -> Vec<Vec3> {
        let near = wide + track.wall();
        (0..track.sample_count())
            .map(|index| track.surface_point(index, 0.0))
            .filter(|road| road.xz().distance(at) < near)
            .collect()
    }

    #[test]
    fn nothing_stands_on_the_track_nor_flies_across_it() {
        let (track, terrain, city) = high();
        let mut wrong = Vec::new();
        for (model, moving) in stood(&track, &terrain, city) {
            // (What the bikes ride through.)
            if model.reach() == 0.0 || model == LightMarker {
                continue;
            }
            let moves = matches!(moving.how, Motion::Flies { .. } | Motion::Rides { .. });
            for k in 0..if moves { 400 } else { 1 } {
                let now = moving.at(k as f32 * 0.37);
                let wide = match model {
                    // (Side on: thin.)
                    Arcade => 2.0,
                    Quay => 4.0,
                    Sails => 8.0,
                    _ => 0.8 * model.reach() * now.scale.x,
                };
                let (foot, top) = (
                    now.translation.y,
                    now.translation.y + tall(model) * now.scale.y,
                );
                for road in roads_near(&track, now.translation.xz(), wide) {
                    // (A pillar's top is under the deck over it, which may go
                    // down a little lower farther on.)
                    let under = if model == Pillar { 0.5 } else { -0.1 };
                    let clear = foot > road.y + 14.0 || top < road.y + under;
                    if !clear {
                        wrong.push(format!("{model:?} at {} by {road}", now.translation));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn what_stands_is_on_the_land_and_what_floats_is_not() {
        let (track, terrain, city) = high();
        let mut wrong = Vec::new();
        for (model, moving) in stood(&track, &terrain, city) {
            let from = moving.at(0.0).translation;
            let over = from.y - terrain.height(from.xz());
            let clouds = terrain.height(from.xz()) < terrain.water_level(from.xz());
            let well = match model {
                // (On a slope, its foot at the lowest of the ground.)
                Citadel | HouseBlock | HouseTower | Windmill | Fountain | Statue | Beacon
                | Cypress | Planter | CableTower => !clouds && (-4.0..1.6).contains(&over),
                Balloon | Airship | SkyShip | Glider | Birds | IslandSmall => over > 3.0,
                Pillar => clouds,
                _ => true,
            };
            if !well {
                wrong.push(format!("{model:?} {over} m over the land at {from}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn every_model_of_its_pack_is_used() {
        const ALL: [CloudModel; 28] = [
            StartGate,
            Citadel,
            HouseBlock,
            HouseTower,
            Windmill,
            Sails,
            Arcade,
            Pillar,
            Quay,
            Fountain,
            Statue,
            Beacon,
            LightMarker,
            Cypress,
            Planter,
            CableCar,
            CableTower,
            IslandBig,
            IslandSmall,
            RockArch,
            RingGate,
            Balloon,
            Airship,
            SkyShip,
            Glider,
            Birds,
            StormRod,
            StormGate,
        ];
        let (track, terrain, city) = high();
        let used = stood(&track, &terrain, city);
        for model in ALL {
            assert!(used.iter().any(|(other, _)| *other == model), "{model:?}");
        }
    }

    #[test]
    fn what_flies_goes_forward_round_and_comes_back() {
        for every in [30.0, -30.0] {
            let flight = Flight {
                model: Glider,
                at: Vec3::new(10.0, 50.0, -20.0),
                heading: 0.0,
                scale: 1.0,
                round: 100.0,
                every,
            };
            let (_, moving) = flying((3, &flight));
            for k in 0..60 {
                let (now, next) = (moving.at(k as f32), moving.at(k as f32 + 0.05));
                let way = (next.translation - now.translation).with_y(0.0).normalize();
                assert!((now.rotation * Vec3::Z).dot(way) > 0.99, "{every} {k}");
                assert!((now.translation.xz().distance(flight.at.xz()) - 100.0).abs() < 0.1);
            }
            let round = moving
                .at(30.0)
                .translation
                .distance(moving.at(0.0).translation);
            assert!(round < 0.1, "{round}");
        }
    }

    #[test]
    fn a_cabin_hangs_from_its_cable_all_the_way_round() {
        let (_, terrain, city) = high();
        for cable in city.cables {
            let line = line_of(&terrain, cable);
            for (_, car) in cable_cars(&terrain, cable) {
                let Motion::Rides { .. } = car.how else {
                    continue;
                };
                for k in 0..200 {
                    let at = car.at(k as f32 * 1.7).translation + CAR_HANG * Vec3::Y;
                    let near = (0..line.len())
                        .map(|k| {
                            let (a, b) = (line[k], line[(k + 1) % line.len()]);
                            let t = (at - a).dot(b - a) / (b - a).length_squared().max(1e-6);
                            at.distance(a.lerp(b, t.clamp(0.0, 1.0)))
                        })
                        .fold(f32::MAX, f32::min);
                    assert!(near < 0.05, "{near} m from its cable");
                }
            }
        }
    }

    #[test]
    fn a_windmill_s_sails_turn_about_its_hub() {
        let (track, terrain, city) = high();
        let all = stood(&track, &terrain, city);
        let mills: Vec<Transform> = (all.iter())
            .filter(|(model, _)| *model == Windmill)
            .map(|(_, mill)| mill.from)
            .collect();
        let sails = all.iter().filter(|(model, _)| *model == Sails);
        assert_eq!(sails.clone().count(), mills.len());
        for ((_, sails), mill) in sails.zip(&mills) {
            let hub = *mill * Vec3::new(0.0, HUB.0, HUB.1);
            for k in 0..20 {
                let middle = sails.at(k as f32) * (SAILS_MIDDLE * Vec3::Y);
                assert!(middle.distance(hub) < 0.01, "{middle} {hub}");
            }
        }
    }
}
