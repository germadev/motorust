//! What stands round Cañón Helado's circuit ([`Canyon`]), the hover bikes'
//! through the ice: the polar base over the gorge, with its gate, its domes
//! and its wind turbines; the spires, falls and pillars of ice of the gorge,
//! and an arch of it over the track; the frozen lake, with the drill rig and
//! the camp of those who study it; the mammoth in the ice of the cave; and
//! the sea of icebergs, with the ship wrecked among them and a whale.
//!
//! Its models are Meshy's (`docs/frozen-canyon-props.md`), in the pack
//! `canyon` (`tools/import_canyon.py`). Built here, in code: the lake's sheet
//! of ice, dark and cracked, over the level ground a terrace makes. The snow,
//! the walls of ice, the cave and the aurora are the engine's.
//!
//! What moves: the turbines' rotors, the whale's tail, which comes up and
//! goes under, and the rescue ships, hanging in the air ([`CanyonPlugin`]).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"canyon": (...)`.

use std::f32::consts::TAU;

use bevy::prelude::*;

use motorust_engine::geometry::{fbm, random01, smoothstep};
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::mirror::MirrorPoint;
use motorust_engine::world::prop_pack::{PropPack, spot};
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Prop, Row, Scenery, Spot};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

/// The folder of its models (`assets/models/canyon/`).
const PACK: &str = "canyon";

/// The frozen canyon, round a circuit.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Canyon {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<CanyonModel>],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rows: &'static [Scattered],
    /// The frozen lake, if it has one.
    #[serde(default)]
    pub lake: Option<FrozenLake>,
}

/// A row of something of the ice's, no two alike: one model after another,
/// each turned any way and of its own size.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scattered {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub models: &'static [CanyonModel],
    pub row: Row,
    /// Between how small and how big they are, of their own size.
    #[serde(default = "as_they_are")]
    pub size: (f32, f32),
    /// How far farther from the track than the row says one may stand (m).
    #[serde(default)]
    pub wander: f32,
    /// Whether they face the track, instead of any way.
    #[serde(default)]
    pub facing: bool,
}

fn as_they_are() -> (f32, f32) {
    (1.0, 1.0)
}

/// A lake frozen over, on level ground: its sheet of ice, round, but for
/// its shore's bays, its top at `height` (m over the sea).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenLake {
    pub center: Vec2,
    pub radius: f32,
    pub height: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum CanyonModel {
    /// The base's: its gate, over the track, its module, its dome, its
    /// hangar, a wind turbine, fuel tanks, a camp's tents, crates, a
    /// snowcat, a lamp on its post, a rescue ship, hanging in the air, and
    /// the lake's drill rig.
    StartGate,
    BaseModule,
    RadarDome,
    Hangar,
    WindTurbine,
    FuelTanks,
    Tents,
    Crates,
    Snowcat,
    LightMarker,
    RescueShip,
    DrillRig,
    /// The ice's: a tall spire, a clump of shards, a pillar, icicles (hung
    /// from their top), a frozen waterfall, and an arch over the track.
    IceSpire,
    IceShards,
    IcePillar,
    Icicles,
    FrozenFalls,
    IceArch,
    /// The sea's, afloat: an iceberg, one the track goes through, and a
    /// ship caught in the ice.
    Iceberg,
    IcebergArch,
    Shipwreck,
    /// A plane long since crashed, a mammoth in a block of ice.
    PlaneWreck,
    Mammoth,
    /// What lives there: a whale's tail, penguins and a seal.
    WhaleTail,
    Penguins,
    Seal,
}

use CanyonModel::*;

impl CanyonModel {
    /// Its piece's name in the pack.
    fn piece(self) -> &'static str {
        match self {
            StartGate => "ic_start_gate",
            BaseModule => "ic_base_module",
            RadarDome => "ic_radar_dome",
            Hangar => "ic_hangar",
            WindTurbine => "ic_wind_turbine",
            FuelTanks => "ic_fuel_tanks",
            Tents => "ic_tents",
            Crates => "ic_crates",
            Snowcat => "ic_snowcat",
            LightMarker => "ic_light_marker",
            RescueShip => "ic_rescue_ship",
            DrillRig => "ic_drill_rig",
            IceSpire => "ic_ice_spire",
            IceShards => "ic_ice_shards",
            IcePillar => "ic_ice_pillar",
            Icicles => "ic_icicles",
            FrozenFalls => "ic_frozen_falls",
            IceArch => "ic_ice_arch",
            Iceberg => "ic_iceberg",
            IcebergArch => "ic_iceberg_arch",
            Shipwreck => "ic_shipwreck",
            PlaneWreck => "ic_plane_wreck",
            Mammoth => "ic_mammoth",
            WhaleTail => "ic_whale_tail",
            Penguins => "ic_penguins",
            Seal => "ic_seal",
        }
    }

    /// How far into the ground, or the water, it stands (m), as made: a
    /// model's foot is not quite flat, and an iceberg floats deep.
    fn sunk(self) -> f32 {
        match self {
            StartGate | IceArch => 0.6,
            BaseModule | RadarDome | Hangar | FuelTanks => 0.4,
            WindTurbine | DrillRig => 0.3,
            Tents | Crates | Snowcat | LightMarker | Penguins | Seal => 0.1,
            RescueShip | Icicles => 0.0,
            IceSpire => 3.0,
            IceShards => 0.5,
            IcePillar => 1.0,
            FrozenFalls => 2.0,
            Iceberg => 4.0,
            IcebergArch => 2.0,
            Shipwreck => 5.0,
            PlaneWreck => 0.7,
            Mammoth => 0.4,
            WhaleTail => 1.0,
        }
    }

    /// How much ground it takes round its middle (m), as made.
    fn reach(self) -> f32 {
        match self {
            // (Over the track.)
            StartGate | IceArch | IcebergArch | Icicles | RescueShip => 0.0,
            BaseModule | RadarDome => 12.0,
            Hangar => 17.0,
            WindTurbine => 4.0,
            FuelTanks | Tents => 7.5,
            DrillRig => 9.0,
            Crates | Snowcat | Seal => 3.5,
            LightMarker | Penguins => 1.0,
            IceSpire => 13.0,
            IceShards => 3.0,
            IcePillar => 5.5,
            FrozenFalls => 17.0,
            Iceberg => 24.0,
            Shipwreck => 36.0,
            PlaneWreck => 14.0,
            Mammoth => 7.0,
            WhaleTail => 4.0,
        }
    }
}

/// Where the hub of a turbine's rotor is from its foot, and how far below it
/// the rotor's piece has its lowest point (m), as `tools/import_canyon.py`
/// makes them; and how fast it turns (rad/s).
const HUB: Vec3 = Vec3::new(-0.23, 24.4, 3.5);
const BLADES: f32 = 11.0;
const ROTOR_RATE: (f32, f32) = (0.9, 1.6);
/// The whale's tail: how often it comes up (s), for how much of that, and how
/// far under it goes between (m).
const WHALE_EVERY: f32 = 11.0;
const WHALE_UP: f32 = 0.55;
const WHALE_UNDER: f32 = 9.0;
/// How high a rescue ship hangs over the ground (m), and how far it sways up
/// and down (m) and how often (s).
const SHIP_HIGH: f32 = 15.0;
const SHIP_SWAY: f32 = 0.7;
const SHIP_EVERY: f32 = 5.0;

/// How high over the track the points of the cave's icicles are (m).
const ICICLES_HIGH: f32 = 15.0;

/// What turns round its own axis, its blades facing along it (rad/s).
#[derive(Component)]
pub struct Rotor {
    rate: f32,
}

/// What comes up out of the sea now and then, from the height it has when it
/// is up (m).
#[derive(Component)]
pub struct Surfacing {
    up: f32,
}

/// What hangs in the air, about this high (m).
#[derive(Component)]
pub struct Hovering {
    at: f32,
}

/// Moves what moves.
pub struct CanyonPlugin;

impl Plugin for CanyonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (turn, surface, hover));
    }
}

fn turn(time: Res<Time>, mut rotors: Query<(&Rotor, &mut Transform)>) {
    for (rotor, mut transform) in &mut rotors {
        transform.rotate_local_z(rotor.rate * time.delta_secs());
    }
}

/// How far under the water the whale's tail is, `now` (m).
fn under(now: f32) -> f32 {
    let share = (now / WHALE_EVERY).rem_euclid(1.0) / WHALE_UP;
    if share >= 1.0 {
        return WHALE_UNDER;
    }
    WHALE_UNDER * (1.0 - (share * TAU / 2.0).sin().powf(0.6))
}

fn surface(time: Res<Time>, mut tails: Query<(&Surfacing, &mut Transform)>) {
    for (tail, mut transform) in &mut tails {
        transform.translation.y = tail.up - under(time.elapsed_secs() + tail.up);
    }
}

fn hover(time: Res<Time>, mut ships: Query<(&Hovering, &mut Transform)>) {
    for (ship, mut transform) in &mut ships {
        let phase = time.elapsed_secs() * TAU / SHIP_EVERY + ship.at;
        transform.translation.y = ship.at + SHIP_SWAY * phase.sin();
    }
}

/// The colours of the lake's ice: deep and dark, paler and milky in drifts,
/// and white along its cracks.
const DEEP_ICE: Color = Color::srgb(0.07, 0.2, 0.32);
const MILKY_ICE: Color = Color::srgb(0.36, 0.55, 0.68);
const CRACK: Color = Color::srgb(0.72, 0.85, 0.95);
/// How far apart the points of its sheet are (m), how many cracks run over
/// it, and how far over the sheet they are drawn (m).
const SHEET_STEP: f32 = 12.0;
const CRACKS: u32 = 90;
const CRACK_LIFT: f32 = 0.015;

impl FrozenLake {
    /// How far its shore is from its middle, in the direction of `angle`.
    fn shore(&self, angle: f32) -> f32 {
        let bays = fbm(Vec2::from_angle(angle) * 1.6 + Vec2::splat(7.0), 3) - 0.5;
        self.radius * (1.0 + 0.35 * bays)
    }

    /// The colour of its ice at `p`.
    fn color(&self, p: Vec2) -> Color {
        let milk = smoothstep(0.42, 0.72, fbm(p * 0.018, 4));
        DEEP_ICE.mix(&MILKY_ICE, 0.85 * milk)
    }

    /// Its sheet, and its cracks: long, jagged, thinning out to their ends.
    fn mesh(&self) -> Mesh {
        const ROUND: usize = 72;
        let mut mesh = MeshBuilder::default();
        let rings = (self.radius / SHEET_STEP).ceil() as usize;
        let at = |ring: usize, k: usize| {
            let angle = k as f32 / ROUND as f32 * TAU;
            let out = self.shore(angle) * ring as f32 / rings as f32;
            self.center + Vec2::from_angle(angle) * out
        };
        let put = |p: Vec2, up: f32| Vec3::new(p.x, self.height + up, p.y);
        for ring in 0..rings {
            for k in 0..ROUND {
                let corners = [
                    at(ring, k),
                    at(ring, k + 1),
                    at(ring + 1, k + 1),
                    at(ring + 1, k),
                ];
                let middle = corners.iter().sum::<Vec2>() / 4.0;
                mesh.quad(
                    corners.map(|p| (put(p, 0.0), Vec2::ZERO)),
                    Vec3::Y,
                    self.color(middle),
                );
            }
        }
        for crack in 0..CRACKS {
            let random = |n: u32| random01(5_000 + crack * 64 + n);
            let from = Vec2::from_angle(TAU * random(0)) * self.radius * 0.9 * random(1).sqrt();
            let mut heading = TAU * random(2);
            let (steps, mut p) = (5 + (random(3) * 9.0) as u32, self.center + from);
            let wide = 0.12 + 0.3 * random(4);
            for step in 0..steps {
                heading += 1.1 * (random(5 + step) - 0.5);
                let next = p + Vec2::from_angle(heading) * (6.0 + 12.0 * random(25 + step));
                let out = next - self.center;
                if out.length() > 0.97 * self.shore(out.y.atan2(out.x)) {
                    break;
                }
                let thin = |k: u32| wide * (1.0 - k as f32 / steps as f32);
                let side = Vec2::from_angle(heading).perp();
                mesh.quad(
                    [
                        p - side * thin(step),
                        next - side * thin(step + 1),
                        next + side * thin(step + 1),
                        p + side * thin(step),
                    ]
                    .map(|p| (put(p, CRACK_LIFT), Vec2::ZERO)),
                    Vec3::Y,
                    CRACK,
                );
                p = next;
            }
        }
        mesh.build()
    }
}

/// How high the ground is for `model` at `point`: on the sea, its water.
fn ground(terrain: &Terrain, model: CanyonModel, point: Vec2) -> f32 {
    match floats(model) {
        true => terrain.water_level(point),
        false => terrain.height(point).max(terrain.water_level(point)),
    }
}

/// Where `prop` stands.
fn placed(track: &Track, terrain: &Terrain, prop: &Prop<CanyonModel>) -> Transform {
    let (position, turned) = spot(track, prop);
    let ground = match prop.spot {
        Spot::Over { along } if prop.model != IcebergArch => {
            track.surface_point(track.index_at(along), 0.0).y
        }
        _ => ground(terrain, prop.model, position),
    };
    let up = match prop.model {
        RescueShip => SHIP_HIGH,
        Icicles => ICICLES_HIGH,
        model => -model.sunk() * prop.scale,
    };
    Transform::from_xyz(position.x, ground + up, position.y)
        .with_rotation(turned)
        .with_scale(Vec3::splat(prop.scale))
}

/// Whether `model` floats: on the sea, and in water deep enough for it.
fn floats(model: CanyonModel) -> bool {
    matches!(model, Iceberg | IcebergArch | Shipwreck | WhaleTail)
}

/// How deep the sea is where an iceberg of its own size floats (m).
const DEEP: f32 = 2.0;

/// What is in `row`, and where: icebergs only on the sea, the rest only on
/// the land.
fn scattered(track: &Track, terrain: &Terrain, row: &Scattered) -> Vec<(CanyonModel, Transform)> {
    let seed = row.row.span.from as u32 * 3 + (row.row.side.sign() > 0.0) as u32 * 977;
    (row_points(track, &row.row).into_iter().enumerate())
        .map(|(k, (index, point))| {
            let random = |n: u32| random01(seed + 31 * k as u32 + n);
            let model = row.models[k % row.models.len()];
            let away = point - track.offset_point(index, 0.0);
            let point = point + away.normalize_or_zero() * row.wander * random(1);
            let scale = row.size.0.lerp(row.size.1, random(2));
            let turn = match row.facing {
                true => (-away.x).atan2(-away.y) + 0.3 * (random(3) - 0.5),
                false => TAU * random(3),
            };
            // At the foot of a rock face, what is behind it goes into it.
            let reach = 0.5 * model.reach() * scale;
            let low = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                .map(|out| ground(terrain, model, point + out * reach))
                .into_iter()
                .fold(f32::MAX, f32::min);
            let ground = low - model.sunk() * scale;
            let placed = Transform::from_xyz(point.x, ground, point.y)
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(Vec3::splat(scale));
            (model, placed)
        })
        .filter(|(model, placed)| {
            let at = placed.translation.xz();
            let reach = 0.6 * model.reach() * placed.scale.x;
            let depth = |out: Vec2| terrain.water_level(at) - terrain.height(at + out * reach);
            let round = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y].map(depth);
            match floats(*model) {
                true => round.into_iter().all(|deep| deep > DEEP),
                false => depth(Vec2::ZERO) < 0.0,
            }
        })
        .collect()
}

/// Puts `model` in the world, with what of it moves.
fn spawn_model(
    world: &mut ChildSpawnerCommands,
    pack: &PropPack,
    model: CanyonModel,
    placed: Transform,
    mirrored: &mut Vec<MirrorPoint>,
) {
    let piece = pack.piece(model.piece());
    let material = MeshMaterial3d(pack.material.clone());
    let mut spawned = world.spawn((piece.drawn(), material.clone(), placed));
    match model {
        WindTurbine => {
            let number = (placed.translation.x.abs() * 13.0 + placed.translation.z.abs()) as u32;
            let rate = ROTOR_RATE.0.lerp(ROTOR_RATE.1, random01(number));
            let angle = TAU * random01(number + 5);
            spawned.with_children(|turbine| {
                turbine
                    .spawn((
                        Rotor { rate },
                        Transform::from_translation(HUB)
                            .with_rotation(Quat::from_rotation_z(angle)),
                        Visibility::default(),
                    ))
                    .with_children(|hub| {
                        hub.spawn((
                            pack.piece("ic_wind_rotor").drawn(),
                            material,
                            Transform::from_xyz(0.0, -BLADES, 0.0),
                        ));
                    });
            });
        }
        WhaleTail => {
            let up = placed.translation.y;
            spawned.insert(Surfacing { up });
            // (Nothing of it is on the water while it is under.)
            return;
        }
        RescueShip => {
            let at = placed.translation.y;
            spawned.insert(Hovering { at });
        }
        _ => {}
    }
    mirrored.extend(piece.surface.iter().map(|point| point.placed(&placed)));
}

impl Theme for Canyon {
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
        if let Some(lake) = &self.lake {
            world.spawn((
                Mesh3d(assets.meshes.add(lake.mesh())),
                MeshMaterial3d(assets.materials.add(StandardMaterial {
                    perceptual_roughness: 0.16,
                    reflectance: 0.7,
                    ..default()
                })),
            ));
        }
        let pack = assets.packs.get(PACK);
        let mut taken = Vec::new();
        let props = (self.props.iter()).map(|prop| (prop.model, placed(track, terrain, prop)));
        let rows = (self.rows.iter()).flat_map(|row| scattered(track, terrain, row));
        for (model, frame) in props.chain(rows) {
            spawn_model(world, pack, model, frame, &mut assets.mirrored);
            if model.reach() > 0.0 {
                let reach = model.reach() * frame.scale.x;
                taken.push((frame.translation.xz(), reach + 1.0));
            }
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The circuit, its terrain and its canyon.
    fn frozen() -> (Track, Terrain, &'static Canyon) {
        let circuit = crate::game::CIRCUITS
            .iter()
            .find(|circuit| circuit.scenery.themes.get::<Canyon>().is_some())
            .expect("a circuit has it");
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let canyon = circuit.scenery.themes.get::<Canyon>().unwrap();
        (track, terrain, canyon)
    }

    fn all(track: &Track, terrain: &Terrain, canyon: &Canyon) -> Vec<(CanyonModel, Transform)> {
        (canyon.props.iter())
            .map(|prop| (prop.model, placed(track, terrain, prop)))
            .chain((canyon.rows.iter()).flat_map(|row| scattered(track, terrain, row)))
            .collect()
    }

    #[test]
    fn nothing_stands_on_the_track() {
        let (track, terrain, canyon) = frozen();
        for (model, frame) in all(&track, &terrain, canyon) {
            if model.reach() == 0.0 {
                continue;
            }
            let at = frame.translation;
            let nearest = track.nearest_at(at.xz(), at.y);
            let clear = nearest.distance - track.wall() - 0.8 * model.reach() * frame.scale.x;
            assert!(clear > -1.0, "{model:?} at {at}: {clear} m");
        }
    }

    #[test]
    fn what_floats_is_on_the_sea_and_the_rest_on_the_land() {
        let (track, terrain, canyon) = frozen();
        for (model, frame) in all(&track, &terrain, canyon) {
            let at = frame.translation.xz();
            let wet = terrain.height(at) < terrain.water_level(at);
            match model {
                Iceberg | IcebergArch | Shipwreck | WhaleTail => {
                    assert!(wet, "{model:?} aground at {at}");
                }
                // (On floes or over the sea, some of them.)
                Penguins | Seal | RescueShip | LightMarker | StartGate => {}
                _ => assert!(!wet, "{model:?} in the sea at {at}"),
            }
        }
    }

    #[test]
    fn every_model_of_its_pack_is_used() {
        let (track, terrain, canyon) = frozen();
        let used = all(&track, &terrain, canyon);
        for model in [
            StartGate,
            BaseModule,
            RadarDome,
            Hangar,
            WindTurbine,
            FuelTanks,
            Tents,
            Crates,
            Snowcat,
            LightMarker,
            RescueShip,
            DrillRig,
            IceSpire,
            IceShards,
            IcePillar,
            Icicles,
            FrozenFalls,
            IceArch,
            Iceberg,
            IcebergArch,
            Shipwreck,
            PlaneWreck,
            Mammoth,
            WhaleTail,
            Penguins,
            Seal,
        ] {
            assert!(used.iter().any(|(other, _)| *other == model), "{model:?}");
        }
    }

    #[test]
    fn the_whale_comes_up_and_goes_under() {
        let depths: Vec<f32> = (0..110).map(|k| under(k as f32 * 0.1)).collect();
        assert!(depths.iter().any(|&depth| depth < 0.2));
        assert!(depths.iter().filter(|&&depth| depth == WHALE_UNDER).count() > 30);
        let jump = depths.windows(2).map(|two| (two[1] - two[0]).abs());
        assert!(jump.fold(0.0, f32::max) < 2.6);
    }

    #[test]
    fn the_lake_lies_level_under_the_track_on_it() {
        let (track, _, canyon) = frozen();
        let lake = canyon.lake.expect("it has one");
        for index in 0..track.sample_count() {
            for side in [-1.0, 0.0, 1.0] {
                let p = track.surface_point(index, side * track.wall());
                if p.xz().distance(lake.center) < lake.radius {
                    let over = p.y - track.jump_at(index) - lake.height;
                    assert!(over > 0.05, "{over} m over it at {p}");
                }
            }
        }
        let on_it = (0..track.sample_count())
            .map(|index| track.surface_point(index, 0.0) - track.jump_at(index) * Vec3::Y)
            .filter(|p| p.xz().distance(lake.center) < 0.95 * lake.radius)
            .filter(|p| p.y - lake.height < 1.0)
            .count();
        assert!(on_it as f32 * track.step_length() > 500.0, "{on_it}");
    }
}
