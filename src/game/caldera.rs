//! What stands round the Caldera's circuit ([`Caldera`]), the hover bikes'
//! inside a volcano by night: the foundry on the crater's wall, with its
//! gate, its furnaces, its halls and its smokestacks; the slabs of crust
//! adrift on the lake of lava, the rig that pumps it and an arch of rock over
//! the track; the gorge of basalt columns; the guardians, the pillars and
//! the shards of obsidian of the lava tube; the great face of stone the leap
//! heads for; and the cones, the fumaroles and the burnt trees of the
//! slopes of ash.
//!
//! Its models are Meshy's (`docs/caldera-props.md`), in the pack `caldera`
//! (`tools/import_caldera.py`), with what of them glows. Made here, in code:
//! the lava the rock's mouths and the face pour (the engine's, see
//! [`motorust_engine::world::lava`]), and the smoke and the steam. The lake,
//! the rivers of lava, the rock and the sky are the engine's.
//!
//! What moves ([`CalderaPlugin`]): the smoke, the slabs, adrift, and the ore
//! ships, hanging in the air.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"caldera": (...)`.

use std::f32::consts::{PI, TAU};

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::stands::{Hovering, Model, Scattered, placed, scattered};
use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::lava::spawn_falls;
use motorust_engine::world::prop_pack::PropPack;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{LavaFall, Prop, Scenery};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

/// The folder of its models (`assets/models/caldera/`).
const PACK: &str = "caldera";

/// The inside of a volcano, round a circuit.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Caldera {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<CalderaModel>],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rows: &'static [Scattered<CalderaModel>],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum CalderaModel {
    /// The foundry's: its gate, over the track, a blast furnace, a long
    /// hall, a smokestack, a ladle of molten metal in its frame, a crane, an
    /// ore carrier on tracks, a run of pipes, a stack of ingots, crates, a
    /// lamp on its post, an ore ship, hanging in the air, and the hut of
    /// those who watch the volcano.
    StartGate,
    Furnace,
    FoundryHall,
    Chimney,
    Crucible,
    Crane,
    Crawler,
    Pipes,
    Ingots,
    Crates,
    LightMarker,
    OreShip,
    MonitorHut,
    /// The rock's: a clump of six-sided columns, a cliff of them, a tall
    /// crooked spire, a clump of black glass, an arch over the track, a
    /// mouth lava pours from, and, in the tube, a pillar and stalactites
    /// (hung from their top).
    BasaltColumns,
    BasaltWall,
    RockSpire,
    ObsidianShards,
    BasaltArch,
    LavaMouth,
    CavePillar,
    Stalactites,
    /// The slopes': a small cone, a vent of steam and a charred tree.
    SpatterCone,
    Fumarole,
    BurntTree,
    /// A guardian of stone, seated.
    Guardian,
    /// On the lava: a slab of crust, adrift, the rig that pumps it, and a
    /// great face of stone, lava pouring from its mouth.
    CrustSlab,
    LavaRig,
    StoneFace,
}

use CalderaModel::*;

impl Model for CalderaModel {
    fn piece(self) -> &'static str {
        match self {
            StartGate => "vo_start_gate",
            Furnace => "vo_furnace",
            FoundryHall => "vo_foundry_hall",
            Chimney => "vo_chimney",
            Crucible => "vo_crucible",
            Crane => "vo_crane",
            Crawler => "vo_crawler",
            Pipes => "vo_pipes",
            Ingots => "vo_ingots",
            Crates => "vo_crates",
            LightMarker => "vo_light_marker",
            OreShip => "vo_ore_ship",
            MonitorHut => "vo_monitor_hut",
            BasaltColumns => "vo_basalt_columns",
            BasaltWall => "vo_basalt_wall",
            RockSpire => "vo_rock_spire",
            ObsidianShards => "vo_obsidian_shards",
            BasaltArch => "vo_basalt_arch",
            LavaMouth => "vo_lava_mouth",
            CavePillar => "vo_cave_pillar",
            Stalactites => "vo_stalactites",
            SpatterCone => "vo_spatter_cone",
            Fumarole => "vo_fumarole",
            BurntTree => "vo_burnt_tree",
            Guardian => "vo_guardian",
            CrustSlab => "vo_crust_slab",
            LavaRig => "vo_lava_rig",
            StoneFace => "vo_stone_face",
        }
    }

    fn sunk(self) -> f32 {
        match self {
            StartGate | Chimney | CavePillar => 0.6,
            Furnace | FoundryHall | Crane | ObsidianShards | BurntTree | Guardian => 0.5,
            Crucible | Pipes | Fumarole => 0.4,
            Crawler => 0.15,
            Ingots | Crates | LightMarker => 0.1,
            OreShip | Stalactites => 0.0,
            MonitorHut => 0.3,
            BasaltColumns | SpatterCone => 1.2,
            BasaltWall => 2.5,
            RockSpire => 3.0,
            BasaltArch | LavaMouth | LavaRig => 2.0,
            CrustSlab => 0.9,
            StoneFace => 1.5,
        }
    }

    fn reach(self) -> f32 {
        match self {
            StartGate | OreShip | BasaltArch | Stalactites => 0.0,
            Furnace => 11.0,
            FoundryHall => 17.0,
            Chimney => 6.5,
            Crucible => 7.5,
            Crane | Crawler | CavePillar => 5.0,
            Pipes | CrustSlab => 6.0,
            Ingots | Crates => 1.8,
            LightMarker => 0.8,
            MonitorHut => 3.5,
            BasaltColumns => 5.5,
            BasaltWall => 13.0,
            RockSpire => 10.0,
            ObsidianShards | Fumarole => 2.4,
            LavaMouth | StoneFace => 9.5,
            SpatterCone => 7.6,
            BurntTree => 1.5,
            Guardian => 4.3,
            LavaRig => 12.0,
        }
    }

    fn floats(self) -> bool {
        matches!(self, CrustSlab | LavaRig | StoneFace)
    }

    fn high(self) -> Option<f32> {
        match self {
            OreShip => Some(SHIP_HIGH),
            Stalactites => Some(STALACTITES_HIGH),
            _ => None,
        }
    }
}

/// How high an ore ship hangs over the ground (m), and over the track the
/// points of the tube's stalactites.
const SHIP_HIGH: f32 = 26.0;
const STALACTITES_HIGH: f32 = 14.5;

/// How bright what glows of its models is.
const GLOW: f32 = 9.0;

impl CalderaModel {
    /// The lip it pours lava over, as made: how far ahead of its middle and
    /// how high (m), and how wide.
    fn mouth(self) -> Option<(f32, f32, f32)> {
        match self {
            LavaMouth => Some((5.0, 17.4, 3.6)),
            StoneFace => Some((8.2, 3.9, 4.0)),
            _ => None,
        }
    }

    /// Where smoke comes out of it, as made (m over its foot), how wide its
    /// puffs are there (m) and which.
    fn vent(self) -> Option<(f32, f32, Fume)> {
        match self {
            Chimney => Some((54.0, 3.4, Fume::Smoke)),
            SpatterCone => Some((11.0, 1.8, Fume::Smoke)),
            Fumarole => Some((2.6, 0.7, Fume::Steam)),
            _ => None,
        }
    }
}

/// The lava `model`, `placed` so, pours: down to the lava or the ground
/// under it, `terrain` says how high that is.
fn poured(terrain: &Terrain, model: CalderaModel, placed: &Transform) -> Option<LavaFall> {
    let (ahead, up, width) = model.mouth()?;
    let scale = placed.scale.x;
    let ahead_of = |far: f32| (*placed * Vec3::new(0.0, 0.0, far)).xz();
    let front = (placed.rotation * Vec3::Z).xz();
    let reach = 2.2 * scale;
    let foot = ahead_of(ahead + reach / scale);
    Some(LavaFall {
        at: ahead_of(ahead),
        heading: (-front.x).atan2(-front.y),
        width: width * scale,
        from: placed.translation.y + up * scale,
        to: terrain.height(foot).max(terrain.water_level(foot)) - 1.0,
        reach,
    })
}

/// What comes out of a vent: black smoke, or white steam.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fume {
    Smoke,
    Steam,
}

/// How many puffs a vent has in the air, how long each lasts (s), how high
/// it goes and how far the wind takes it, for each metre it is wide at the
/// vent, and how much wider it grows.
const PUFFS: u32 = 6;
const PUFF_LASTS: f32 = 9.0;
const PUFF_RISE: f32 = 11.0;
const PUFF_DRIFT: Vec2 = Vec2::new(5.5, 3.0);
const PUFF_GROWTH: f32 = 2.6;

/// A puff of what a vent gives out, over and over.
#[derive(Component)]
pub struct Puff {
    vent: Vec3,
    wide: f32,
    phase: f32,
}

impl Puff {
    /// Where it is, `now` (s): up out of its vent and off with the wind,
    /// growing, and gone at the end as it came, from nothing.
    fn at(&self, now: f32) -> Transform {
        let age = (now / PUFF_LASTS + self.phase).fract();
        let drift = PUFF_DRIFT * age * age;
        let up = PUFF_RISE * (1.0 - (1.0 - age).powi(2));
        let size = (1.0 + PUFF_GROWTH * age) * (PI * age.powf(0.6)).sin().max(0.0);
        Transform::from_translation(self.vent + self.wide * Vec3::new(drift.x, up, drift.y))
            .with_rotation(Quat::from_rotation_y(0.7 * age + TAU * self.phase))
            .with_scale(Vec3::splat(self.wide * size.max(0.001)))
    }

    /// The puffs of the vent of `model`, `placed` so, if it has one.
    fn of(model: CalderaModel, placed: &Transform) -> Vec<(Fume, Puff)> {
        let Some((up, wide, fume)) = model.vent() else {
            return Vec::new();
        };
        let vent = *placed * Vec3::new(0.0, up, 0.0);
        let first = random01((vent.x.abs() * 11.0 + vent.z.abs() * 5.0) as u32);
        (0..PUFFS)
            .map(|k| {
                let phase = first + k as f32 / PUFFS as f32;
                let wide = wide * placed.scale.x;
                (fume, Puff { vent, wide, phase })
            })
            .collect()
    }
}

/// A puff's mesh: a lump of flat facets, about a metre from its middle.
fn puff_mesh() -> Mesh {
    const ROUND: u32 = 7;
    const RINGS: u32 = 5;
    let point = |ring: u32, k: u32| {
        let k = k % ROUND;
        let up = PI * ring as f32 / RINGS as f32;
        let round = TAU * (k as f32 + 0.5 * (ring % 2) as f32) / ROUND as f32;
        let edge = ring == 0 || ring == RINGS;
        let out = if edge {
            0.8
        } else {
            0.78 + 0.4 * random01(ring * 31 + k)
        };
        out * Vec3::new(up.sin() * round.cos(), up.cos(), up.sin() * round.sin())
    };
    let mut mesh = MeshBuilder::default();
    let mut facet = |corners: [Vec3; 3]| {
        let middle = corners.iter().sum::<Vec3>() / 3.0;
        mesh.triangle(corners.map(|p| (p, Vec2::ZERO)), middle, Color::WHITE);
    };
    for ring in 0..RINGS {
        for k in 0..ROUND {
            let half = ring % 2;
            let (a, b) = (point(ring, k), point(ring, k + 1));
            let (c, d) = (point(ring + 1, k + half), point(ring + 1, k + half + 1));
            let e = point(ring + 1, k);
            let (first, second) = if half == 0 {
                ([a, b, e], [b, e, d])
            } else {
                ([a, b, c], [a, c, e])
            };
            if ring > 0 {
                facet(first);
            }
            if ring + 1 < RINGS {
                facet(second);
            }
        }
    }
    mesh.build()
}

/// A slab adrift: round a small circle, and up and down a little.
#[derive(Component)]
pub struct Adrift {
    from: Transform,
    phase: f32,
}

/// How far a slab goes from its place (m), how often it is back there (s),
/// and how far up and down it sways (m).
const ADRIFT: f32 = 3.0;
const ADRIFT_EVERY: f32 = 47.0;
const ADRIFT_SWAY: f32 = 0.16;

impl Adrift {
    fn at(&self, now: f32) -> Transform {
        let turn = TAU * (now / ADRIFT_EVERY + self.phase);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin()) * ADRIFT;
        let sway = ADRIFT_SWAY * (7.0 * turn).sin();
        Transform {
            translation: self.from.translation + out + sway * Vec3::Y,
            rotation: self.from.rotation
                * Quat::from_rotation_y(0.4 * turn.sin())
                * Quat::from_rotation_x(0.02 * (5.0 * turn).cos()),
            scale: self.from.scale,
        }
    }
}

/// Moves what moves.
pub struct CalderaPlugin;

impl Plugin for CalderaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (puff, drift));
    }
}

fn puff(time: Res<Time>, mut puffs: Query<(&Puff, &mut Transform)>) {
    for (puff, mut transform) in &mut puffs {
        *transform = puff.at(time.elapsed_secs());
    }
}

fn drift(time: Res<Time>, mut slabs: Query<(&Adrift, &mut Transform)>) {
    for (slab, mut transform) in &mut slabs {
        *transform = slab.at(time.elapsed_secs());
    }
}

/// Every model of the theme's and where it stands.
fn stood(track: &Track, terrain: &Terrain, caldera: &Caldera) -> Vec<(CalderaModel, Transform)> {
    (caldera.props.iter())
        .map(|prop| (prop.model, placed(track, terrain, prop)))
        .chain((caldera.rows.iter()).flat_map(|row| scattered(track, terrain, row)))
        .collect()
}

/// The material of its models: the pack's, with what glows of them.
fn material(pack: &PropPack, assets: &mut Assets3d) -> Handle<StandardMaterial> {
    let mut material = (assets.materials.get(&pack.material).cloned()).unwrap_or_default();
    if let Some(glow) = &pack.glow {
        material.emissive = LinearRgba::rgb(GLOW, GLOW, GLOW);
        material.emissive_texture = Some(glow.clone());
    }
    assets.materials.add(material)
}

impl Theme for Caldera {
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
        let lit = MeshMaterial3d(material(pack, assets));
        let puff = Mesh3d(assets.meshes.add(puff_mesh()));
        let mut fume = |shade: Color| {
            MeshMaterial3d(assets.materials.add(StandardMaterial {
                base_color: shade,
                perceptual_roughness: 1.0,
                reflectance: 0.0,
                ..default()
            }))
        };
        let smoke = fume(Color::srgb(0.13, 0.11, 0.11));
        let steam = fume(Color::srgb(0.46, 0.43, 0.42));
        let mut taken = Vec::new();
        let mut falls = Vec::new();
        for (model, frame) in stood(track, terrain, self) {
            let piece = pack.piece(model.piece());
            let mut spawned = world.spawn((piece.drawn(), lit.clone(), frame));
            match model {
                CrustSlab => {
                    let phase = random01((frame.translation.x.abs() * 17.0) as u32);
                    spawned.insert(Adrift { from: frame, phase });
                }
                OreShip => {
                    spawned.insert(Hovering::over(&frame));
                }
                _ => {}
            }
            for (fume, puffs) in Puff::of(model, &frame) {
                let shade = match fume {
                    Fume::Smoke => smoke.clone(),
                    Fume::Steam => steam.clone(),
                };
                world.spawn((puff.clone(), shade, puffs.at(0.0), puffs, NotShadowCaster));
            }
            falls.extend(poured(terrain, model, &frame));
            if model.reach() > 0.0 {
                let reach = model.reach() * frame.scale.x;
                taken.push((frame.translation.xz(), reach + 1.0));
            }
        }
        spawn_falls(world, &falls, assets);
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;
    use motorust_engine::world::scenery::Spot;

    /// The circuit, its terrain and its caldera.
    fn volcano() -> (Track, Terrain, &'static Caldera) {
        let circuit = CIRCUITS
            .iter()
            .find(|circuit| circuit.scenery.themes.get::<Caldera>().is_some())
            .expect("a circuit has it");
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let caldera = circuit.scenery.themes.get::<Caldera>().unwrap();
        (track, terrain, caldera)
    }

    #[test]
    fn nothing_stands_on_the_track() {
        let (track, terrain, caldera) = volcano();
        for (model, frame) in stood(&track, &terrain, caldera) {
            if model.reach() == 0.0 {
                continue;
            }
            let at = frame.translation;
            let nearest = track.nearest_at(at.xz(), at.y);
            // (Slabs drift under the road where the leap goes over the lake.)
            let road = track.road(nearest.road).surface_point(nearest.index, 0.0).y;
            if model == CrustSlab && road > at.y + 15.0 {
                continue;
            }
            let drifts = if model == CrustSlab { ADRIFT } else { 0.0 };
            let clear =
                nearest.distance - track.wall() - 0.8 * model.reach() * frame.scale.x - drifts;
            assert!(clear > -1.0, "{model:?} at {at}: {clear} m");
        }
    }

    #[test]
    fn what_floats_is_on_the_lava_and_the_rest_on_the_land() {
        let (track, terrain, caldera) = volcano();
        for (model, frame) in stood(&track, &terrain, caldera) {
            let at = frame.translation.xz();
            let over_lava = terrain.height(at) < terrain.water_level(at);
            match model {
                CrustSlab | LavaRig | StoneFace => {
                    assert!(over_lava, "{model:?} aground at {at}");
                }
                // (Over the track, in the air, or beside a road on the lava.)
                OreShip | LightMarker | BasaltArch => {}
                _ => assert!(!over_lava, "{model:?} in the lava at {at}"),
            }
        }
    }

    #[test]
    fn every_model_of_its_pack_is_used() {
        let (track, terrain, caldera) = volcano();
        let used = stood(&track, &terrain, caldera);
        for model in ALL {
            assert!(used.iter().any(|(other, _)| *other == model), "{model:?}");
        }
    }

    const ALL: [CalderaModel; 28] = [
        StartGate,
        Furnace,
        FoundryHall,
        Chimney,
        Crucible,
        Crane,
        Crawler,
        Pipes,
        Ingots,
        Crates,
        LightMarker,
        OreShip,
        MonitorHut,
        BasaltColumns,
        BasaltWall,
        RockSpire,
        ObsidianShards,
        BasaltArch,
        LavaMouth,
        CavePillar,
        Stalactites,
        SpatterCone,
        Fumarole,
        BurntTree,
        Guardian,
        CrustSlab,
        LavaRig,
        StoneFace,
    ];

    #[test]
    fn lava_pours_forward_and_down_from_every_mouth() {
        let (track, terrain, caldera) = volcano();
        let mut falls = 0;
        for (model, frame) in stood(&track, &terrain, caldera) {
            let Some(fall) = poured(&terrain, model, &frame) else {
                continue;
            };
            falls += 1;
            assert!(fall.from - fall.to > 4.0, "{model:?}: {fall:?}");
            let ahead = motorust_engine::geometry::forward(fall.heading);
            let out = fall.at - frame.translation.xz();
            assert!(out.normalize().dot(ahead) > 0.99, "{model:?}: {fall:?}");
            let foot = fall.at + ahead * fall.reach;
            let nearest = track.nearest_at(foot, fall.to);
            assert!(
                nearest.distance > track.wall() + 0.4 * fall.width,
                "{model:?} pours on the track: {fall:?}"
            );
        }
        assert!(falls >= 3, "{falls}");
    }

    #[test]
    fn the_leap_heads_for_the_face() {
        let (track, terrain, caldera) = volcano();
        let face = (caldera.props.iter())
            .find(|prop| prop.model == StoneFace)
            .expect("it has one");
        assert!(matches!(face.spot, Spot::At { .. }));
        let face = placed(&track, &terrain, face);
        let leap = (CIRCUITS.iter())
            .find(|circuit| circuit.scenery.themes.get::<Caldera>().is_some())
            .and_then(|circuit| {
                circuit
                    .layout
                    .jumps
                    .iter()
                    .max_by(|a, b| a.height.total_cmp(&b.height))
            })
            .expect("it has jumps");
        let (lip, heading) = track.pose_at(track.index_at(leap.along + leap.up));
        let to = face.translation.xz() - lip;
        let ahead = motorust_engine::geometry::forward(heading);
        assert!(to.normalize().dot(ahead) > 0.995, "{to} {ahead}");
        assert!((face.rotation * Vec3::Z).xz().dot(ahead) < -0.99);
    }

    #[test]
    fn smoke_rises_from_nothing_and_goes_back_to_it() {
        let (_, puff) = Puff::of(Chimney, &Transform::default()).remove(0);
        let ages = (1..200).map(|k| puff.at((k as f32 / 200.0 - puff.phase + 2.0) * PUFF_LASTS));
        let puffs: Vec<Transform> = ages.collect();
        let widest = puffs.iter().map(|puff| puff.scale.x).fold(0.0, f32::max);
        assert!(widest > 5.0, "{widest}");
        assert!(puffs[0].scale.x.max(puffs[198].scale.x) < 0.1 * widest);
        assert!((puffs.windows(2)).all(|two| two[1].translation.y > two[0].translation.y - 0.01));
    }

    #[test]
    fn a_slab_stays_near_its_place() {
        let from = Transform::from_xyz(40.0, 1.0, -7.0);
        let slab = Adrift { from, phase: 0.3 };
        for k in 0..500 {
            let away = slab.at(k as f32).translation - from.translation;
            assert!(away.xz().length() < ADRIFT + 0.01 && away.y.abs() < 0.2);
        }
    }
}
