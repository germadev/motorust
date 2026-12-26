//! The roadside of a desert of the American West ([`Desert`]), as in West
//! Way (Moto Racer): gas stations with their pumps under a canopy, oil
//! pumpjacks nodding on the dunes, concrete highway viaducts across the
//! road, adobe pueblos, the buildings of a mining town, windpumps turning
//! in the wind, and big diamond warning signs before the bends.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a circuit's file
//! writes it in its `themes` as `"desert": (...)`.
//!
//! The gas stations, the pumpjacks, the viaducts, the pueblos, the town's
//! buildings and the windpumps are Meshy's models, in Gold Mine's pack ([`PACK`], see
//! `docs/gold-mine-props.md`); the signs and the cacti are built here, each
//! one mesh coloured vertex by vertex, so it costs a single draw.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;

use crate::game::mine::{PACK, spawn_piece};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use motorust_engine::geometry::{forward, random01, smoothstep};
use motorust_engine::track::{Track, WALL_DISTANCE};
use motorust_engine::world::Assets3d;
use motorust_engine::world::landmarks::Spin;
use motorust_engine::world::mirror::MirrorPoint;
use motorust_engine::world::prop_pack::PropPack;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{ChevronDirection, Scenery, Side, Span};
use motorust_engine::world::terrain::{SEA_LEVEL, Terrain};
use motorust_engine::world::textures::generate_mipmaps;
use motorust_engine::world::themes::Theme;

/// Half the size of a gas station and of a pueblo, across the road and
/// along it (m), and how far down into the lowest ground under them they
/// stand (m).
const GAS_STATION_HALF: Vec2 = Vec2::new(8.4, 7.8);
const PUEBLO_HALF: Vec2 = Vec2::new(10.2, 12.5);
const SUNK: f32 = 0.3;
/// The pieces of Gold Mine's pack placed here.
const GAS_STATION: &str = "gm_gas_station";
const PUMPJACK_BASE: &str = "gm_pumpjack_base";
const PUMPJACK_BEAM: &str = "gm_pumpjack_beam";
const PUMPJACK_CRANK: &str = "gm_pumpjack_crank";
const VIADUCT: &str = "gm_viaduct";
const PUEBLO: &str = "gm_pueblo";
const WINDPUMP: &str = "gm_windmill";
const WINDPUMP_WHEEL: &str = "gm_windmill_wheel";
/// Where a windpump's wheel turns, from the windpump's origin (m), as
/// `tools/import_gold_mine.py` prints it, about its Z; and how fast (rad/s).
const WINDPUMP_HUB: Vec3 = Vec3::new(-1.16, 10.21, 0.58);
const WINDPUMP_SPIN: f32 = 1.6;
/// How far the deck of a viaduct reaches to either side of the centre line
/// of the road (m), into the rock walls (the piece is 59 m long), how high
/// the underside of its deck is over its columns' feet (m), and how deep its
/// deck is, its railings above it left out (m), as
/// `tools/import_gold_mine.py` prints them.
#[cfg(test)]
const VIADUCT_REACH: f32 = 29.5;
const VIADUCT_UNDERSIDE: f32 = 26.29;
#[cfg(test)]
const VIADUCT_DEPTH: f32 = 30.72 - VIADUCT_UNDERSIDE;
/// How far a pumpjack's beam nods either way (rad), and how fast its crank
/// turns (rad/s): its pitman arms go up and down as far as the crank's pins.
const NOD: f32 = 0.14;
const CRANK_RATE: f32 = 1.4;
/// Where a pumpjack's beam pivots, and its crank turns, from its frame's
/// origin (m): Z towards the well, Y up; and where the beam's saddle bearing
/// and the crank's shaft are on those pieces, from their origins (m), as
/// `tools/import_gold_mine.py` prints them.
const PIVOT: Vec3 = Vec3::new(-0.03, 5.64, 1.70);
const CRANK: Vec3 = Vec3::new(-0.12, 1.35, -2.35);
const BEAM_PIVOT: Vec3 = Vec3::new(-0.13, 3.94, -0.08);
const CRANK_AXLE: Vec3 = Vec3::new(0.0, 1.16, -0.18);
/// The diamond signs: their side, corner to corner (m), how high their
/// board's middle stands over the ground and how far its front is before
/// its post's middle, as `tools/import_gold_mine.py` prints them (m), and
/// how far out from the centre line of the road they stand (m).
const SIGN_SIZE: f32 = 3.2;
const SIGN_HEIGHT: f32 = 6.18;
const SIGN_FRONT: f32 = 0.16;
const SIGN_LATERAL: f32 = WALL_DISTANCE + 2.4;
/// Pixels across a diamond sign's picture.
const SIGN_PIXELS: u32 = 128;

/// Cacti stand at least this far from the centre line of any road, and at
/// most this far from that of the road they are put by (m).
const CACTUS_NEAR: f32 = WALL_DISTANCE + 4.0;
const CACTUS_FAR: f32 = 75.0;
/// The cacti of different shapes (Meshy's): a saguaro with one arm, one
/// with two, and a young one without.
const CACTI: [&str; 3] = ["gm_cactus_a", "gm_cactus_b", "gm_cactus_c"];
const CACTUS_SHAPES: u32 = CACTI.len() as u32;
/// The sign's post and board (Meshy's).
const CURVE_SIGN: &str = "gm_curve_sign";
/// Tumbleweeds: how fast they roll (m/s), their radius (m), how high they
/// bounce (m) and every how far (m), and how high they hop over the walls
/// (m).
const TUMBLE_SPEED: f32 = 5.5;
const TUMBLE_RADIUS: f32 = 0.7;
const BOUNCE: f32 = 0.5;
const BOUNCE_EVERY: f32 = 3.5;
const WALL_HOP: f32 = 1.4;
/// How far apart the points of a tumbleweed's way are (m).
const TUMBLE_STEP: f32 = 1.0;

/// The colour of the tumbleweeds (sRGB).
const STRAW: Color = Color::srgb(0.66, 0.53, 0.33);

/// The roadside of a desert of the American West, as in West Way (Moto
/// Racer): gas stations, oil pumpjacks nodding on the dunes, highway
/// viaducts across the road, adobe pueblos, diamond warning signs before
/// the bends, cacti, and tumbleweeds rolling across the road.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Desert {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub gas_stations: &'static [GasStation],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pumpjacks: &'static [Pumpjack],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub overpasses: &'static [Overpass],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pueblos: &'static [Pueblo],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub buildings: &'static [Building],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub curve_signs: &'static [CurveSign],
    pub cacti: Cacti,
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub tumbleweeds: &'static [Tumbleweed],
}

/// Saguaro cacti beside the road: about `count` of them, scattered along
/// `spans` either side, on fairly level ground clear of the roads.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cacti {
    pub count: usize,
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub spans: &'static [Span],
}

/// A tumbleweed blown across the road `along` the lap, rolling and bouncing
/// from `reach` metres out on one side to as far on the other, and again.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tumbleweed {
    pub along: f32,
    pub reach: f32,
}

/// A gas station beside the road, `lateral` metres from its centre line on
/// `side`, facing it: pumps under a canopy, a shop behind them and a tall
/// sign by the road.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GasStation {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
}

/// An oil pumpjack at `position` (x, z), its beam nodding towards
/// `heading` (see [`motorust_engine::geometry`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pumpjack {
    pub position: Vec2,
    pub heading: f32,
}

/// A concrete highway viaduct across the road `along` the lap, the bottom
/// of its deck `height` metres over the road, from one rock wall into the
/// other on columns beyond the walls (put a [`Cutting`](motorust_engine::world::scenery::Cutting) on both sides
/// first).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overpass {
    pub along: f32,
    pub height: f32,
}

/// An adobe pueblo beside the road, `lateral` metres from its centre line on
/// `side`: flat-roofed houses of earth, some of two floors, with beams
/// sticking out under their roofs, ladders and a dry tree.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pueblo {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
}

/// A building beside the road, `lateral` metres from its centre line on
/// `side`, facing it.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub kind: BuildingKind,
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
}

/// What a [`Building`] is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum BuildingKind {
    /// A false-front general store with its porch and boardwalk.
    GeneralStore,
    /// A small assay office, its window barred.
    AssayOffice,
    /// A wooden water tank on its timber tower.
    WaterTower,
    /// A stamp mill, its timber building stepping down a slope.
    StampMill,
    /// A farm windpump, its many-bladed wheel turning to face the road.
    Windpump,
    /// An old covered wagon, side on to the road.
    Wagon,
    /// A small stone powder house, its iron door to the road.
    DynamiteShed,
    /// A cattle skull nailed to a post.
    SkullSign,
    /// A natural arch of red sandstone, 30 m high, far off.
    RockArch,
}

impl BuildingKind {
    /// Its piece of the pack, and half its size across the road and along
    /// it (m, the piece's Z and X).
    fn piece(self) -> (&'static str, Vec2) {
        match self {
            Self::GeneralStore => ("gm_general_store", Vec2::new(6.35, 4.7)),
            Self::AssayOffice => ("gm_assay_office", Vec2::new(3.0, 2.25)),
            Self::WaterTower => ("gm_water_tower", Vec2::new(2.8, 3.4)),
            Self::StampMill => ("gm_stamp_mill", Vec2::new(5.65, 6.15)),
            Self::Windpump => (WINDPUMP, Vec2::new(1.55, 2.75)),
            Self::Wagon => ("gm_wagon", Vec2::new(1.35, 2.55)),
            Self::DynamiteShed => ("gm_dynamite_shed", Vec2::new(1.8, 1.8)),
            Self::SkullSign => ("gm_skull_sign", Vec2::new(0.4, 0.9)),
            Self::RockArch => ("gm_rock_arch", Vec2::new(4.35, 14.55)),
        }
    }
}

/// A diamond warning sign before a bend that way, high on a post on its
/// outside, `along` the lap.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CurveSign {
    pub along: f32,
    pub direction: ChevronDirection,
    pub color: SignColor,
}

/// The colour of a diamond warning sign: green with a white arrow for a
/// bend, yellow with a black one for a sharp one, red with a white one for
/// a hairpin.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, serde::Deserialize)]
pub enum SignColor {
    Green,
    Yellow,
    Red,
}

/// The desert's own systems: the pumpjacks nodding and the tumbleweeds
/// rolling.
pub struct DesertPlugin;

impl Plugin for DesertPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (pump, tumble));
    }
}

/// A pumpjack's walking beam, nodding about its pivot as its crank turns.
#[derive(Component)]
pub struct Nod {
    phase: f32,
}

/// A pumpjack's crank, turning about the axle across it.
#[derive(Component)]
pub struct Crank {
    phase: f32,
}

/// A tumbleweed rolling across the road along its way, over and over.
#[derive(Component)]
pub struct Tumbling {
    /// The ground along its way, a point every [`TUMBLE_STEP`] metres, and
    /// how much higher it hops there (over the walls).
    way: Vec<(Vec3, f32)>,
    /// The axis it rolls about, across its way.
    axis: Vec3,
    /// How far along its way it is at the start (m).
    phase: f32,
}

impl Tumbling {
    /// Where its middle is, and how far it has rolled (m), after `time`
    /// seconds: along its way at [`TUMBLE_SPEED`], bouncing, and back to the
    /// start once at the end.
    fn at(&self, time: f32) -> (Vec3, f32) {
        let length = (self.way.len() - 1) as f32 * TUMBLE_STEP;
        let rolled = (time * TUMBLE_SPEED + self.phase).rem_euclid(length);
        let k = ((rolled / TUMBLE_STEP) as usize).min(self.way.len() - 2);
        let t = rolled / TUMBLE_STEP - k as f32;
        let (a, hop_a) = self.way[k];
        let (b, hop_b) = self.way[k + 1];
        let bounce = BOUNCE * (std::f32::consts::PI * rolled / BOUNCE_EVERY).sin().abs();
        let lift = TUMBLE_RADIUS + bounce + hop_a.lerp(hop_b, t);
        (a.lerp(b, t) + Vec3::Y * lift, rolled)
    }
}

/// Rolls the tumbleweeds along their ways, shrinking them away at the ends
/// so that they do not pop out of nowhere.
pub fn tumble(time: Res<Time>, mut weeds: Query<(&mut Transform, &Tumbling)>) {
    let elapsed = time.elapsed_secs();
    for (mut transform, weed) in &mut weeds {
        let (at, rolled) = weed.at(elapsed);
        let length = (weed.way.len() - 1) as f32 * TUMBLE_STEP;
        transform.translation = at;
        transform.rotation = Quat::from_axis_angle(weed.axis, rolled / TUMBLE_RADIUS);
        transform.scale =
            Vec3::splat(smoothstep(0.0, 4.0, rolled) * smoothstep(0.0, 4.0, length - rolled));
    }
}

/// How far a pumpjack's beam is tilted (rad, its head up) when its crank
/// has turned `angle` radians: it rises and falls once a turn.
fn nod_angle(angle: f32) -> f32 {
    NOD * angle.sin()
}

/// Nods the pumpjacks' beams and turns their cranks, together.
pub fn pump(
    time: Res<Time>,
    mut beams: Query<(&mut Transform, &Nod), Without<Crank>>,
    mut cranks: Query<(&mut Transform, &Crank), Without<Nod>>,
) {
    let turned = time.elapsed_secs() * CRANK_RATE;
    for (mut transform, nod) in &mut beams {
        transform.rotation = Quat::from_rotation_x(-nod_angle(turned + nod.phase));
    }
    for (mut transform, crank) in &mut cranks {
        transform.rotation = Quat::from_rotation_x(-(turned + crank.phase));
    }
}

impl Theme for Desert {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    /// Puts the desert's works by the road, and returns the ground each one
    /// takes, so that nothing else is put there.
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        spawn_desert(world, track, terrain, self, assets)
    }
}

/// Puts the desert's works by the road (see [`Theme::spawn`]).
fn spawn_desert(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    desert: &Desert,
    assets: &mut Assets3d,
) -> Vec<Footprint> {
    let painted = assets.materials.add(StandardMaterial {
        perceptual_roughness: 0.85,
        ..default()
    });
    // The pack's reference copied out of `assets`, so that its pieces can
    // be placed while `assets` is lent on.
    let packs = assets.packs;
    let pack = packs.get(PACK);
    let mirrored = &mut assets.mirrored;
    let mut taken = Vec::new();
    for station in desert.gas_stations {
        let (spot, placed) = facing_road(
            track,
            terrain,
            station.along,
            station.side.sign() * station.lateral,
            GAS_STATION_HALF,
        );
        spawn_piece(world, pack, GAS_STATION, placed, mirrored);
        taken.push((spot, 15.0));
    }
    spawn_pumpjacks(world, terrain, desert, pack, mirrored);
    taken.extend(desert.pumpjacks.iter().map(|jack| (jack.position, 8.0)));
    for overpass in desert.overpasses {
        spawn_piece(
            world,
            pack,
            VIADUCT,
            viaduct_placed(track, overpass),
            mirrored,
        );
    }
    for pueblo in desert.pueblos {
        let (spot, placed) = facing_road(
            track,
            terrain,
            pueblo.along,
            pueblo.side.sign() * pueblo.lateral,
            PUEBLO_HALF,
        );
        spawn_piece(world, pack, PUEBLO, placed, mirrored);
        taken.push((spot, 24.0));
    }
    for building in desert.buildings {
        let (name, half) = building.kind.piece();
        let (spot, placed) = facing_road(
            track,
            terrain,
            building.along,
            building.side.sign() * building.lateral,
            half,
        );
        spawn_piece(world, pack, name, placed, mirrored);
        if building.kind == BuildingKind::Windpump {
            spawn_windpump_wheel(world, pack, placed);
        }
        taken.push((spot, half.length() + 1.0));
    }
    taken.extend(spawn_cacti(
        world,
        track,
        terrain,
        &desert.cacti,
        &taken,
        pack,
    ));
    spawn_curve_signs(world, track, terrain, desert.curve_signs, pack, assets);
    spawn_tumbleweeds(world, track, terrain, desert.tumbleweeds, &painted, assets);
    taken
}

/// Where something `lateral` metres from the centre line on `side` of the
/// point `along` the lap stands, and its frame: X towards the road, Z along
/// it, Y up.
pub(crate) fn beside_road(track: &Track, along: f32, lateral: f32) -> (Vec2, Quat) {
    let index = track.index_at(along);
    let spot = track.offset_point(index, lateral);
    let toward_road = (track.offset_point(index, 0.0) - spot).normalize_or(Vec2::X);
    let x = Vec3::new(toward_road.x, 0.0, toward_road.y);
    (
        spot,
        Quat::from_mat3(&Mat3::from_cols(x, Vec3::Y, x.cross(Vec3::Y))),
    )
}

/// The lowest ground under the corners of a rectangle `half` (x, z) about
/// `spot`, in the frame `rotation`.
pub(crate) fn lowest_ground(terrain: &Terrain, spot: Vec2, rotation: Quat, half: Vec2) -> f32 {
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

/// Where a building of the pack (a gas station, a pueblo) beside the road
/// stands, `lateral` metres from its centre line `along` the lap, and how
/// it is placed: facing the road, on the lowest ground under its corners
/// (`half` its size, across and along the road), a little sunk into it.
pub(crate) fn facing_road(
    track: &Track,
    terrain: &Terrain,
    along: f32,
    lateral: f32,
    half: Vec2,
) -> (Vec2, Transform) {
    let (spot, rotation) = beside_road(track, along, lateral);
    // Its front (+Z) towards the road (X).
    let rotation = rotation * Quat::from_rotation_y(FRAC_PI_2);
    let base = lowest_ground(terrain, spot, rotation, half) - SUNK;
    (
        spot,
        Transform::from_xyz(spot.x, base, spot.y).with_rotation(rotation),
    )
}

/// A windpump's wheel, turning about its hub (`WINDPUMP_HUB`), on the
/// windpump `placed`.
fn spawn_windpump_wheel(world: &mut ChildSpawnerCommands, pack: &PropPack, placed: Transform) {
    // Laid so that the turning's up (Y) is the wheel's axle (Z), and back.
    let laid = Quat::from_rotation_x(FRAC_PI_2);
    world
        .spawn((placed, Visibility::default()))
        .with_children(|windpump| {
            windpump
                .spawn((
                    Transform::from_translation(WINDPUMP_HUB).with_rotation(laid),
                    Visibility::default(),
                    Spin(WINDPUMP_SPIN),
                ))
                .with_child((
                    Mesh3d(pack.piece(WINDPUMP_WHEEL).mesh.clone()),
                    MeshMaterial3d(pack.material.clone()),
                    Transform::from_rotation(laid.inverse())
                        .with_translation(-(laid.inverse() * WINDPUMP_HUB)),
                ));
        });
}

/// The pumpjacks (Meshy's): each a frame on a skid with its samson post,
/// its walking beam nodding about the bearing on top of the post, with the
/// horse's head over the well, and its crank turning on the gearbox, a
/// quarter turn ahead of the beam, so that its pins go up and down with the
/// pitman arms.
fn spawn_pumpjacks(
    world: &mut ChildSpawnerCommands,
    terrain: &Terrain,
    desert: &Desert,
    pack: &PropPack,
    mirrored: &mut Vec<MirrorPoint>,
) {
    let (beam, crank) = (pack.piece(PUMPJACK_BEAM), pack.piece(PUMPJACK_CRANK));
    // The beam's horse's head is to its -X: turned to +Z, the well's way.
    let turned = Quat::from_rotation_y(FRAC_PI_2);
    for (k, jack) in desert.pumpjacks.iter().enumerate() {
        let base = terrain.height(jack.position) - SUNK;
        // Its +Z, where the well is, the way it faces.
        let rotation = Quat::from_rotation_y(jack.heading + PI);
        // Each out of step with the others.
        let phase = random01(k as u32 * 7 + 3) * TAU;
        let placed =
            Transform::from_xyz(jack.position.x, base, jack.position.y).with_rotation(rotation);
        spawn_piece(world, pack, PUMPJACK_BASE, placed, mirrored);
        world
            .spawn((placed, Visibility::default()))
            .with_children(|parent| {
                parent
                    .spawn((
                        Transform::from_translation(PIVOT),
                        Visibility::default(),
                        Nod { phase },
                    ))
                    .with_child((
                        Mesh3d(beam.mesh.clone()),
                        MeshMaterial3d(pack.material.clone()),
                        Transform::from_rotation(turned).with_translation(-(turned * BEAM_PIVOT)),
                    ));
                parent
                    .spawn((
                        Transform::from_translation(CRANK),
                        Visibility::default(),
                        Crank {
                            phase: phase + FRAC_PI_2,
                        },
                    ))
                    .with_child((
                        Mesh3d(crank.mesh.clone()),
                        MeshMaterial3d(pack.material.clone()),
                        Transform::from_translation(-CRANK_AXLE),
                    ));
            });
    }
}

/// Where a viaduct (Meshy's) stands: across the road, the underside of its
/// deck `height` metres over it, its columns beyond the walls, their feet
/// down in the rock.
fn viaduct_placed(track: &Track, overpass: &Overpass) -> Transform {
    let index = track.index_at(overpass.along);
    let center = track.surface_point(index, 0.0);
    let (_, heading) = track.pose_at(index);
    let ahead = forward(heading);
    let left = Vec3::new(-ahead.y, 0.0, ahead.x);
    Transform::from_xyz(
        center.x,
        center.y + overpass.height - VIADUCT_UNDERSIDE,
        center.z,
    )
    .with_rotation(Quat::from_mat3(&Mat3::from_cols(
        left,
        Vec3::Y,
        left.cross(Vec3::Y),
    )))
}

/// Where the cacti stand: the point, which way each is turned, how big it is
/// and its shape. Along the spans, either side, scattered out from the
/// road, on fairly level dry ground clear of every road and of the ground
/// `taken`.
fn cactus_spots(
    track: &Track,
    terrain: &Terrain,
    cacti: &Cacti,
    taken: &[Footprint],
) -> Vec<(Vec2, f32, f32, u32)> {
    if cacti.spans.is_empty() {
        return Vec::new();
    }
    let lap = track.lap_length();
    let mut spots: Vec<(Vec2, f32, f32, u32)> = Vec::new();
    for k in 0..(cacti.count as u32 * 3) {
        if spots.len() >= cacti.count {
            break;
        }
        let r = |n: u32| random01(k * 13 + n + 7_919);
        let span = &cacti.spans[k as usize % cacti.spans.len()];
        let along = span.from + span.length(lap) * r(0);
        let side = if r(1) < 0.5 { 1.0 } else { -1.0 };
        let lateral = CACTUS_NEAR.lerp(CACTUS_FAR, r(2) * r(2));
        let point = track.offset_point(track.index_at(along), side * lateral);
        let ground = terrain.height(point);
        let level = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .into_iter()
            .all(|out| (terrain.height(point + out * 1.5) - ground).abs() < 0.8);
        let clear = track.nearest(point).distance > CACTUS_NEAR
            && taken
                .iter()
                .all(|&(at, reach)| at.distance(point) > reach + 3.0)
            && spots.iter().all(|&(at, ..)| at.distance(point) > 6.0);
        if level && clear && ground > SEA_LEVEL + 2.0 {
            spots.push((point, r(3) * TAU, 0.8 + 0.45 * r(4), k % CACTUS_SHAPES));
        }
    }
    spots
}

/// The cacti (Meshy's), sharing the pieces of their shapes. Returns the
/// ground they take.
fn spawn_cacti(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    cacti: &Cacti,
    taken: &[Footprint],
    pack: &PropPack,
) -> Vec<Footprint> {
    let spots = cactus_spots(track, terrain, cacti, taken);
    for &(point, turn, size, shape) in &spots {
        let piece = pack.piece(CACTI[shape as usize]);
        world.spawn((
            Transform::from_xyz(point.x, terrain.height(point) - SUNK, point.y)
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(Vec3::splat(size)),
            Mesh3d(piece.mesh.clone()),
            MeshMaterial3d(pack.material.clone()),
        ));
    }
    spots.iter().map(|&(point, ..)| (point, 2.0)).collect()
}

/// A tumbleweed: a ball of dry twigs tangled together.
fn tumbleweed_mesh() -> Mesh {
    let mut mesh = MeshBuilder::default();
    let on_ball = |k: u32| {
        let (a, b) = (random01(k) * TAU, (2.0 * random01(k + 1) - 1.0).acos());
        Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin()) * TUMBLE_RADIUS
    };
    for k in 0..70 {
        mesh.beam(on_ball(k * 4), on_ball(k * 4 + 2), 0.035, 0.035, STRAW);
    }
    mesh.build()
}

/// The way of a tumbleweed across the road: the ground every
/// [`TUMBLE_STEP`] metres from `reach` out on one side to as far on the
/// other, slanting a little with the wind, and how much higher it hops
/// there, over the walls.
fn tumble_way(
    track: &Track,
    terrain: &Terrain,
    weed: &Tumbleweed,
    from_left: bool,
) -> Vec<(Vec3, f32)> {
    let index = track.index_at(weed.along);
    let (_, heading) = track.pose_at(index);
    let ahead = forward(heading);
    let left = -ahead.perp();
    let across = if from_left { -left } else { left };
    let way = (across + ahead * 0.25).normalize();
    let start = track.offset_point(index, 0.0) - way * weed.reach;
    let steps = (2.0 * weed.reach / TUMBLE_STEP) as usize;
    (0..=steps)
        .map(|k| {
            let point = start + way * (k as f32 * TUMBLE_STEP);
            let nearest = track.nearest(point);
            // On the road, on its asphalt.
            let ground = if nearest.distance < track.half_width() {
                terrain.height(point).max(track.road_height(point))
            } else {
                terrain.height(point)
            };
            let wall = track.edge_beside(&nearest);
            let hop = WALL_HOP * (1.0 - ((nearest.distance - wall).abs() / 2.0).min(1.0));
            (Vec3::new(point.x, ground, point.y), hop)
        })
        .collect()
}

/// The tumbleweeds, sharing one mesh, each blown across the road its way.
fn spawn_tumbleweeds(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    weeds: &[Tumbleweed],
    painted: &Handle<StandardMaterial>,
    assets: &mut Assets3d,
) {
    if weeds.is_empty() {
        return;
    }
    let mesh = assets.meshes.add(tumbleweed_mesh());
    for (k, weed) in weeds.iter().enumerate() {
        let way = tumble_way(track, terrain, weed, k % 2 == 0);
        let first = way[0].0;
        let heading = (way[way.len() - 1].0 - first).normalize_or(Vec3::X);
        world.spawn((
            Transform::from_translation(first),
            Visibility::default(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(painted.clone()),
            Tumbling {
                axis: Vec3::Y.cross(heading).normalize_or(Vec3::X),
                phase: random01(k as u32 * 17 + 5) * 2.0 * weed.reach,
                way,
            },
        ));
    }
}

/// The diamond warning signs, high on their posts on the outside of each
/// bend, turned a little towards the road.
fn spawn_curve_signs(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    signs: &[CurveSign],
    pack: &PropPack,
    assets: &mut Assets3d,
) {
    if signs.is_empty() {
        return;
    }
    // Its picture just before the board's front.
    let front = SIGN_FRONT + 0.02;
    let mut face = MeshBuilder::default();
    let half = SIGN_SIZE / 2.0;
    face.quad(
        [
            (
                Vec3::new(-half, SIGN_HEIGHT - half, front),
                Vec2::new(0.0, 1.0),
            ),
            (
                Vec3::new(half, SIGN_HEIGHT - half, front),
                Vec2::new(1.0, 1.0),
            ),
            (
                Vec3::new(half, SIGN_HEIGHT + half, front),
                Vec2::new(1.0, 0.0),
            ),
            (Vec3::new(-half, SIGN_HEIGHT + half, front), Vec2::ZERO),
        ],
        Vec3::Z,
        Color::WHITE,
    );
    let face = assets.meshes.add(face.build());
    let post = pack.piece(CURVE_SIGN);
    let mut faces: Vec<((SignColor, ChevronDirection), Handle<StandardMaterial>)> = Vec::new();
    for sign in signs {
        let key = (sign.color, sign.direction);
        let material = match faces.iter().find(|(k, _)| *k == key) {
            Some((_, material)) => material.clone(),
            None => {
                let image = assets.images.add(diamond_image(sign.color, sign.direction));
                let material = assets.materials.add(StandardMaterial {
                    base_color_texture: Some(image),
                    alpha_mode: AlphaMode::Mask(0.5),
                    perceptual_roughness: 0.5,
                    double_sided: true,
                    cull_mode: None,
                    ..default()
                });
                faces.push((key, material.clone()));
                material
            }
        };
        // On the outside of the bend.
        let side = match sign.direction {
            ChevronDirection::Left => -1.0,
            ChevronDirection::Right => 1.0,
        };
        let index = track.index_at(sign.along);
        let point = track.offset_point(index, side * SIGN_LATERAL);
        let base = terrain.height(point);
        let (_, heading) = track.pose_at(index);
        world.spawn((
            Transform::from_xyz(point.x, base, point.y)
                .with_rotation(Quat::from_rotation_y(heading + side * 0.35)),
            Visibility::default(),
            children![
                (Mesh3d(face.clone()), MeshMaterial3d(material)),
                (
                    Mesh3d(post.mesh.clone()),
                    MeshMaterial3d(pack.material.clone())
                ),
            ],
        ));
    }
}

/// The picture on a diamond warning sign: a diamond in its colour with a
/// pale border, and an arrow going up and bending the way of the bend; the
/// corners outside the diamond are clear.
fn diamond_image(color: SignColor, direction: ChevronDirection) -> Image {
    let (paper, ink) = match color {
        SignColor::Green => ([22, 120, 52], [245, 245, 240]),
        SignColor::Yellow => ([248, 200, 20], [20, 20, 22]),
        SignColor::Red => ([214, 60, 24], [245, 245, 240]),
    };
    let mirror = match direction {
        ChevronDirection::Left => -1.0,
        ChevronDirection::Right => 1.0,
    };
    let size = SIGN_PIXELS;
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            // Up is +v, the way of the bend +u.
            let u = mirror * ((x as f32 + 0.5) / size as f32 * 2.0 - 1.0);
            let v = 1.0 - (y as f32 + 0.5) / size as f32 * 2.0;
            let pixel = match diamond_pixel(u, v) {
                Mark::Clear => [0, 0, 0, 0],
                Mark::Border | Mark::Arrow => [ink[0], ink[1], ink[2], 255],
                Mark::Paper => [paper[0], paper[1], paper[2], 255],
            };
            data.extend(pixel);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    generate_mipmaps(&mut image);
    image
}

/// What is at a point of a diamond sign's picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    Clear,
    Border,
    Paper,
    Arrow,
}

/// What is at (`u`, `v`) of a diamond sign's picture, both from -1 to 1, up
/// +v, with its arrow bending towards +u.
fn diamond_pixel(u: f32, v: f32) -> Mark {
    let diamond = u.abs() + v.abs();
    if diamond > 0.97 {
        return Mark::Clear;
    }
    if diamond > 0.86 {
        return Mark::Border;
    }
    const THICK: f32 = 0.075;
    // The shaft, up from below the middle.
    let shaft = (u + 0.1).abs() < THICK && (-0.5..0.06).contains(&v);
    // The bend: a quarter of a ring from the top of the shaft to the right.
    let to_bend = Vec2::new(u - 0.1, v - 0.06);
    let bend = (to_bend.length() - 0.2).abs() < THICK && u < 0.1 && v > 0.06;
    // Then right to the head.
    let across = (v - 0.26).abs() < THICK && (0.1..0.3).contains(&u);
    // The head, a triangle pointing right.
    let head = (0.26..0.5).contains(&u) && (v - 0.26).abs() < 0.22 * (0.5 - u) / 0.24;
    if shaft || bend || across || head {
        Mark::Arrow
    } else {
        Mark::Paper
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;

    /// The circuit with a desert, its track and its terrain.
    fn desert_circuit() -> (&'static Scenery, &'static Desert, Track, Terrain) {
        let circuit = CIRCUITS
            .iter()
            .find(|circuit| circuit.scenery.themes.get::<Desert>().is_some())
            .expect("a circuit runs through a desert");
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let desert = circuit.scenery.themes.get::<Desert>().unwrap();
        (&circuit.scenery, desert, track, terrain)
    }

    #[test]
    fn the_viaduct_leaves_the_road_clear_and_the_buildings_take_their_ground() {
        use crate::game::mine::piece_corners;
        for name in [PUMPJACK_BASE, PUMPJACK_BEAM, PUMPJACK_CRANK]
            .into_iter()
            .chain(CACTI)
        {
            assert!(!piece_corners(name).is_empty(), "{name}");
        }
        // The windpump's wheel round its hub, where it turns.
        let wheel = piece_corners(WINDPUMP_WHEEL);
        let (low, high) = wheel
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(low, high), point| {
                (low.min(*point), high.max(*point))
            });
        let middle = (low + high) / 2.0;
        assert!(middle.xy().distance(WINDPUMP_HUB.xy()) < 0.2, "{middle}");
        for kind in [
            BuildingKind::GeneralStore,
            BuildingKind::AssayOffice,
            BuildingKind::WaterTower,
            BuildingKind::StampMill,
            BuildingKind::Windpump,
            BuildingKind::Wagon,
            BuildingKind::DynamiteShed,
            BuildingKind::SkullSign,
            BuildingKind::RockArch,
        ] {
            let (name, half) = kind.piece();
            for point in piece_corners(name) {
                assert!(point.z.abs() <= half.x + 0.05, "{name} {point}");
                assert!(point.x.abs() <= half.y + 0.05, "{name} {point}");
            }
        }
        // The sign's picture over its board: as high, just before it.
        let sign = piece_corners(CURVE_SIGN);
        let top = sign.iter().map(|point| point.y).fold(0.0, f32::max);
        assert!(
            (top - (SIGN_HEIGHT + SIGN_SIZE / 2.0)).abs() < 0.15,
            "{top}"
        );
        let front = sign.iter().map(|point| point.z).fold(f32::MIN, f32::max);
        assert!((front - SIGN_FRONT).abs() < 0.02, "{front}");
        // Nothing of the viaduct under its deck between the road's walls:
        // its columns stand beyond them; and its deck as long as it is said.
        let viaduct = piece_corners(VIADUCT);
        let under = viaduct
            .iter()
            .filter(|point| point.x.abs() < WALL_DISTANCE + 1.0)
            .map(|point| point.y)
            .fold(f32::MAX, f32::min);
        assert!((under - VIADUCT_UNDERSIDE).abs() < 0.05, "{under}");
        let reach = viaduct
            .iter()
            .map(|point| point.x.abs())
            .fold(0.0, f32::max);
        assert!((reach - VIADUCT_REACH).abs() < 0.05, "{reach}");
        // The gas station and the pueblo within the ground they stand on,
        // turned to face the road: their Z across it, their X along it.
        for (name, half) in [(GAS_STATION, GAS_STATION_HALF), (PUEBLO, PUEBLO_HALF)] {
            for point in piece_corners(name) {
                assert!(point.z.abs() <= half.x + 0.05, "{name} {point}");
                assert!(point.x.abs() <= half.y + 0.05, "{name} {point}");
            }
        }
    }

    #[test]
    fn a_pumpjack_s_beam_rises_and_falls_once_a_turn_of_its_crank() {
        crate::game::register();
        assert_eq!(nod_angle(0.0), 0.0);
        assert!((nod_angle(FRAC_PI_2) - NOD).abs() < 1e-6);
        assert!((nod_angle(3.0 * FRAC_PI_2) + NOD).abs() < 1e-6);
        assert!((nod_angle(1.0) - nod_angle(1.0 + TAU)).abs() < 1e-5);
    }

    #[test]
    fn diamond_signs_point_the_way_of_the_bend() {
        crate::game::register();
        // The corners are clear, the middle of the diamond is the sign's
        // colour, and the arrow's head is on the side of the bend.
        assert_eq!(diamond_pixel(0.95, 0.95), Mark::Clear);
        assert_eq!(diamond_pixel(0.0, 0.91), Mark::Border);
        assert_eq!(diamond_pixel(0.0, -0.7), Mark::Paper);
        assert_eq!(diamond_pixel(-0.1, -0.3), Mark::Arrow);
        assert_eq!(diamond_pixel(0.38, 0.26), Mark::Arrow);
        assert_eq!(diamond_pixel(-0.38, 0.26), Mark::Paper);
        for direction in [ChevronDirection::Left, ChevronDirection::Right] {
            let image = diamond_image(SignColor::Green, direction);
            let data = image.data.as_ref().unwrap();
            let size = SIGN_PIXELS as usize;
            let pixel = |x: usize, y: usize| &data[(y * size + x) * 4..(y * size + x) * 4 + 4];
            assert_eq!(pixel(2, 2)[3], 0, "a clear corner");
            // The head: right of the middle for a bend to the right.
            let (right, left) = (size * 69 / 100, size * 31 / 100);
            let row = size * 37 / 100;
            let white = |p: &[u8]| p[0] > 200 && p[1] > 200;
            match direction {
                ChevronDirection::Right => {
                    assert!(white(pixel(right, row)) && !white(pixel(left, row)))
                }
                ChevronDirection::Left => {
                    assert!(white(pixel(left, row)) && !white(pixel(right, row)))
                }
            }
        }
    }

    #[test]
    fn the_desert_s_works_stand_clear_of_the_roads_on_the_ground() {
        crate::game::register();
        let (_, desert, track, terrain) = desert_circuit();
        assert!(!desert.gas_stations.is_empty() && !desert.pumpjacks.is_empty());
        assert!(!desert.pueblos.is_empty() && !desert.curve_signs.is_empty());
        // Gas stations and pueblos: none of what they take reaches a road's
        // walls.
        for (along, side, lateral, reach) in desert
            .gas_stations
            .iter()
            .map(|s| (s.along, s.side, s.lateral, 12.5))
            .chain(
                desert
                    .pueblos
                    .iter()
                    .map(|p| (p.along, p.side, p.lateral, 18.0)),
            )
        {
            let (spot, _) = beside_road(&track, along, side.sign() * lateral);
            let nearest = track.nearest(spot);
            assert!(
                nearest.distance - reach > WALL_DISTANCE + 1.0,
                "at {along} m: {} m from a road",
                nearest.distance
            );
        }
        // The buildings: clear of the walls, on ground none too steep (a
        // stamp mill steps down a slope).
        assert!(!desert.buildings.is_empty());
        for building in desert.buildings {
            let (_, half) = building.kind.piece();
            let lateral = building.side.sign() * building.lateral;
            let (spot, rotation) = beside_road(&track, building.along, lateral);
            let nearest = track.nearest(spot);
            assert!(
                nearest.distance - half.length() > WALL_DISTANCE + 1.0,
                "{:?} at {}: {} m from a road",
                building.kind,
                building.along,
                nearest.distance
            );
            let low = lowest_ground(&terrain, spot, rotation, half);
            let high = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .into_iter()
                .map(|(sx, sz)| {
                    let corner = rotation * Vec3::new(sx * half.x, 0.0, sz * half.y);
                    terrain.height(spot + Vec2::new(corner.x, corner.z))
                })
                .fold(f32::MIN, f32::max);
            let steep = if building.kind == BuildingKind::StampMill {
                6.0
            } else {
                2.0
            };
            assert!(
                high - low < steep,
                "{:?} at {}: {} m from its lowest corner to its highest",
                building.kind,
                building.along,
                high - low
            );
        }
        // None on another, nor on a pumpjack.
        let spots: Vec<(Vec2, f32)> = desert
            .buildings
            .iter()
            .map(|building| {
                let lateral = building.side.sign() * building.lateral;
                (
                    beside_road(&track, building.along, lateral).0,
                    building.kind.piece().1.length(),
                )
            })
            .collect();
        for (k, (spot, reach)) in spots.iter().enumerate() {
            for (other, far) in &spots[k + 1..] {
                assert!(spot.distance(*other) > reach + far, "{spot} and {other}");
            }
            for jack in desert.pumpjacks {
                assert!(spot.distance(jack.position) > reach + 8.0, "{spot}");
            }
        }
        // The pumpjacks stand on fairly level ground, away from the roads.
        for jack in desert.pumpjacks {
            assert!(track.nearest(jack.position).distance > WALL_DISTANCE + 15.0);
            let heights: Vec<f32> = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                .into_iter()
                .map(|out| terrain.height(jack.position + out * 4.0))
                .collect();
            let spread = heights.iter().copied().fold(f32::MIN, f32::max)
                - heights.iter().copied().fold(f32::MAX, f32::min);
            assert!(spread < 2.5, "{:?}: {spread} m across", jack.position);
        }
    }

    #[test]
    fn viaducts_run_high_over_the_road_into_rock_on_both_sides() {
        crate::game::register();
        let (_, desert, track, terrain) = desert_circuit();
        assert!(!desert.overpasses.is_empty());
        for overpass in desert.overpasses {
            let index = track.index_at(overpass.along);
            let road = track.surface_point(index, 0.0).y;
            assert!(overpass.height > 7.0, "room under it for a bike flying");
            // At the ends of its deck, inside rock higher than its top.
            let top = road + overpass.height + VIADUCT_DEPTH;
            for side in [-1.0, 1.0] {
                let end = track.offset_point(index, side * (VIADUCT_REACH - 2.0));
                assert!(
                    terrain.height(end) > top,
                    "at {} m: rock {} under a deck at {top}",
                    overpass.along,
                    terrain.height(end)
                );
            }
        }
    }

    #[test]
    fn cacti_stand_on_level_dry_ground_clear_of_the_roads() {
        crate::game::register();
        let (_, desert, track, terrain) = desert_circuit();
        let spots = cactus_spots(&track, &terrain, &desert.cacti, &[]);
        assert!(
            spots.len() * 2 >= desert.cacti.count,
            "{} cacti",
            spots.len()
        );
        for &(point, _, size, shape) in &spots {
            assert!(track.nearest(point).distance > CACTUS_NEAR, "{point:?}");
            assert!(terrain.height(point) > SEA_LEVEL + 2.0);
            assert!(shape < CACTUS_SHAPES && (0.8..1.3).contains(&size));
        }
    }

    #[test]
    fn tumbleweeds_roll_across_the_road_and_hop_over_its_walls() {
        crate::game::register();
        let (_, desert, track, terrain) = desert_circuit();
        assert!(!desert.tumbleweeds.is_empty());
        for (k, weed) in desert.tumbleweeds.iter().enumerate() {
            let way = tumble_way(&track, &terrain, weed, k % 2 == 0);
            // From one side of the road to the other, over its middle.
            let side = |point: Vec3| track.nearest(Vec2::new(point.x, point.z)).lateral.signum();
            assert_eq!(
                side(way[0].0),
                -side(way[way.len() - 1].0),
                "at {} m",
                weed.along
            );
            let flat = |point: Vec3| Vec2::new(point.x, point.z);
            assert!(
                way.iter()
                    .any(|&(p, _)| track.distance_to_centerline(flat(p)) < 1.5)
            );
            // Over the walls it is up off the ground.
            let rolling = Tumbling {
                way: way.clone(),
                axis: Vec3::X,
                phase: 0.0,
            };
            let length = (way.len() - 1) as f32 * TUMBLE_STEP;
            for step in 0..(length / TUMBLE_SPEED / 0.02) as usize {
                let (at, _) = rolling.at(step as f32 * 0.02);
                let nearest = track.nearest(flat(at));
                let ground = terrain.height(flat(at));
                assert!(at.y - TUMBLE_RADIUS > ground - 0.3, "at {} m", weed.along);
                if (nearest.distance - track.edge_beside(&nearest)).abs() < 0.3 {
                    assert!(at.y - TUMBLE_RADIUS > ground + 1.0, "at {} m", weed.along);
                }
            }
        }
    }

    #[test]
    fn curve_signs_stand_before_bends_their_way() {
        crate::game::register();
        let (_, desert, track, _) = desert_circuit();
        for sign in desert.curve_signs {
            // Within the next 150 m the road bends the way the arrow says:
            // the first sharp bend ahead.
            let index = track.index_at(sign.along);
            let ahead = (0..75)
                .map(|k| {
                    let curvature = track.curvature(index + k);
                    track.smoothed_curvature(index + k, 3).copysign(curvature)
                })
                .find(|curvature| curvature.abs() > 1.0 / 120.0)
                .unwrap_or(0.0);
            let way = match sign.direction {
                ChevronDirection::Left => 1.0,
                ChevronDirection::Right => -1.0,
            };
            assert!(ahead * way > 0.0, "at {} m: {ahead}", sign.along);
        }
    }
}
