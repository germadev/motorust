//! What stands round Puerto Alpino ([`Alpine`]), the road circuit over a
//! mountain pass: the village's chalets, its church and its station; red
//! trains, on their own line along the start and on a viaduct over the gorge;
//! cabins on a cable up over the hairpins; the refuge by the lake at the top
//! and the gallery that keeps the snow off the road; and cattle in the
//! meadows on the way down.
//!
//! All of it is made in code, with one material of its own
//! ([`kit`], `alpine.wgsl`) that draws logs, shingles, plaster and masonry.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"alpine": (...)`.

mod gallery;
pub mod kit;
mod railway;
mod village;

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::props::{Footprint, House};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Scenery, Side, Span};
use motorust_engine::world::terrain::{Ground, Terrain};
use motorust_engine::world::themes::Theme;

use gallery::Gallery;
use railway::{Cableway, Line, Railway, Riding, Rolling};

/// A mountain pass, and what people have built on it (see
/// [`crate::game::alpine`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alpine {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub buildings: &'static [Building],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub streets: &'static [Street],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub railways: &'static [Railway],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub cableways: &'static [Cableway],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub galleries: &'static [Gallery],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub herds: &'static [Herd],
    /// Where poles show the road under the snow, either side of it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub snow_poles: &'static [Span],
}

/// Something people built, at `at` (x, z), its front turned so (rad, from +Z
/// to +X).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub kind: Kind,
    pub at: Vec2,
    #[serde(default)]
    pub heading: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Kind {
    Church,
    Station,
    Refuge,
    Barn,
    Fountain,
    Cross,
    Signpost,
}

impl Kind {
    /// How far from its middle it goes (m).
    pub fn reach(self) -> f32 {
        match self {
            Kind::Church => 24.0,
            Kind::Station => 31.0,
            Kind::Refuge => 12.0,
            Kind::Barn => 6.5,
            Kind::Fountain => 3.0,
            Kind::Cross | Kind::Signpost => 1.7,
        }
    }

    fn built(self) -> MeshBuilder {
        match self {
            Kind::Church => village::church(),
            Kind::Station => village::station(),
            Kind::Refuge => village::refuge(),
            Kind::Barn => village::barn(),
            Kind::Fountain => village::fountain(),
            Kind::Cross => village::cross(),
            Kind::Signpost => village::signpost(),
        }
    }
}

/// Chalets in a row along the road, close to it, their fronts to it.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Street {
    pub span: Span,
    pub side: Side,
}

/// How far from the middle of the road a street's chalets stand, how much
/// further back some do, and how far it is from one to the next (m).
const STREET: f32 = 23.5;
const BACK: f32 = 4.0;
const PLOT: f32 = 21.0;

/// A chalet of a street's.
struct Plot {
    at: Transform,
    width: f32,
    depth: f32,
    floors: u32,
    seed: u32,
}

impl Street {
    /// Its chalets, but where any of `buildings` stands.
    fn plots(&self, track: &Track, terrain: &Terrain, buildings: &[Building]) -> Vec<Plot> {
        let long = self.span.length(track.lap_length());
        (0..=(long / PLOT) as u32)
            .filter_map(|k| {
                let seed = self.span.from as u32 * 2 + (self.side == Side::Left) as u32 + 31 * k;
                let random = |n: u32| random01(seed * 9 + n + 400);
                let index = track.index_at(self.span.from + k as f32 * PLOT + 3.0 * random(0));
                let out = self.side.sign() * (STREET + BACK * random(1));
                let at = track.offset_point(index, out);
                let near = |b: &Building| b.at.distance(at) < b.kind.reach().min(16.0) + 9.0;
                if buildings.iter().any(near) {
                    return None;
                }
                let to_the_road = track.offset_point(index, 0.0) - at;
                let turn = to_the_road.x.atan2(to_the_road.y) + 0.24 * (random(2) - 0.5);
                Some(Plot {
                    at: Transform::from_xyz(at.x, terrain.height(at), at.y)
                        .with_rotation(Quat::from_rotation_y(turn)),
                    width: 9.5 + 3.5 * random(3),
                    depth: 7.5 + 1.5 * random(4),
                    floors: 1 + (random(5) < 0.6) as u32,
                    seed,
                })
            })
            .collect()
    }
}

/// Cows in a meadow: `count` of them, `radius` metres round a place
/// `lateral` metres from the middle of the road.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Herd {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
    pub radius: f32,
    pub count: u32,
}

/// How big the cattle are, for a cow, for them to be seen from the road.
const COWS: f32 = 1.2;
/// How far from the middle of the road they keep (m).
const FROM_THE_ROAD: f32 = 15.0;

impl Herd {
    /// Where each of its cows stands.
    fn cows(&self, track: &Track, terrain: &Terrain) -> Vec<Transform> {
        let middle =
            track.offset_point(track.index_at(self.along), self.side.sign() * self.lateral);
        let seed = self.along as u32;
        let mut stand: Vec<Transform> = Vec::new();
        for k in 0..12 * self.count {
            if stand.len() == self.count as usize {
                break;
            }
            let random = |n: u32| random01(seed + 17 * k + n);
            let out = self.radius * random(0).sqrt();
            let at = middle + Vec2::from_angle(TAU * random(1)) * out;
            let near = |other: &Transform| other.translation.xz().distance(at) < 4.0;
            if track.nearest(at).distance < FROM_THE_ROAD
                || terrain.ground(at) != Ground::Grass
                || stand.iter().any(near)
            {
                continue;
            }
            let up = Vec3::Y.lerp(terrain.normal(at), 0.7).normalize();
            stand.push(
                Transform::from_xyz(at.x, terrain.height(at) - 0.03, at.y)
                    .with_rotation(
                        Quat::from_rotation_arc(Vec3::Y, up)
                            * Quat::from_rotation_y(TAU * random(2)),
                    )
                    .with_scale(Vec3::splat(COWS * (0.88 + 0.2 * random(3)))),
            );
        }
        stand
    }
}

/// Where a building stands: on the ground under its middle.
fn stood(terrain: &Terrain, building: &Building) -> Transform {
    Transform::from_xyz(building.at.x, terrain.height(building.at), building.at.y)
        .with_rotation(Quat::from_rotation_y(building.heading))
}

/// How far apart the snow poles are (m), and how far past the walls.
const POLES: f32 = 24.0;
const POLES_PAST: f32 = 1.3;

/// Where the snow poles along `span` stand.
fn poles(track: &Track, terrain: &Terrain, span: Span) -> Vec<Vec3> {
    let long = span.length(track.lap_length());
    (0..(long / POLES) as usize)
        .flat_map(|k| {
            let index = track.index_at(span.from + k as f32 * POLES);
            [-1.0, 1.0].map(|side| {
                let at = track.offset_point(index, side * (track.wall() + POLES_PAST));
                Vec3::new(at.x, terrain.height(at), at.y)
            })
        })
        .collect()
}

/// Moves the trains and the cabins, and has the material of it all.
pub struct AlpinePlugin;

impl Plugin for AlpinePlugin {
    fn build(&self, app: &mut App) {
        kit::plugin(app);
        app.add_systems(Update, (roll, ride));
    }
}

fn roll(time: Res<Time>, mut cars: Query<(&Rolling, &mut Transform)>) {
    for (car, mut transform) in &mut cars {
        *transform = car.at(time.elapsed_secs());
    }
}

fn ride(time: Res<Time>, mut cabins: Query<(&Riding, &mut Transform)>) {
    for (cabin, mut transform) in &mut cabins {
        *transform = cabin.at(time.elapsed_secs());
    }
}

impl Theme for Alpine {
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let mut taken: Vec<Footprint> = Vec::new();
        for building in self.buildings {
            kit::put(
                world,
                assets,
                building.kind.built(),
                stood(terrain, building),
            );
            taken.push((building.at, building.kind.reach() + 1.0));
        }
        for street in self.streets {
            for plot in street.plots(track, terrain, self.buildings) {
                let chalet = village::chalet(plot.width, plot.depth, plot.floors, plot.seed);
                kit::put(world, assets, chalet, plot.at);
                taken.push((plot.at.translation.xz(), 11.0));
            }
        }
        for gallery in self.galleries {
            kit::put(world, assets, gallery.built(track), Transform::default());
            taken.extend(gallery.takes(track));
        }
        for railway in self.railways {
            let line = Arc::new(Line::of(railway));
            kit::put(
                world,
                assets,
                railway::built(&line, terrain),
                Transform::default(),
            );
            for at in line.at.iter().step_by(10) {
                // (No tree through a viaduct, but under it.)
                if at.y - terrain.height(at.xz()) < 22.0 {
                    taken.push((at.xz(), 8.5));
                }
            }
            let cars = [true, false].map(|engine| assets.meshes.add(railway::car(engine).build()));
            for (engine, rolling) in Rolling::on(&line, railway) {
                let mesh = cars[!engine as usize].clone();
                world.spawn((Mesh3d(mesh), kit::Alpine, rolling.at(0.0), rolling));
            }
        }
        for cableway in self.cableways {
            kit::put(world, assets, cableway.built(terrain), Transform::default());
            taken.extend(cableway.takes());
            let line = Arc::new(cableway.line(terrain));
            let cabin = assets.meshes.add(railway::cabin().build());
            for k in 0..cableway.cabins {
                let riding = Riding {
                    line: line.clone(),
                    from: k as f32 / cableway.cabins as f32,
                };
                world.spawn((Mesh3d(cabin.clone()), kit::Alpine, riding.at(0.0), riding));
            }
        }
        if !self.herds.is_empty() {
            let cows: Vec<Handle<Mesh>> = (0..6)
                .map(|k| village::cow(k % 3 != 2, kit::HIDE[k as usize % 3], k))
                .map(|cow| assets.meshes.add(cow.build()))
                .collect();
            let herds = self.herds.iter().flat_map(|herd| herd.cows(track, terrain));
            for (k, at) in herds.enumerate() {
                let kind = (random01(k as u32 * 3 + 7) * 5.99) as usize;
                taken.push((at.translation.xz(), 2.5));
                world.spawn((Mesh3d(cows[kind].clone()), kit::Alpine, at));
            }
        }
        let mut standing = MeshBuilder::default();
        for &span in self.snow_poles {
            for foot in poles(track, terrain, span) {
                standing.join(village::snow_pole(), Transform::from_translation(foot));
            }
        }
        kit::put(world, assets, standing, Transform::default());
        taken
    }

    /// One of the village's chalets where the engine has placed a house.
    fn spawn_house(
        &self,
        world: &mut ChildSpawnerCommands,
        house: &House,
        assets: &mut Assets3d,
    ) -> bool {
        let seed = (house.position.x * 7.0 + house.position.y * 13.0).abs() as u32;
        let chalet = village::chalet(house.width, house.depth, house.floors, seed);
        let at = Transform::from_xyz(house.position.x, house.base - 0.1, house.position.y)
            .with_rotation(Quat::from_rotation_y(house.heading + PI));
        kit::put(world, assets, chalet, at);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every circuit over a mountain pass.
    fn each(check: impl Fn(&Alpine, &Scenery, &Track, &Terrain)) {
        let mut checked = 0;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(pass) = circuit.scenery.themes.get::<Alpine>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            check(pass, &circuit.scenery, &track, &terrain);
            checked += 1;
        }
        assert!(checked > 0);
    }

    #[test]
    fn what_is_built_stands_clear_of_the_road_on_dry_ground() {
        each(|pass, _, track, terrain| {
            for building in pass.buildings {
                let near = track.nearest(building.at).distance;
                // (A station is long, but not towards the road.)
                let reach = match building.kind {
                    Kind::Station => 9.0,
                    kind => kind.reach().min(18.0),
                };
                assert!(near > track.wall() + reach, "{:?}: {near}", building.kind);
                let ground = terrain.height(building.at);
                assert!(
                    ground > terrain.water_level(building.at),
                    "{:?}",
                    building.kind
                );
                // Level enough for what goes down under its walls.
                let out = (building.kind.reach() * 0.4).min(9.0);
                for k in 0..8 {
                    let at = building.at + Vec2::from_angle(TAU * k as f32 / 8.0) * out;
                    let step = (terrain.height(at) - ground).abs();
                    assert!(step < 2.4, "{:?} at {}: {step}", building.kind, building.at);
                }
            }
        });
    }

    #[test]
    fn a_street_s_chalets_stand_beside_the_road_and_apart() {
        each(|pass, _, track, terrain| {
            let plots: Vec<Plot> = (pass.streets.iter())
                .flat_map(|street| street.plots(track, terrain, pass.buildings))
                .collect();
            assert!(plots.len() > 15, "{}", plots.len());
            for (k, plot) in plots.iter().enumerate() {
                let at = plot.at.translation;
                // To the edge of its balcony's roof.
                let near = track.nearest(at.xz()).distance - plot.depth / 2.0 - 2.1;
                assert!(near > track.wall() + 3.0, "{at}: {near}");
                assert!(at.y > terrain.water_level(at.xz()) + 1.0, "{at}");
                let front = plot.at.transform_point(Vec3::Z);
                assert!(track.nearest(front.xz()).distance < track.nearest(at.xz()).distance);
                for x in [-1.0, 1.0] {
                    for z in [-1.0, 1.0] {
                        let corner = Vec3::new(x * plot.width, 0.0, z * plot.depth) / 2.0;
                        let corner = plot.at.transform_point(corner);
                        let step = (terrain.height(corner.xz()) - at.y).abs();
                        assert!(step < 2.0, "{at}: {step}");
                    }
                }
                for other in &plots[k + 1..] {
                    assert!(other.at.translation.distance(at) > 14.0, "{at}");
                }
            }
        });
    }

    #[test]
    fn trains_come_from_inside_a_mountain_and_go_into_one_clear_of_the_road() {
        each(|pass, _, track, terrain| {
            for railway in pass.railways {
                let line = Line::of(railway);
                let [(covered, open), (covered_again, open_again)] = line.mouths(terrain);
                let last = line.at.len() - 1;
                // A whole car, at least, is inside before the rock ends.
                assert!(
                    covered >= 12 && covered_again + 12 <= last,
                    "{covered} {covered_again} of {last}"
                );
                assert!(open - covered < 60 && covered_again - open_again < 60);
                for (k, at) in line.at.iter().enumerate() {
                    let near = track.nearest(at.xz());
                    let road = track.surface_point(near.index, 0.0).y;
                    let clear = near.distance > track.wall() + 6.0 || (at.y - road).abs() > 12.0;
                    assert!(clear, "at {k} m, {at}: {} m from the road", near.distance);
                    if (open..=open_again).contains(&k) {
                        let over = at.y - terrain.height(at.xz());
                        assert!(over > -0.4, "at {k} m, {at}: {over}");
                    }
                }
                // No steeper than a train climbs.
                for ends in line.at.windows(20) {
                    assert!((ends[19].y - ends[0].y).abs() < 19.0 * 0.05);
                }
            }
        });
    }

    #[test]
    fn one_train_after_another_goes_the_length_of_its_line() {
        each(|pass, _, _, _| {
            for railway in pass.railways {
                let line = Arc::new(Line::of(railway));
                let cars = Rolling::on(&line, railway);
                assert!(cars.iter().filter(|(engine, _)| *engine).count() * 5 == cars.len());
                for now in (0..200).map(|k| k as f32 * 1.7 + 50.0) {
                    let at: Vec<Vec3> = cars
                        .iter()
                        .map(|(_, car)| car.at(now).translation)
                        .collect();
                    for (k, a) in at.iter().enumerate() {
                        for b in &at[k + 1..] {
                            let apart = a.distance(*b);
                            // (Those inside the mountain wait in one place.)
                            assert!(
                                apart > 15.0 || a.y < line.at[0].y - 20.0,
                                "{now} s: {apart}"
                            );
                        }
                    }
                }
            }
        });
    }

    #[test]
    fn cabins_ride_well_over_the_road_and_the_ground() {
        each(|pass, _, track, terrain| {
            for cableway in pass.cableways {
                let line = cableway.line(terrain);
                for at in &line.at {
                    let bottom = at.y - 3.5;
                    let near = track.nearest(at.xz());
                    if near.distance < track.wall() + 3.0 {
                        let over = bottom - track.surface_point(near.index, near.lateral).y;
                        assert!(over > 5.5, "{at}: {over} m over the road");
                    }
                    let over = bottom - terrain.height(at.xz());
                    let ends = [cableway.masts[0], cableway.masts[cableway.masts.len() - 1]];
                    let home = ends.iter().any(|end| end.0.distance(at.xz()) < 25.0);
                    assert!(
                        over > if home { 0.0 } else { 2.0 },
                        "{at}: {over} m over the ground"
                    );
                }
                for &(mast, _) in cableway.masts {
                    assert!(track.nearest(mast).distance > track.wall() + 5.0, "{mast}");
                }
            }
        });
    }

    #[test]
    fn the_gallery_leaves_the_road_and_the_air_over_it_free() {
        each(|pass, _, track, _| {
            for gallery in pass.galleries {
                let mesh = gallery.built(track).build();
                let points = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .and_then(|p| p.as_float3());
                for &point in points.expect("it has points") {
                    let near = track.nearest(Vec3::from(point).xz());
                    let over = point[1] - track.surface_point(near.index, 0.0).y;
                    let free = near.distance > track.wall() || over > 5.0;
                    assert!(free, "{point:?}: {over} m over the road");
                }
            }
        });
    }

    #[test]
    fn herds_find_their_grass() {
        each(|pass, _, track, terrain| {
            for herd in pass.herds {
                let cows = herd.cows(track, terrain);
                assert_eq!(cows.len(), herd.count as usize, "at {} m", herd.along);
                for cow in cows {
                    let at = cow.translation.xz();
                    assert!(track.nearest(at).distance >= FROM_THE_ROAD);
                    assert!(cow.translation.y > terrain.water_level(at));
                }
            }
        });
    }

    #[test]
    fn a_tarn_lies_level_in_its_shores_beside_the_road() {
        each(|_, scenery, track, terrain| {
            assert!(!scenery.tarns.is_empty());
            for tarn in scenery.tarns {
                let middle = tarn.shore.iter().sum::<Vec2>() / tarn.shore.len() as f32;
                assert_eq!(terrain.water_level(middle), tarn.level);
                assert!(terrain.height(middle) < tarn.level - 1.0);
                for (k, &a) in tarn.shore.iter().enumerate() {
                    let b = tarn.shore[(k + 1) % tarn.shore.len()];
                    let shore = a.midpoint(b);
                    let out = shore + (shore - middle).normalize() * 9.0;
                    assert!(
                        terrain.height(out) > tarn.level,
                        "{out}: {}",
                        terrain.height(out)
                    );
                    let near = track.nearest(shore);
                    assert!(near.distance > track.wall() + 3.0, "{shore}");
                }
            }
        });
    }

    #[test]
    fn it_all_costs_little_to_draw() {
        let triangles = |mesh: MeshBuilder| mesh.build().indices().map_or(0, |i| i.len() / 3);
        for kind in [
            Kind::Church,
            Kind::Station,
            Kind::Refuge,
            Kind::Barn,
            Kind::Fountain,
        ] {
            let count = triangles(kind.built());
            assert!(count < 8000, "{kind:?}: {count}");
        }
        for floors in 1..=2 {
            let count = triangles(village::chalet(13.0, 9.0, floors, 3));
            assert!(count < 5000, "a chalet: {count}");
        }
        for (name, mesh, most) in [
            ("a cow", village::cow(true, kit::HIDE[0], 0), 1500),
            ("an engine", railway::car(true), 1500),
            ("a coach", railway::car(false), 1500),
            ("a cabin", railway::cabin(), 200),
            ("a pole", village::snow_pole(), 120),
        ] {
            let count = triangles(mesh);
            assert!(count < most, "{name}: {count}");
        }
        each(|pass, _, track, terrain| {
            for railway in pass.railways {
                let count = triangles(railway::built(&Line::of(railway), terrain));
                assert!(count < 60_000, "a railway: {count}");
            }
            for gallery in pass.galleries {
                assert!(triangles(gallery.built(track)) < 12_000);
            }
        });
    }
}
