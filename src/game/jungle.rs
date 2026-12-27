//! What stands round Selva del Jaguar ([`Jungle`]), the motocross circuit
//! through a rainforest and the stone city it has grown over: the great
//! pyramid the lap goes up through and leaps off, the ball court round its
//! start, a white causeway, temples, stones with their kings, the jaguar's
//! face, a village of thatch, and the forest itself.
//!
//! All of it is made in code, with one material of its own
//! ([`kit`], `jungle.wgsl`) that draws limestone and its moss, glyphs,
//! thatch, bark and leaves.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"jungle": (...)`.

mod carving;
mod city;
pub mod kit;
mod plants;

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Scenery, Side, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

use city::{Court, Pyramid};
use plants::Plant;

use super::forest::{Grove, planted};

/// A rainforest, and the city in it (see [`crate::game::jungle`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Jungle {
    #[serde(default)]
    pub pyramid: Option<Pyramid>,
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub courts: &'static [Court],
    /// Where the track is a white causeway, between borders of stone.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub causeways: &'static [Span],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub buildings: &'static [Building],
    /// The same, by the track: rows of them, their fronts to it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rows: &'static [Row],
    /// Where a fig has grown over the track (m along the lap).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub root_gates: &'static [f32],
    /// Where a gate of stone stands over the track (m along the lap).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub gates: &'static [f32],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub canoes: &'static [(Vec2, f32)],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub groves: &'static [Grove<Plant>],
}

/// Something built, `lateral` metres from the middle of the track (to the
/// left, above 0) at `along`, its front to the track but for `turn` (rad).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub kind: Kind,
    pub along: f32,
    pub lateral: f32,
    #[serde(default)]
    pub turn: f32,
    #[serde(default = "one")]
    pub scale: f32,
}

fn one() -> f32 {
    1.0
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub kind: Kind,
    pub span: Span,
    pub side: Side,
    pub lateral: f32,
    pub every: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Kind {
    Temple,
    Palace,
    Observatory,
    Stela,
    Jaguar,
    Arch,
    Hut,
    Stall,
}

impl Kind {
    #[cfg(test)]
    const ALL: [Kind; 8] = [
        Kind::Temple,
        Kind::Palace,
        Kind::Observatory,
        Kind::Stela,
        Kind::Jaguar,
        Kind::Arch,
        Kind::Hut,
        Kind::Stall,
    ];

    /// How far from its middle it goes (m), and to its front.
    pub fn reach(self) -> (f32, f32) {
        match self {
            Kind::Temple => (20.9, 18.6),
            Kind::Palace => (28.2, 14.6),
            Kind::Observatory => (20.1, 18.7),
            Kind::Stela => (3.2, 3.3),
            Kind::Jaguar => (5.4, 2.4),
            Kind::Arch => (9.4, 3.4),
            Kind::Hut => (6.6, 3.4),
            Kind::Stall => (2.6, 1.6),
        }
    }

    fn built(self, seed: u32) -> MeshBuilder {
        match self {
            Kind::Temple => city::temple(seed),
            Kind::Palace => city::palace(),
            Kind::Observatory => city::observatory(),
            Kind::Stela => city::stela(seed),
            Kind::Jaguar => carving::jaguar(),
            Kind::Arch => city::arch(),
            Kind::Hut => city::hut(seed),
            Kind::Stall => city::stall(seed),
        }
    }
}

impl Building {
    fn stood(&self, track: &Track, terrain: &Terrain) -> Transform {
        let index = track.index_at(self.along);
        let at = track.offset_point(index, self.lateral);
        let to_it = track.offset_point(index, 0.0) - at;
        Transform::from_xyz(at.x, terrain.height(at), at.y)
            .with_rotation(Quat::from_rotation_y(to_it.x.atan2(to_it.y) + self.turn))
            .with_scale(Vec3::splat(self.scale))
    }
}

impl Row {
    fn buildings(&self, lap: f32) -> Vec<Building> {
        let count = (self.span.length(lap) / self.every) as u32;
        (0..=count)
            .map(|k| {
                let random = |n: u32| random01(self.span.from as u32 + 41 * k + n);
                Building {
                    kind: self.kind,
                    along: self.span.from + self.every * (k as f32 + 0.16 * random(0)),
                    lateral: self.side.sign() * (self.lateral + 0.9 * random(1)),
                    turn: 0.3 * (random(2) - 0.5),
                    scale: 0.92 + 0.16 * random(3),
                }
            })
            .collect()
    }
}

impl Jungle {
    /// Whether what it builds stands along both sides of the track there, in
    /// place of its walls: a court's, a causeway's border, or its pyramid.
    #[cfg(test)]
    pub fn walls(&self, along: f32, lap: f32) -> bool {
        let courts = self.courts.iter().map(|court| court.span);
        let pyramid = (self.pyramid.iter()).map(|it| Span {
            from: it.from,
            to: it.to,
        });
        (courts.chain(self.causeways.iter().copied()).chain(pyramid))
            .any(|span| span.contains(along, lap))
    }

    /// Everything built by the track, the rows' too.
    fn all_buildings(&self, lap: f32) -> Vec<Building> {
        (self.buildings.iter().copied())
            .chain(self.rows.iter().flat_map(|row| row.buildings(lap)))
            .collect()
    }

    /// The room what is built takes.
    fn taken(&self, track: &Track) -> Vec<Footprint> {
        let lap = track.lap_length();
        let mut taken: Vec<Footprint> = Vec::new();
        for building in self.all_buildings(lap) {
            let at = track.offset_point(track.index_at(building.along), building.lateral);
            taken.push((at, building.kind.reach().0 * building.scale + 1.0));
        }
        if let Some(pyramid) = &self.pyramid {
            taken.extend(pyramid.takes(track));
        }
        for court in self.courts {
            let long = court.span.length(lap);
            for k in 0..=(long / 9.0) as usize {
                let index = track.index_at(court.span.from + 9.0 * k as f32);
                for side in [-1.0, 1.0] {
                    taken.push((track.offset_point(index, side * (city::COURT + 6.5)), 9.0));
                }
            }
        }
        for &along in self.root_gates.iter().chain(self.gates) {
            for side in [-1.0, 1.0] {
                let at = track.offset_point(track.index_at(along), side * (track.wall() + 6.0));
                taken.push((at, 6.5));
            }
        }
        taken
    }
}

/// Has the materials of it all, and of every forest (see [`super::forest`]).
pub struct JunglePlugin;

impl Plugin for JunglePlugin {
    fn build(&self, app: &mut App) {
        kit::plugin(app);
        super::forest::looks::plugin(app);
    }
}

impl Theme for Jungle {
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let mut taken = self.taken(track);
        for (k, building) in self.all_buildings(track.lap_length()).iter().enumerate() {
            let mesh = building.kind.built(k as u32 * 7);
            kit::put(world, assets, mesh, building.stood(track, terrain));
        }
        let whole = Transform::default();
        if let Some(pyramid) = &self.pyramid {
            kit::put(world, assets, pyramid.built(track, terrain), whole);
        }
        for court in self.courts {
            kit::put(world, assets, court.built(track), whole);
        }
        for &span in self.causeways {
            kit::put(world, assets, city::causeway(track, terrain, span), whole);
        }
        for &along in self.root_gates {
            let gate = plants::root_gate(track, terrain, along);
            kit::put(world, assets, gate, whole);
        }
        for &along in self.gates {
            let gate = city::gate(track, terrain, along);
            kit::put(world, assets, gate, whole);
        }
        for &(at, heading) in self.canoes {
            let afloat = Transform::from_xyz(at.x, terrain.water_level(at) + 0.12, at.y)
                .with_rotation(Quat::from_rotation_y(heading));
            kit::put(world, assets, city::canoe(), afloat);
        }
        planted(
            world,
            track,
            (terrain, None),
            self.groves,
            (&mut taken, &[]),
            assets,
        );
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    /// Every circuit through a rainforest.
    fn each(check: impl Fn(&Jungle, &Track, &Terrain)) {
        let mut checked = 0;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(jungle) = circuit.scenery.themes.get::<Jungle>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            check(jungle, &track, &terrain);
            checked += 1;
        }
        assert!(checked > 0);
    }

    /// How far over the track, at least, who rides it needs clear (m).
    const CLEAR: f32 = 6.0;

    /// Nothing of `points` in the way of who rides, but for the ground.
    fn assert_clear(track: &Track, points: &[Vec3], what: &str) {
        for point in points {
            let nearest = track.nearest(point.xz());
            if nearest.distance > track.wall() {
                continue;
            }
            let road = track.surface_point(nearest.index, 0.0).y;
            let over = point.y - road;
            assert!(!(0.45..CLEAR).contains(&over), "{what} at {point}: {over}");
        }
    }

    fn points_of(mesh: MeshBuilder) -> Vec<Vec3> {
        let mesh = mesh.build();
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("a mesh has positions");
        };
        points.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn what_is_built_keeps_to_the_room_it_is_given() {
        for kind in Kind::ALL {
            let (round, front) = kind.reach();
            for seed in [0, 7, 14] {
                for point in points_of(kind.built(seed)) {
                    let out = point.xz().length();
                    assert!(out <= round + 0.1, "{kind:?}: {point}");
                    assert!(point.z <= front + 0.1, "{kind:?}: {point}");
                }
            }
        }
    }

    #[test]
    fn what_is_over_the_track_leaves_room_to_leap_under_it() {
        each(|jungle, track, terrain| {
            for &along in jungle.root_gates {
                let points = points_of(plants::root_gate(track, terrain, along));
                assert!(points.iter().all(|point| point.is_finite()));
                assert!(points.len() > 1000);
                assert_clear(track, &points, "the roots");
            }
            for &along in jungle.gates {
                let points = points_of(city::gate(track, terrain, along));
                assert_clear(track, &points, "the gate");
            }
            if let Some(pyramid) = &jungle.pyramid {
                let points = points_of(pyramid.built(track, terrain));
                assert_clear(track, &points, "the pyramid");
            }
            for court in jungle.courts {
                assert_clear(track, &points_of(court.built(track)), "the court");
            }
        });
    }

    #[test]
    fn what_is_built_stands_clear_of_the_track_on_dry_ground() {
        each(|jungle, track, terrain| {
            for building in jungle.all_buildings(track.lap_length()) {
                let at = building.stood(track, terrain);
                let kind = building.kind;
                let points: Vec<Vec3> = (points_of(kind.built(0)).into_iter())
                    .map(|point| at.transform_point(point))
                    .collect();
                for point in &points {
                    let near = track.nearest(point.xz()).distance;
                    assert!(near > track.wall() + 0.8, "{kind:?} at {}", building.along);
                }
                let ground = at.translation.y;
                let water = terrain.water_level(at.translation.xz());
                assert!(ground > water + 0.4, "{kind:?} at {}", building.along);
            }
        });
    }

    #[test]
    fn the_forest_is_thick_and_keeps_off_the_track_and_the_water() {
        each(|jungle, track, terrain| {
            let mut count = 0;
            for grove in jungle.groves {
                for grown in grove.grown(track, terrain, |_, _| true) {
                    let at = grown.at.translation.xz();
                    assert!(track.nearest(at).distance > track.wall() + 0.7, "{at}");
                    assert!(terrain.height(at) > terrain.water_level(at), "{at}");
                    count += 1;
                }
            }
            assert!((2000..9000).contains(&count), "{count}");
        });
    }

    #[test]
    fn a_plant_is_no_heavier_than_a_forest_of_it_can_bear() {
        crate::game::forest::tests::assert_light(|plant: Plant| match plant {
            Plant::Ceiba => 9000,
            _ => 5500,
        });
    }
}
