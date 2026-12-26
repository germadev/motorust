//! What stands round Atlantis ([`Atlantis`]), the hover bikes' circuit down a
//! whirlpool to a drowned city and back out of the sea. All of it is made
//! here, in code: what its people built ([`city`]), what is older than they
//! and what has sunk there ([`ruins`]), what grows on the floor ([`reef`])
//! and what swims over it ([`life`]), in materials of its own ([`looks`]).
//!
//! The sea's surface, its whirlpool, the haze of the water, the light its
//! ripples throw and its floor are the engine's (`motorust_engine::world::deep`
//! and `motorust_engine::camera::dapple`).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"atlantis": (...)`.

mod city;
mod life;
mod looks;
mod reef;
mod ruins;

use std::collections::HashMap;
use std::f32::consts::PI;

use bevy::light::NotShadowCaster;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use life::{Beast, Shoal};
use looks::Look;
use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::deep::{Drowned, Surface};
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Row, Scenery, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

/// A city under the sea, round a circuit.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Atlantis {
    /// The platforms of its harbour.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub quays: &'static [Quay],
    /// The bubbles of air the track goes through.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub bubbles: &'static [Bubble],
    /// Those the city lives in.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub domes: &'static [Dome],
    /// Its towers, out in the water.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub towers: &'static [Grown],
    /// Its houses, out of its domes.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub houses: &'static [Grown],
    /// Its palaces.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub palaces: &'static [Palace],
    /// The boats moored in its harbour.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub boats: &'static [Boat],
    /// The sea horses of stone that guard its ways, its drowned temples, and
    /// what has sunk: galleons and submarines.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub guardians: &'static [Spot],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub temples: &'static [Spot],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub wrecks: &'static [Spot],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub submarines: &'static [Spot],
    /// What grows on the floor: rocks, coral, kelp and giant clams; and in
    /// the deep, its chimneys and the plants that shine.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rocks: &'static [Grown],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub clams: &'static [Grown],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub vents: &'static [Grown],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub shining: &'static [Grown],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub corals: &'static [Grown],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub kelp: &'static [Grown],
    /// Arches over the track, one every so many metres.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub arches: &'static [Along],
    /// The way in through the water, `along` the lap: a great shell of light
    /// standing round the track, to be seen from across the whirlpool.
    #[serde(default)]
    pub gate: Option<f32>,
    /// Pearls of light along both its edges.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pearls: &'static [Along],
    /// Columns under it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub columns: &'static [Along],
    /// Shafts of light, down from the surface, either side of it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub shafts: &'static [Along],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub shoals: &'static [Shoal],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub beasts: &'static [Beast],
}

/// A round platform of its harbour, `height` metres up, on the terrace of
/// land just under it.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quay {
    pub center: Vec2,
    pub radius: f32,
    pub height: f32,
}

/// A bubble of air `radius` metres round, its middle over the track `along`
/// the lap.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bubble {
    pub along: f32,
    pub radius: f32,
}

/// A dome on the sea's floor, its middle `lateral` metres to the left of the
/// track, with so many towers in it.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dome {
    pub along: f32,
    pub lateral: f32,
    pub radius: f32,
    pub towers: u32,
}

/// Things in a row, no two alike, so big (their height, m) and up to `wander`
/// metres farther out than it says.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grown {
    pub row: Row,
    pub size: (f32, f32),
    #[serde(default)]
    pub wander: f32,
}

/// Something every so many metres of a stretch of the track.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Along {
    pub span: Span,
    pub every: f32,
}

/// A palace, its middle `lateral` metres to the left of the track, so high
/// (m).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palace {
    pub along: f32,
    pub lateral: f32,
    pub height: f32,
}

/// Something big on the floor, its middle `lateral` metres to the left of the
/// track, so big (its height or its length, m), looking at the track but for
/// a `turn` (degrees).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spot {
    pub along: f32,
    pub lateral: f32,
    pub size: f32,
    #[serde(default)]
    pub turn: f32,
}

/// A boat on the water at `at` (x, z), heading so (rad).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boat {
    pub at: Vec2,
    pub heading: f32,
}

/// The light in its windows and its pearls, and the glass and the shafts of
/// light, as much as each adds to what is behind (linear).
const WARM: Color = Color::srgb(1.0, 0.77, 0.42);
const COOL: Color = Color::srgb(0.6, 0.95, 0.95);
const GLASS: Color = Color::linear_rgb(0.03, 0.1, 0.105);
const SHAFT: Color = Color::linear_rgb(0.085, 0.2, 0.19);
/// How big a piece of the sea's floor is drawn as one (m).
const PLOT: f32 = 260.0;
/// Which way what sways does, and how fast (rad/s).
const CURRENT: Vec4 = Vec4::new(0.93, 0.0, 0.37, 1.1);

/// What is built on one plot: what is solid, what glows warm and cool, what
/// sways, dark and lit of its own, and the glass and the shafts of light,
/// that only add to what is behind them.
#[derive(Default)]
struct Plot {
    solid: MeshBuilder,
    warm: MeshBuilder,
    cool: MeshBuilder,
    leafy: MeshBuilder,
    shining: MeshBuilder,
    glass: MeshBuilder,
    shafts: MeshBuilder,
}

/// All that is built, plot by plot, and the ground it takes.
struct Yard<'a> {
    track: &'a Track,
    terrain: &'a Terrain,
    /// The sea's surface, down its whirlpool too.
    sea: Surface,
    surface: f32,
    plots: HashMap<(i32, i32), Plot>,
    taken: Vec<Footprint>,
}

impl Yard<'_> {
    fn plot(&mut self, at: Vec3) -> &mut Plot {
        let key = (at.xz() / PLOT).round();
        self.plots.entry((key.x as i32, key.y as i32)).or_default()
    }

    /// The foot of what stands `lateral` metres to the left of the track.
    fn foot(&self, along: f32, lateral: f32) -> Vec3 {
        let point = (self.track).offset_point(self.track.index_at(along), lateral);
        self.on_the_floor(point)
    }

    fn on_the_floor(&self, point: Vec2) -> Vec3 {
        point.extend(self.terrain.height(point)).xzy()
    }

    /// Whether nothing `wide` metres round `point` is in any road's way.
    fn clear(&self, point: Vec2, wide: f32) -> bool {
        self.track.nearest(point).distance > self.track.wall() + wide + 1.0
    }

    /// Which way the track goes at point `index`, on the flat.
    fn ahead(&self, index: usize) -> Vec3 {
        let next = (index + 1) % self.track.sample_count();
        let way = self.track.offset_point(next, 0.0) - self.track.offset_point(index, 0.0);
        Vec3::new(way.x, 0.0, way.y).normalize_or(Vec3::X)
    }

    /// The points of the lap at every so many metres of a stretch.
    fn each(&self, along: &Along) -> Vec<usize> {
        let count = (along.span.length(self.track.lap_length()) / along.every) as usize;
        (0..count)
            .map(|k| (self.track).index_at(along.span.from + (k as f32 + 0.5) * along.every))
            .collect()
    }

    /// How deep the water is over `at` (m).
    fn depth(&self, at: Vec3) -> f32 {
        self.sea.height(self.track, at.xz()) - at.y
    }

    /// Where what grows in a row does, how big, and a number of its own.
    fn grown(&self, grown: &Grown) -> Vec<(Vec3, f32, u32)> {
        let row = &grown.row;
        let seed = row.span.from as u32 * 3 + (row.side.sign() > 0.0) as u32 * 977;
        (row_points(self.track, row).into_iter().enumerate())
            .map(|(k, (index, point))| {
                let seed = seed + 31 * k as u32;
                let away = (point - self.track.offset_point(index, 0.0)).normalize_or_zero();
                let point = point + away * grown.wander * random01(seed);
                let size = grown.size.0.lerp(grown.size.1, random01(seed + 1));
                (self.on_the_floor(point), size, seed + 2)
            })
            .collect()
    }

    /// A shaft of light from the surface down, by the track at `index`.
    fn shaft(&mut self, index: usize, number: u32) {
        let random = |n: u32| random01(number * 23 + index as u32 + n);
        let side = if number.is_multiple_of(2) { 1.0 } else { -1.0 };
        let lateral = side * (self.track.wall() + 6.0 + 70.0 * random(0));
        let foot = self.on_the_floor(self.track.offset_point(index, lateral));
        // (None where the whirlpool draws the sea down.)
        let deep = self.depth(foot);
        if deep < (self.surface - foot.y - 1.0).max(12.0) {
            return;
        }
        // (All one way, as the sun's.)
        let top =
            foot.with_y(self.surface - 0.5) + Vec3::new(-0.34, 0.0, 0.2) * (self.surface - foot.y);
        let wide = 4.0 + 8.0 * random(1);
        let plot = self.plot(foot);
        for turn in 0..3 {
            let across = Vec2::from_angle(PI * (turn as f32 + random(2)) / 3.0);
            let across = Vec3::new(across.x, 0.0, across.y);
            let corner = |x: f32, down: f32| {
                let half = wide * (1.0 + 0.6 * down);
                (top.lerp(foot, down) + across * x * half, Vec2::new(x, down))
            };
            plot.shafts.quad(
                [
                    corner(-1.0, 0.0),
                    corner(1.0, 0.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                across.cross(Vec3::Y),
                SHAFT,
            );
        }
    }
}

/// Gives what is Atlantis' its materials, and moves what goes round.
pub struct AtlantisPlugin;

impl Plugin for AtlantisPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(looks::plugin)
            .add_systems(Update, life::go_round);
    }
}

/// Where each corner of a mesh is.
fn corners(mesh: &Mesh) -> Option<&[[f32; 3]]> {
    match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(corners)) => Some(corners),
        _ => None,
    }
}

/// Everything that stands still, built.
fn built<'a>(
    track: &'a Track,
    terrain: &'a Terrain,
    scenery: &Scenery,
    city: &Atlantis,
) -> Yard<'a> {
    let sea = Surface::over(track, scenery).expect("a city under the sea has a sea over it");
    let surface = sea.level();
    let mut yard = Yard {
        track,
        terrain,
        sea,
        surface,
        plots: HashMap::new(),
        taken: Vec::new(),
    };
    city.quays.iter().for_each(|quay| yard.quay(quay));
    city.boats.iter().for_each(|boat| yard.boat(boat));
    city.bubbles.iter().for_each(|bubble| yard.bubble(bubble));
    city.domes.iter().for_each(|dome| yard.dome(dome));
    city.palaces.iter().for_each(|palace| yard.palace(palace));
    city.temples.iter().for_each(|spot| yard.temple(spot));
    city.guardians.iter().for_each(|spot| yard.guardian(spot));
    city.wrecks.iter().for_each(|spot| yard.wreck(spot));
    city.submarines.iter().for_each(|spot| yard.submarine(spot));
    // What is built and grown in rows, each clear of what was before it: how
    // wide it is for its height, whether it is of the floor of the sea (none
    // of it in the harbour, over the water), and whether what comes after it
    // keeps clear of it.
    type Put = fn(&mut Yard, Vec3, f32, u32);
    let rows: [(&[Grown], f32, bool, bool, Put); 8] = [
        (city.towers, 0.25, false, true, |yard, at, tall, seed| {
            yard.tower(at - 0.03 * tall * Vec3::Y, tall, 1.0, random01(seed));
        }),
        (city.houses, 0.95, false, true, |yard, at, tall, seed| {
            let turn = std::f32::consts::TAU * random01(seed + 1);
            yard.house(at - 0.1 * tall * Vec3::Y, tall, turn, random01(seed));
        }),
        (city.rocks, 1.1, true, true, |yard, at, tall, seed| {
            yard.rock(at, tall, seed)
        }),
        (city.vents, 0.5, true, true, |yard, at, tall, seed| {
            yard.vent(at, tall, seed)
        }),
        (city.clams, 1.2, true, true, |yard, at, tall, seed| {
            yard.clam(at, tall, seed)
        }),
        (city.shining, 0.6, true, false, |yard, at, tall, seed| {
            yard.shining(at, tall, seed)
        }),
        (city.corals, 0.8, true, false, |yard, at, tall, seed| {
            yard.coral(at, tall, seed)
        }),
        (city.kelp, 0.4, true, false, |yard, at, tall, seed| {
            yard.weed(at, tall, seed)
        }),
    ];
    for (rows, wide, deep, stands, put) in rows {
        for (at, tall, seed) in rows
            .iter()
            .flat_map(|row| yard.grown(row))
            .collect::<Vec<_>>()
        {
            let water = yard.depth(at) - 3.0;
            let tall = if deep { tall.min(water) } else { tall };
            let far = wide * tall;
            let free =
                (yard.taken.iter()).all(|(middle, taken)| middle.distance(at.xz()) > taken + far);
            if tall < 1.0 || !free || !yard.clear(at.xz(), far) {
                continue;
            }
            put(&mut yard, at, tall, seed);
            if stands {
                yard.taken.push((at.xz(), far));
            }
        }
    }
    for along in city.arches {
        yard.each(along)
            .into_iter()
            .for_each(|index| yard.arch(index));
    }
    if let Some(along) = city.gate {
        yard.gate(track.index_at(along));
    }
    for along in city.pearls {
        yard.each(along)
            .into_iter()
            .for_each(|index| yard.pearls(index));
    }
    for along in city.columns {
        yard.each(along)
            .into_iter()
            .for_each(|index| yard.columns(index));
    }
    for along in city.shafts {
        for (number, index) in yard.each(along).into_iter().enumerate() {
            yard.shaft(index, number as u32);
        }
    }
    yard
}

impl Theme for Atlantis {
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let yard = built(track, terrain, scenery, self);
        let mut glowing = |light: Color, glow: f32| {
            assets.materials.add(StandardMaterial {
                emissive: light.to_linear() * glow,
                perceptual_roughness: 0.3,
                ..default()
            })
        };
        let (warm, cool) = (glowing(WARM, 2.2), glowing(COOL, 1.8));
        let sways = |glow: f32| Look::Moving {
            swing: CURRENT,
            glow,
        };
        // (Not drawn while the water over it hides it all.)
        let sea = &yard.sea;
        let drowned = |mesh: &Mesh| {
            corners(mesh).is_some_and(|corners| {
                (corners.iter()).all(|&corner| sea.hides(Vec3::from(corner)))
            })
        };
        for plot in yard.plots.into_values() {
            for (mesh, material) in [(plot.warm, &warm), (plot.cool, &cool)] {
                if !mesh.is_empty() {
                    let mesh = mesh.build();
                    let hidden = drowned(&mesh);
                    let mut drawn = world.spawn((
                        Mesh3d(assets.meshes.add(mesh)),
                        MeshMaterial3d(material.clone()),
                        NotShadowCaster,
                    ));
                    if hidden {
                        drawn.insert(Drowned);
                    }
                }
            }
            for (mesh, look) in [
                (plot.solid, Look::Built),
                (plot.leafy, sways(0.0)),
                (plot.shining, sways(1.0)),
                (plot.glass, Look::Glass),
                (plot.shafts, Look::Shafts),
            ] {
                if mesh.is_empty() {
                    continue;
                }
                let mesh = mesh.build();
                let hidden = drowned(&mesh);
                let mut drawn = world.spawn((Mesh3d(assets.meshes.add(mesh)), look));
                if hidden {
                    drawn.insert(Drowned);
                }
                if look != Look::Built {
                    drawn.insert(NotShadowCaster);
                }
            }
        }
        for shoal in self.shoals {
            life::spawn_shoal(world, assets, shoal);
        }
        for beast in self.beasts {
            life::spawn_beast(world, assets, beast);
        }
        yard.taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every circuit with a city under the sea.
    fn each(check: impl Fn(&Atlantis, &Scenery, &Track, &Terrain)) {
        let mut checked = 0;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(city) = circuit.scenery.themes.get::<Atlantis>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            check(city, &circuit.scenery, &track, &terrain);
            checked += 1;
        }
        assert!(checked > 0);
    }

    fn points(mesh: MeshBuilder) -> Vec<Vec3> {
        if mesh.is_empty() {
            return Vec::new();
        }
        let mesh = mesh.build();
        let corners = corners(&mesh).expect("a mesh has positions");
        corners.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn nothing_solid_of_the_city_is_in_the_bikes_way() {
        each(|city, scenery, track, terrain| {
            let yard = built(track, terrain, scenery, city);
            let (mut many, mut wrong) = (0, Vec::new());
            for plot in yard.plots.into_values() {
                for mesh in [plot.solid, plot.warm, plot.cool, plot.leafy, plot.shining] {
                    for point in points(mesh) {
                        many += 1;
                        let on = track.nearest_at(point.xz(), point.y);
                        let over = point.y - track.height_beside(&on);
                        if on.distance < track.wall() + 0.2 && (0.2..10.0).contains(&over) {
                            wrong.push((on.index as f32 * track.step_length(), over, on.distance));
                        }
                    }
                }
            }
            assert!(many > 50_000, "{many}");
            wrong.sort_by(|a: &(f32, f32, f32), b| a.0.total_cmp(&b.0));
            wrong.dedup_by(|a, b| (a.0 - b.0).abs() < 10.0);
            assert!(
                wrong.is_empty(),
                "{} points: {:?}",
                wrong.len(),
                &wrong[..12.min(wrong.len())]
            );
        });
    }

    #[test]
    fn most_of_the_city_is_left_out_from_over_the_water() {
        each(|city, scenery, track, terrain| {
            let yard = built(track, terrain, scenery, city);
            let (mut all, mut left_out) = (0, 0);
            for plot in yard.plots.into_values() {
                for mesh in [plot.solid, plot.leafy, plot.shining, plot.glass] {
                    let points = points(mesh);
                    all += points.len();
                    if points.iter().all(|&point| yard.sea.hides(point)) {
                        left_out += points.len();
                    }
                }
            }
            assert!(
                left_out as f32 > 0.6 * all as f32,
                "{left_out} of {all} corners"
            );
        });
    }

    #[test]
    fn its_domes_stand_clear_of_the_track_and_under_the_water() {
        each(|city, scenery, track, terrain| {
            let surface = scenery.sunken.expect("under the sea").surface;
            for dome in city.domes {
                let at = track.offset_point(track.index_at(dome.along), dome.lateral);
                let near = track.nearest(at).distance;
                let wide = 1.2 * dome.radius;
                assert!(near > track.wall() + wide, "{}: {near}", dome.along);
                let top = terrain.height(at) + 1.3 * dome.radius;
                assert!(top < surface - 2.0, "{}: {top}", dome.along);
            }
        });
    }

    #[test]
    fn what_swims_goes_round_nose_ahead_in_the_water_out_of_the_way() {
        each(|city, scenery, track, terrain| {
            let surface = scenery.sunken.expect("under the sea").surface;
            assert!(!city.shoals.is_empty() && !city.beasts.is_empty());
            // (Each with how far round its middle it reaches.)
            let shoals = (city.shoals.iter()).map(|of| (life::Circling::from(of), of.every, 4.0));
            let beasts =
                (city.beasts.iter()).map(|of| (life::Circling::from(of), of.every, 0.4 * of.size));
            for (route, every, wide) in shoals.chain(beasts) {
                for k in 0..24 {
                    let now = every.abs() * k as f32 / 24.0;
                    let (at, soon) = (route.at(now), route.at(now + 0.05));
                    let way = (soon.translation - at.translation).normalize();
                    let nose = at.transform_point(Vec3::Z) - at.translation;
                    assert!(nose.dot(way) > 0.85, "{nose} {way}");
                    let point = at.translation;
                    let floor = terrain.height(point.xz());
                    assert!(
                        point.y > floor + 0.4 * wide && point.y < surface - 1.0 - wide,
                        "{point}: {floor}"
                    );
                    let on = track.nearest(point.xz());
                    let over = point.y - track.height_beside(&on);
                    assert!(
                        on.distance > track.wall() + 2.0 + wide
                            || !(-6.0..10.0 + wide).contains(&over),
                        "{point}: {over} m over the track"
                    );
                }
            }
        });
    }
}
