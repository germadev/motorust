//! The works of a space centre on the Earth and of a base on the Moon
//! ([`Space`]): observatories, radio telescopes sweeping the sky, rockets on
//! their pads, the hall they are put together in and the tanks they are
//! filled from ([`earth`]); gardens under domes of glass, rovers, sheets of
//! solar cells, a lander, boulders, and the station's modules over the road
//! ([`moon`]).
//!
//! All of it is made in code, of a few shapes and one material
//! ([`kit`]): each work's mesh is made once and put as many times as wanted.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a circuit's file
//! writes it in its `themes` as `"space": (...)`. The portals between the
//! realms are the engine's ([`motorust_engine::world::portals`]).

mod earth;
pub(super) mod kit;
mod moon;

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::track::{Track, WALL_DISTANCE};
use motorust_engine::world::Assets3d;
use motorust_engine::world::portals;
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::scenery::{Row, Scenery, Side, Span};
use motorust_engine::world::terrain::{SEA_LEVEL, Terrain, is_earth_realm};
use motorust_engine::world::themes::Theme;

/// The works of a space centre on the Earth and of a base on the Moon (see
/// [`crate::game::space`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Space {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub biodomes: &'static [Biodome],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rovers: &'static [Rover],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub solar_arrays: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub dishes: &'static [RadioDish],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub observatories: &'static [Observatory],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rockets: &'static [Rocket],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub arches: &'static [StationArch],
    /// Where the halls rockets are put together in stand, the pairs of tanks,
    /// and the landers.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub halls: &'static [Stand],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub tanks: &'static [Stand],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub landers: &'static [Stand],
    pub boulders: LunarBoulders,
}

/// Where something stands (x, z), its front, -Z, turned to `heading`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    pub position: Vec2,
    pub heading: f32,
}

/// An astronomical telescope observatory dome at `position` (x, z), its open
/// shutter slit and giant reflector telescope aimed towards `heading`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observatory {
    pub position: Vec2,
    pub heading: f32,
}

/// A geodesic habitat dome beside the road, with a metallic ring base,
/// glass panels and an airlock facing the track.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Biodome {
    pub along: f32,
    pub side: Side,
    pub radius: f32,
}

/// A six-wheeled lunar rover beside the road, its gold-foil chassis facing
/// `heading` (relative to the road direction).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rover {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
    pub heading: f32,
}

/// A parabolic deep-space radio telescope dish at `position` (x, z), its
/// dish pointed towards `heading` and turning slowly.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RadioDish {
    pub position: Vec2,
    pub heading: f32,
}

/// An orbital rocket standing on its launchpad at `position` (x, z), with an
/// umbilical launch tower beside it facing `heading`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rocket {
    pub position: Vec2,
    pub heading: f32,
}

/// What spans the road at `along` metres from the finish line: the station's
/// modules on the Moon, a bridge of steel with its pipes on the Earth.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationArch {
    pub along: f32,
}

/// Lunar boulders scattered along `spans` on both sides of the road.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LunarBoulders {
    pub max: usize,
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub spans: &'static [Span],
}

/// How far out from the centre line of the road a station arch's legs stand
/// (m), and how high its crown clears the asphalt (m).
const ARCH_SPAN: f32 = WALL_DISTANCE + 2.8;
const ARCH_HEIGHT: f32 = 9.2;

/// How far a radio dish sweeps either side of its heading (rad), and how fast
/// (rad/s).
const DISH_SWEEP: f32 = 0.55;
const DISH_RATE: f32 = 0.45;

/// Lunar boulders stand at least this far from the centre line of any road,
/// and at most this far from that of the road they are put by (m).
const BOULDER_NEAR: f32 = WALL_DISTANCE + 4.5;
const BOULDER_FAR: f32 = 85.0;

/// A radio dish's parabolic reflector head, sweeping slowly across the sky.
#[derive(Component)]
pub struct DishSweep {
    base_yaw: f32,
    phase: f32,
}

/// Turns the radio dishes' reflector heads slowly back and forth across the
/// sky.
pub fn turn_dishes(time: Res<Time>, mut dishes: Query<(&mut Transform, &DishSweep)>) {
    let t = time.elapsed_secs() * DISH_RATE;
    for (mut transform, dish) in &mut dishes {
        let yaw = dish.base_yaw + DISH_SWEEP * (t + dish.phase).sin();
        // Tilted back so the reflector (facing -Z) looks up at the sky.
        let pitch = 0.85 + 0.12 * ((t + dish.phase) * 0.7).cos();
        transform.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
    }
}

/// The base's own systems: its materials, and the radio dishes sweeping the
/// sky.
pub struct SpacePlugin;

impl Plugin for SpacePlugin {
    fn build(&self, app: &mut App) {
        kit::plugin(app);
        app.add_systems(Update, turn_dishes);
    }
}

impl Theme for Space {
    /// Puts the base's works by the road, the boulders off them and off the
    /// circuit's portals, and returns the footprints they occupy.
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let mut site = Site {
            world,
            track,
            terrain,
            assets,
            taken: Vec::new(),
            clearings: Vec::new(),
        };
        site.landmarks(self);
        site.by_the_road(self);
        let mut around = portals::footprints(track, scenery.portals);
        around.extend(&site.taken);
        site.boulders(&self.boulders, &around);
        site.taken.extend(site.clearings);
        site.taken
    }
}

/// The ground the works are put on, and what of it they have taken: their
/// own, and what is kept clear for them to be seen.
struct Site<'a, 'w, 's> {
    world: &'a mut ChildSpawnerCommands<'w>,
    track: &'a Track,
    terrain: &'a Terrain,
    assets: &'a mut Assets3d<'s>,
    taken: Vec<Footprint>,
    clearings: Vec<Footprint>,
}

impl Site<'_, '_, '_> {
    /// How something stands at `spot`, on the road's level at least.
    fn stand(&self, spot: Vec2, heading: f32) -> Transform {
        let base = road_level_base(self.track, self.terrain, spot);
        Transform::from_xyz(spot.x, base, spot.y).with_rotation(Quat::from_rotation_y(heading))
    }

    /// Takes `room` metres about `spot`, and clears `view` for it.
    fn take(&mut self, spot: Vec2, room: f32, view: f32) {
        self.taken.push((spot, room));
        self.clearings
            .extend(sightline_clearings(self.track, spot, view));
    }

    /// What stands where the circuit says.
    fn landmarks(&mut self, space: &Space) {
        type Of<'a> = (fn() -> kit::Work, Vec<(Vec2, f32)>, f32, f32);
        let stands = |all: &[Stand]| all.iter().map(|at| (at.position, at.heading)).collect();
        let works: [Of; 5] = [
            (
                earth::observatory,
                (space.observatories.iter())
                    .map(|at| (at.position, at.heading))
                    .collect(),
                22.0,
                44.0,
            ),
            (
                earth::rocket,
                (space.rockets.iter())
                    .map(|at| (at.position, at.heading))
                    .collect(),
                22.0,
                42.0,
            ),
            (earth::hall, stands(space.halls), 64.0, 70.0),
            (earth::tanks, stands(space.tanks), 17.0, 22.0),
            (moon::lander, stands(space.landers), 7.0, 10.0),
        ];
        for (work, spots, room, view) in works {
            if spots.is_empty() {
                continue;
            }
            let made = work().made(self.assets);
            for (spot, heading) in spots {
                let mut at = self.stand(spot, heading);
                // (A lander has no foundations to stand on.)
                if room < 10.0 {
                    let feet = Vec2::splat(3.2);
                    at.translation.y = lowest_ground(self.terrain, spot, at.rotation, feet);
                }
                made.put(self.world, at);
                self.take(spot, room, view);
            }
        }
        if space.dishes.is_empty() {
            return;
        }
        let foot = earth::dish_foot().made(self.assets);
        let head = earth::dish().made(self.assets);
        for (index, dish) in space.dishes.iter().enumerate() {
            let at = self.stand(dish.position, 0.0);
            foot.put(self.world, at);
            let axle = at.translation + earth::AXLE * Vec3::Y;
            let sweep = DishSweep {
                base_yaw: dish.heading,
                phase: index as f32 * 1.3,
            };
            self.world
                .spawn((
                    Transform::from_translation(axle),
                    Visibility::default(),
                    sweep,
                ))
                .with_children(|parent| head.put(parent, Transform::IDENTITY));
            self.take(dish.position, 16.0, 38.0);
        }
    }

    /// What goes along the lap.
    fn by_the_road(&mut self, space: &Space) {
        let (track, terrain) = (self.track, self.terrain);
        let mut gardens: Vec<(f32, kit::Made)> = Vec::new();
        for dome in space.biodomes {
            let lateral = dome.side.sign() * (WALL_DISTANCE + dome.radius + 2.5);
            let (spot, rotation) = beside_road(track, dome.along, lateral);
            let made = match gardens.iter().find(|(wide, _)| *wide == dome.radius) {
                Some((_, made)) => made.clone(),
                None => {
                    let made = moon::garden(dome.radius).made(self.assets);
                    gardens.push((dome.radius, made.clone()));
                    made
                }
            };
            let at = self.stand(spot, 0.0).with_rotation(rotation);
            made.put(self.world, at);
            self.take(spot, dome.radius + 6.0, dome.radius + 22.0);
        }
        if !space.rovers.is_empty() {
            let made = moon::rover().made(self.assets);
            for rover in space.rovers {
                let lateral = rover.side.sign() * rover.lateral;
                let (spot, _) = beside_road(track, rover.along, lateral);
                let rotation = Quat::from_rotation_y(rover.heading);
                let base = lowest_ground(terrain, spot, rotation, Vec2::new(1.8, 3.0));
                made.put(
                    self.world,
                    Transform::from_xyz(spot.x, base, spot.y).with_rotation(rotation),
                );
                self.taken.push((spot, 7.0));
            }
        }
        if !space.arches.is_empty() {
            let [station, bridge] =
                [moon::station, moon::bridge].map(|work| work().made(self.assets));
            for arch in space.arches {
                let index = track.index_at(arch.along);
                let (center, heading) = track.pose_at(index);
                let made = match is_earth_realm(center) {
                    true => &bridge,
                    false => &station,
                };
                let road = track.surface_point(index, 0.0).y;
                made.put(
                    self.world,
                    Transform::from_xyz(center.x, road, center.y)
                        .with_rotation(Quat::from_rotation_y(heading)),
                );
            }
        }
        if !space.solar_arrays.is_empty() {
            let made = moon::sheet_of_cells().made(self.assets);
            for row in space.solar_arrays {
                for (index, point) in row_points(track, row) {
                    let base = terrain.height(point);
                    let road = track.surface_point(index, row.side.sign() * row.lateral).y;
                    if (base - road).abs() > 4.0 || base < SEA_LEVEL + 0.5 {
                        continue;
                    }
                    let (_, heading) = track.pose_at(index);
                    let turned = if row.side.sign() > 0.0 { 0.0 } else { PI };
                    made.put(
                        self.world,
                        Transform::from_xyz(point.x, base, point.y)
                            .with_rotation(Quat::from_rotation_y(heading + turned)),
                    );
                    self.taken.push((point, 5.5));
                }
            }
        }
    }

    /// The boulders, off what is `around`.
    fn boulders(&mut self, boulders: &LunarBoulders, around: &[Footprint]) {
        if boulders.max == 0 {
            return;
        }
        let shapes: Vec<kit::Made> = (0..moon::BOULDERS)
            .map(|shape| moon::boulder(shape).made(self.assets))
            .collect();
        let placed = place_boulders(self.track, self.terrain, boulders, around);
        for (index, (spot, y, yaw, scale, shape)) in placed.into_iter().enumerate() {
            let lean = |k: u32| (random01(index as u32 * 5 + k) - 0.5) * 0.35;
            shapes[shape as usize].put(
                self.world,
                Transform::from_xyz(spot.x, y, spot.y)
                    .with_rotation(
                        Quat::from_rotation_y(yaw)
                            * Quat::from_rotation_x(lean(90_001))
                            * Quat::from_rotation_z(lean(90_002)),
                    )
                    .with_scale(Vec3::splat(scale)),
            );
            self.taken.push((spot, scale * 2.5));
        }
    }
}

/// Where something `lateral` metres from the centre line at `along` stands,
/// and its frame: X towards the road, Z along it, Y up.
fn beside_road(track: &Track, along: f32, lateral: f32) -> (Vec2, Quat) {
    let index = track.index_at(along);
    let spot = track.offset_point(index, lateral);
    let toward_road = (track.offset_point(index, 0.0) - spot).normalize_or(Vec2::X);
    let x = Vec3::new(toward_road.x, 0.0, toward_road.y);
    (
        spot,
        Quat::from_mat3(&Mat3::from_cols(x, Vec3::Y, x.cross(Vec3::Y))),
    )
}

/// Elevation at which a major landmark at `spot` stands so it is never sunk
/// below the nearest road surface when built on a sloped mountainside.
fn road_level_base(track: &Track, terrain: &Terrain, spot: Vec2) -> f32 {
    let nearest = track.nearest(spot);
    let road_y = track.surface_point(nearest.index, 0.0).y;
    terrain.height(spot).max(road_y)
}

/// Footprints that keep both the area around a landmark and the approaching
/// roadside sightline clear of trees and houses.
fn sightline_clearings(track: &Track, spot: Vec2, radius: f32) -> [Footprint; 3] {
    let nearest = track.nearest(spot);
    let along = track.along(&nearest);
    let center = track.offset_point(nearest.index, 0.0);
    let side_dir = (spot - center).normalize_or(Vec2::X);
    let lateral = side_dir.dot(track.offset_point(nearest.index, 1.0) - center);
    let sign = if lateral >= 0.0 { 1.0 } else { -1.0 };
    let upstream_1 =
        track.offset_point(track.index_at(along - 28.0), sign * (WALL_DISTANCE + 14.0));
    let upstream_2 =
        track.offset_point(track.index_at(along - 56.0), sign * (WALL_DISTANCE + 14.0));
    [(spot, radius), (upstream_1, 24.0), (upstream_2, 22.0)]
}

/// The lowest ground under the corners of a rectangle `half` (x, z) about
/// `spot`, in the frame `rotation`.
fn lowest_ground(terrain: &Terrain, spot: Vec2, rotation: Quat, half: Vec2) -> f32 {
    [
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (0.0, 0.0),
    ]
    .into_iter()
    .map(|(sx, sz)| {
        let corner = rotation * Vec3::new(sx * half.x, 0.0, sz * half.y);
        terrain.height(spot + Vec2::new(corner.x, corner.z))
    })
    .fold(f32::INFINITY, f32::min)
}

fn place_boulders(
    track: &Track,
    terrain: &Terrain,
    boulders: &LunarBoulders,
    occupied: &[Footprint],
) -> Vec<(Vec2, f32, f32, f32, u32)> {
    let mut placed: Vec<(Vec2, f32, f32, f32, u32)> = Vec::new();
    let lap = track.lap_length();
    for seed in 0..2500u32 {
        if placed.len() >= boulders.max {
            break;
        }
        let r = |k: u32| random01(seed * 7 + k + 77_000);
        let position = if boulders.spans.is_empty() {
            let along = r(0) * lap;
            let side = if r(1) < 0.5 { 1.0 } else { -1.0 };
            let lateral = side * BOULDER_NEAR.lerp(BOULDER_FAR, r(2));
            track.offset_point(track.index_at(along), lateral)
        } else {
            let span = boulders.spans[seed as usize % boulders.spans.len()];
            let along = span.from + span.length(lap) * r(0);
            let side = if r(1) < 0.5 { 1.0 } else { -1.0 };
            let lateral = side * BOULDER_NEAR.lerp(BOULDER_FAR, r(2));
            track.offset_point(track.index_at(along), lateral)
        };
        if is_earth_realm(position) {
            continue;
        }
        let nearest = track.nearest(position);
        if nearest.distance < BOULDER_NEAR
            || track.on_other_road(nearest.road, position, |_, _| BOULDER_NEAR)
        {
            continue;
        }
        let height = terrain.height(position);
        if height < SEA_LEVEL + 1.0 || terrain.normal(position).y < 0.72 {
            continue;
        }
        let scale = 0.85 + 1.65 * r(3);
        if occupied
            .iter()
            .any(|&(at, radius)| at.distance(position) < radius + scale * 2.5)
            || placed.iter().any(|&(at, _, _, other_scale, _)| {
                at.distance(position) < (scale + other_scale) * 3.5
            })
        {
            continue;
        }
        let yaw = r(4) * TAU;
        let shape = (seed + (r(5) * 10.0) as u32) % moon::BOULDERS;
        placed.push((position, height - 0.35 * scale, yaw, scale, shape));
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn points(work: kit::Work) -> Vec<Vec3> {
        let mesh = work.solid();
        for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
            let Some(VertexAttributeValues::Float32x3(all)) = mesh.attribute(attribute) else {
                panic!("no {attribute:?}");
            };
            assert!(all.iter().all(|at| Vec3::from(*at).is_finite()));
        }
        let Some(VertexAttributeValues::Float32x3(all)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            unreachable!()
        };
        all.iter().map(|at| Vec3::from(*at)).collect()
    }

    #[test]
    fn its_works_stay_on_the_ground_they_take() {
        let across = |all: &[Vec3]| {
            all.iter()
                .fold(0.0_f32, |far, at| far.max(at.xz().length()))
        };
        type Of = (fn() -> kit::Work, f32, usize);
        let works: [Of; 9] = [
            (earth::observatory, 22.0, 60_000),
            (earth::dish_foot, 16.0, 20_000),
            (earth::dish, 16.0, 40_000),
            (earth::rocket, 22.0, 60_000),
            (earth::hall, 90.0, 20_000),
            (earth::tanks, 17.0, 20_000),
            (moon::lander, 7.0, 20_000),
            (moon::rover, 5.0, 30_000),
            (moon::sheet_of_cells, 6.0, 5_000),
        ];
        for (k, (work, room, most)) in works.into_iter().enumerate() {
            let all = points(work());
            assert!(across(&all) < room, "work {k}: {} m", across(&all));
            assert!(all.len() < most, "work {k}: {} points", all.len());
        }
        for wide in [16.0, 18.0] {
            let all = points(moon::garden(wide));
            // (Its airlock ends at the wall.)
            assert!(across(&all) < wide + 4.0, "{} m", across(&all));
            assert!(all.len() < 60_000, "{} points", all.len());
        }
        for shape in 0..moon::BOULDERS {
            assert!(across(&points(moon::boulder(shape))) < 4.5);
        }
    }

    #[test]
    fn what_spans_the_road_leaves_it_clear() {
        for work in [moon::station, moon::bridge] {
            let all = points(work());
            // (Legs' feet are off it, and nothing hangs low over it.)
            let low = (all.iter())
                .filter(|at| at.x.abs() < WALL_DISTANCE + 0.5)
                .fold(f32::MAX, |low, at| low.min(at.y));
            assert!(low > 8.5, "{low} m over the road");
        }
    }
}
