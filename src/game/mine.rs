//! The works of a mine around the road ([`Mine`]): rail lines beside it with
//! trains of ore carts rolling up and down them, timber trestles carrying a
//! rail across the road from one rock wall to the other with a cart going
//! over and back, headframes over the shafts with their winding wheels
//! turning, lanterns on posts, and piles of crates, barrels and ore.
//!
//! The trestles, the headframes with their winding wheels, the ore carts,
//! the lanterns and the piles are Meshy's models, in the pack [`PACK`] (see
//! `docs/gold-mine-props.md`); the rails are built here, each line one mesh
//! coloured vertex by vertex, so each costs a single draw.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a circuit's file
//! writes it in its `themes` as `"mine": (...)`. The halls of its
//! excavation are the engine's ([`motorust_engine::world::scenery::Scenery::halls`]).

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use bevy::prelude::*;

use crate::game::desert::beside_road;
use motorust_engine::geometry::{forward, random01};
use motorust_engine::track::{Track, WALL_DISTANCE};
use motorust_engine::world::Assets3d;
use motorust_engine::world::landmarks::Spin;
use motorust_engine::world::mirror::MirrorPoint;
use motorust_engine::world::prop_pack::PropPack;
use motorust_engine::world::props::{Footprint, row_points};
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Row, Scenery, Side, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::{Stage, Theme};

/// The works of a mine: rails with ore carts rolling on them, timber
/// trestles carrying a rail over the road, headframes over the shafts,
/// lanterns on posts, and piles of crates, barrels and ore. (The halls of
/// its excavation are the engine's,
/// [`Scenery::halls`](motorust_engine::world::scenery::Scenery::halls).)
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mine {
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rails: &'static [Rails],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub trestles: &'static [Trestle],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub headframes: &'static [Headframe],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub entrances: &'static [Entrance],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub lanterns: &'static [Row],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub piles: &'static [Pile],
}

/// A rail line beside the road over a span, `lateral` metres from its
/// centre line, with a train of `carts` ore carts and a locomotive at their
/// head rolling up and down it.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rails {
    pub span: Span,
    pub side: Side,
    pub lateral: f32,
    pub carts: u32,
}

/// A timber trestle carrying a rail across the road at `along`, from one
/// rock wall to the other, with an ore cart going over and back.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trestle {
    pub along: f32,
}

/// A headframe over a mine shaft: a timber tower with the winding wheels
/// turning on top, beside the road.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Headframe {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
}

/// A timbered adit into the rock wall beside the road (put a
/// [`Cutting`](motorust_engine::world::scenery::Cutting) on that side
/// first), `along` the lap, facing the road, rails coming out of it.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entrance {
    pub along: f32,
    pub side: Side,
}

/// What a pile beside the road is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum PileKind {
    /// Stacked crates, and barrels beside them.
    Supplies,
    /// A heap of ore with gold glinting in it.
    Ore,
}

/// A pile of something beside the road.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pile {
    pub along: f32,
    pub side: Side,
    pub lateral: f32,
    pub kind: PileKind,
}

/// Half the gauge of the rails (m), and how far the sleepers reach out and
/// how far apart they are (m).
const GAUGE: f32 = 0.45;
const SLEEPER_REACH: f32 = 0.85;
const SLEEPER_EVERY: f32 = 0.8;
/// How high the trestles carry their rail above the road (m), and how far
/// they reach to either side of its centre line, into the rock (m).
const TRESTLE_HEIGHT: f32 = 7.0;
const TRESTLE_REACH: f32 = WALL_DISTANCE + 13.0;
/// The cart on a trestle goes this far into the rock on either side (m).
const TRESTLE_RUN: f32 = WALL_DISTANCE + 10.0;
/// How fast the carts go at most (m/s), and how far apart the carts of a
/// train are (m).
const CART_SPEED: f32 = 4.0;
const CART_SPACING: f32 = 2.2;
/// The pack of Gold Mine's props (Meshy's), the mine's and the desert's
/// ([`crate::game::desert`]), and the pieces of it placed here.
pub(crate) const PACK: &str = "gold_mine";
const HEADFRAME: &str = "gm_headframe";
const SHEAVE_WHEEL: &str = "gm_sheave_wheel";
const TRESTLE: &str = "gm_trestle";
const ORE_CART: &str = "gm_ore_cart";
/// Where the headframe's winding wheel turns, between its two bearings,
/// from the headframe's origin (m), as `tools/import_gold_mine.py` prints
/// it; and the wheel's radius (m): its middle is that high over its own
/// origin.
const SHEAVE_AXLE: Vec3 = Vec3::new(-3.34, 19.14, 0.01);
const SHEAVE_RADIUS: f32 = 1.8;
/// How high the top of the trestle's deck is over its feet (m), as
/// `tools/import_gold_mine.py` prints it.
const TRESTLE_DECK: f32 = 21.88;
/// How far the rails' sleepers reach under the line their carts roll on
/// (m): the deck's top is this far under it.
const SLEEPER_DEPTH: f32 = 0.06;
/// How fast the winding wheels turn (rad/s).
const SHEAVE_SPIN: f32 = 0.9;
/// The lantern on its post and the lantern's glass, which glows, and where
/// the post's foot is from their origin (m), as `tools/import_gold_mine.py`
/// prints it.
const LANTERN_POST: &str = "gm_lantern_post";
const LANTERN_GLASS: &str = "gm_lantern_glass";
const POST_FOOT: Vec3 = Vec3::new(-0.01, 0.0, -0.54);
/// The piles' pieces: the stacked crates, the barrels and the heap of ore;
/// and how far they are sunk into the ground, so that none stands on a
/// corner over a slope (m).
const CRATES: &str = "gm_crates";
const BARRELS: &str = "gm_barrels";
const ORE_HEAP: &str = "gm_ore_heap";
const PILE_SUNK: f32 = 0.15;
/// The locomotive at the head of a rail line's train, and how far its
/// middle is from the last cart's (m).
const LOCOMOTIVE: &str = "gm_locomotive";
const LOCOMOTIVE_GAP: f32 = 2.7;
/// The adit, how far its front's face is from the road's centre line (m):
/// just behind the walls, where the rock rises; and how far that face is
/// before the piece's origin (m), its rails reaching out 1.6 m further, as
/// `tools/import_gold_mine.py` makes it.
const ENTRANCE: &str = "gm_mine_entrance";
const ENTRANCE_FACE: f32 = 13.5;
const ENTRANCE_FRONT: f32 = 8.5;

/// The colours of the works (sRGB).
const DARK_WOOD: Color = Color::srgb(0.3, 0.2, 0.13);
const STEEL: Color = Color::srgb(0.42, 0.42, 0.44);
const GRAVEL: Color = Color::srgb(0.36, 0.3, 0.27);

/// A line of rails in the world: points along it, and how far along it each
/// one is (m).
#[derive(Debug)]
pub struct RailPath {
    points: Vec<Vec3>,
    distances: Vec<f32>,
}

impl RailPath {
    fn new(points: Vec<Vec3>) -> Self {
        let mut distances = Vec::with_capacity(points.len());
        let mut total = 0.0;
        for (i, point) in points.iter().enumerate() {
            if i > 0 {
                total += point.distance(points[i - 1]);
            }
            distances.push(total);
        }
        Self { points, distances }
    }

    fn length(&self) -> f32 {
        self.distances.last().copied().unwrap_or(0.0)
    }

    /// The point `distance` metres along the line, and which way it goes
    /// there.
    fn at(&self, distance: f32) -> (Vec3, Vec3) {
        let distance = distance.clamp(0.0, self.length());
        let segment = self
            .distances
            .partition_point(|&d| d <= distance)
            .clamp(1, self.points.len() - 1);
        let (a, b) = (self.points[segment - 1], self.points[segment]);
        let span = self.distances[segment] - self.distances[segment - 1];
        let t = if span > 0.0 {
            (distance - self.distances[segment - 1]) / span
        } else {
            0.0
        };
        (a.lerp(b, t), (b - a).normalize_or(Vec3::Z))
    }
}

/// An ore cart: the line it rolls on, how far along its train, and when its
/// train sets off (s), so the trains do not all move together.
#[derive(Component)]
pub struct Cart {
    path: Arc<RailPath>,
    /// How far ahead of the train's tail it is (m), and how long the train
    /// is from its tail to its head (m).
    offset: f32,
    span: f32,
    phase: f32,
}

/// Where along its line a train is at `time` (m): it goes up and down the
/// line, slowing down at the ends and setting off again, at most at
/// [`CART_SPEED`].
fn train_distance(length: f32, time: f32) -> f32 {
    if length <= 0.0 {
        return 0.0;
    }
    let rate = 2.0 * CART_SPEED / length;
    length * 0.5 * (1.0 - (rate * time).cos())
}

/// The mine's own systems: the carts rolling along their rails.
pub struct MinePlugin;

impl Plugin for MinePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, roll_carts);
    }
}

/// Rolls the carts along their rails.
pub fn roll_carts(time: Res<Time>, mut carts: Query<(&Cart, &mut Transform)>) {
    for (cart, mut transform) in &mut carts {
        let train = cart.path.length() - cart.span;
        let along = train_distance(train, time.elapsed_secs() + cart.phase) + cart.offset;
        let (position, direction) = cart.path.at(along);
        transform.translation = position;
        transform.rotation = Transform::default()
            .looking_to(Vec3::new(direction.x, 0.0, direction.z), Vec3::Y)
            .rotation
            * Quat::from_rotation_x(direction.y.clamp(-0.5, 0.5).asin());
    }
}

impl Theme for Mine {
    /// After the houses, so that they do not keep off the mine's works (as
    /// it always was: the mining town stays as it stands).
    fn stage(&self) -> Stage {
        Stage::AfterHouses
    }

    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    /// Builds the works of the mine, and returns the ground they take.
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        spawn_mine(world, track, terrain, self, assets)
    }
}

/// Builds the works of the mine (see [`Theme::spawn`]).
fn spawn_mine(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    mine: &Mine,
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
    let mut seed = 0;
    for rails in mine.rails {
        let path = rail_path(track, terrain, rails);
        let mut builder = MeshBuilder::default();
        lay_rails(&mut builder, &path, true);
        world.spawn((
            Mesh3d(assets.meshes.add(builder.build())),
            MeshMaterial3d(painted.clone()),
        ));
        spawn_train(world, pack, path, rails.carts, true, &mut seed);
    }
    for trestle in mine.trestles {
        let (placed, mesh, path) = trestle_rails(track, trestle);
        spawn_piece(world, pack, TRESTLE, placed, &mut assets.mirrored);
        world.spawn((
            Mesh3d(assets.meshes.add(mesh)),
            MeshMaterial3d(painted.clone()),
        ));
        spawn_train(world, pack, path, 1, false, &mut seed);
    }
    let mut taken = Vec::new();
    for headframe in mine.headframes {
        taken.push(spawn_headframe(
            world,
            track,
            terrain,
            headframe,
            pack,
            &mut assets.mirrored,
        ));
    }
    for entrance in mine.entrances {
        let placed = entrance_placed(track, terrain, entrance);
        spawn_piece(world, pack, ENTRANCE, placed, &mut assets.mirrored);
        taken.push((Vec2::new(placed.translation.x, placed.translation.z), 12.0));
    }
    spawn_lanterns(world, track, terrain, mine, pack, assets);
    for pile in mine.piles {
        taken.push(spawn_pile(
            world,
            track,
            terrain,
            pile,
            pack,
            &mut assets.mirrored,
        ));
    }
    taken
}

/// Puts the piece `name` of `pack` as `placed`, and its mirror's surface
/// with it.
pub(crate) fn spawn_piece(
    world: &mut ChildSpawnerCommands,
    pack: &PropPack,
    name: &str,
    placed: Transform,
    mirrored: &mut Vec<MirrorPoint>,
) {
    let piece = pack.piece(name);
    world.spawn((
        Mesh3d(piece.mesh.clone()),
        MeshMaterial3d(pack.material.clone()),
        placed,
    ));
    mirrored.extend(piece.surface.iter().map(|point| point.placed(&placed)));
}

/// A train on `path`: `count` ore carts and, if `locomotive`, a locomotive
/// at their head, its chimney to the fore, all rolling up and down the
/// line together.
fn spawn_train(
    world: &mut ChildSpawnerCommands,
    pack: &PropPack,
    path: RailPath,
    count: u32,
    locomotive: bool,
    seed: &mut u32,
) {
    let path = Arc::new(path);
    let cart = pack.piece(ORE_CART);
    *seed += 1;
    let phase = random01(*seed * 31) * 60.0;
    let last = CART_SPACING * count.saturating_sub(1) as f32;
    let span = if locomotive {
        last + LOCOMOTIVE_GAP
    } else {
        last
    };
    let at = |offset| Cart {
        path: path.clone(),
        offset,
        span,
        phase,
    };
    for place in 0..count {
        world.spawn((
            at(CART_SPACING * place as f32),
            Transform::from_translation(path.at(0.0).0),
            Visibility::default(),
            Mesh3d(cart.mesh.clone()),
            MeshMaterial3d(pack.material.clone()),
        ));
    }
    if locomotive {
        world
            .spawn((
                at(span),
                Transform::from_translation(path.at(0.0).0),
                Visibility::default(),
            ))
            .with_child((
                Mesh3d(pack.piece(LOCOMOTIVE).mesh.clone()),
                MeshMaterial3d(pack.material.clone()),
                // Its chimney (-X) the way the line goes on (-Z).
                Transform::from_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
            ));
    }
}

/// The line of a run of rails: beside the road, on the ground, smoothed so
/// the carts do not jolt.
fn rail_path(track: &Track, terrain: &Terrain, rails: &Rails) -> RailPath {
    let lap = track.lap_length();
    let count = (rails.span.length(lap) / track.step_length()) as usize;
    let first = track.index_at(rails.span.from);
    let ground: Vec<Vec3> = (0..=count)
        .map(|k| {
            let index = (first + k) % track.sample_count();
            let point = track.offset_point(index, rails.side.sign() * rails.lateral);
            Vec3::new(point.x, terrain.height(point), point.y)
        })
        .collect();
    // Averaged over a few points either way, and never into the ground.
    let points = (0..ground.len())
        .map(|i| {
            let around = &ground[i.saturating_sub(3)..(i + 4).min(ground.len())];
            let height = around.iter().map(|p| p.y).sum::<f32>() / around.len() as f32;
            Vec3::new(ground[i].x, height.max(ground[i].y) + 0.12, ground[i].z)
        })
        .collect();
    RailPath::new(points)
}

/// Lays rails along `path`: sleepers across it, two steel rails on them and,
/// if `ballast`, a bed of gravel under them.
fn lay_rails(builder: &mut MeshBuilder, path: &RailPath, ballast: bool) {
    let across = |direction: Vec3| Vec3::new(-direction.z, 0.0, direction.x).normalize_or(Vec3::X);
    if ballast {
        for pair in path.points.windows(2) {
            let side = across(pair[1] - pair[0]) * (SLEEPER_REACH + 0.35);
            let drop = Vec3::Y * 0.05;
            builder.quad(
                [
                    (pair[0] - side - drop, Vec2::ZERO),
                    (pair[1] - side - drop, Vec2::X),
                    (pair[1] + side - drop, Vec2::ONE),
                    (pair[0] + side - drop, Vec2::Y),
                ],
                Vec3::Y,
                GRAVEL,
            );
        }
    }
    let mut distance = SLEEPER_EVERY / 2.0;
    while distance < path.length() {
        let (at, direction) = path.at(distance);
        let side = across(direction) * SLEEPER_REACH;
        builder.beam(at - side, at + side, 0.22, 0.12, DARK_WOOD);
        distance += SLEEPER_EVERY;
    }
    for pair in path.points.windows(2) {
        let side = across(pair[1] - pair[0]) * GAUGE;
        for sign in [-1.0, 1.0] {
            let lift = Vec3::Y * 0.12;
            builder.beam(
                pair[0] + side * sign + lift,
                pair[1] + side * sign + lift,
                0.07,
                0.1,
                STEEL,
            );
        }
    }
}

/// The point of the road `along` a lap: its index, its centre, which way it
/// goes and which way is left.
fn road_frame(track: &Track, along: f32) -> (usize, Vec3, Vec3, Vec3) {
    let index = track.index_at(along);
    let center = track.surface_point(index, 0.0);
    let (_, heading) = track.pose_at(index);
    let ahead = forward(heading);
    let left = -ahead.perp();
    (
        index,
        center,
        Vec3::new(ahead.x, 0.0, ahead.y),
        Vec3::new(left.x, 0.0, left.y),
    )
}

/// A timber trestle across the road (Meshy's): where it stands, its deck's
/// top just under the rails, its bents beyond the walls, its feet down in
/// the rock; and the rails laid along its deck, from one rock wall into
/// the other, and the line its cart rolls on.
fn trestle_rails(track: &Track, trestle: &Trestle) -> (Transform, Mesh, RailPath) {
    let (_, center, _, left) = road_frame(track, trestle.along);
    let deck = center.y + TRESTLE_HEIGHT;
    let at = |lateral: f32| Vec3::new(center.x, deck, center.z) + left * lateral;
    // Its length (X) across the road.
    let placed = Transform::from_translation(Vec3::new(
        center.x,
        deck - SLEEPER_DEPTH - TRESTLE_DECK,
        center.z,
    ))
    .with_rotation(Quat::from_mat3(&Mat3::from_cols(
        left,
        Vec3::Y,
        left.cross(Vec3::Y),
    )));
    let mut mesh = MeshBuilder::default();
    let rails = RailPath::new(vec![at(-TRESTLE_REACH), at(TRESTLE_REACH)]);
    lay_rails(&mut mesh, &rails, false);
    let path = RailPath::new(vec![at(-TRESTLE_RUN), at(TRESTLE_RUN)]);
    (placed, mesh.build(), path)
}

/// A headframe (Meshy's): a timber tower over the shaft, its back leg
/// leaning away from the road, and its winding wheel turning on top,
/// between its bearings, seen face on from the road.
fn spawn_headframe(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    headframe: &Headframe,
    pack: &PropPack,
    mirrored: &mut Vec<MirrorPoint>,
) -> Footprint {
    let (index, ..) = road_frame(track, headframe.along);
    let ground = track.offset_point(index, headframe.side.sign() * headframe.lateral);
    let base = Vec3::new(ground.x, terrain.height(ground), ground.y);
    // Local frame: X towards the road, Z along it. The headframe's back leg
    // is along its +X, and its wheel's axle too: turned half round, so
    // that the leg leans away from the road.
    let toward_road = {
        let center = track.offset_point(index, 0.0) - ground;
        Vec3::new(center.x, 0.0, center.y).normalize_or(Vec3::X)
    };
    let rotation = Quat::from_mat3(&Mat3::from_cols(
        toward_road,
        Vec3::Y,
        toward_road.cross(Vec3::Y),
    )) * Quat::from_rotation_y(PI);
    let placed = Transform::from_translation(base).with_rotation(rotation);
    spawn_piece(world, pack, HEADFRAME, placed, mirrored);
    let wheel = pack.piece(SHEAVE_WHEEL);
    world
        .spawn((
            // Turned so that the wheel's turning (about its own up) is about
            // the axle, along the headframe's X.
            Transform::from_translation(placed.transform_point(SHEAVE_AXLE))
                .with_rotation(rotation * Quat::from_rotation_z(-FRAC_PI_2)),
            Visibility::default(),
        ))
        .with_children(|axle| {
            axle.spawn((
                Transform::default(),
                Visibility::default(),
                Spin(SHEAVE_SPIN),
            ))
            .with_child((
                Mesh3d(wheel.mesh.clone()),
                MeshMaterial3d(pack.material.clone()),
                // The wheel's axle is along its Z, its middle its radius
                // over its origin: laid on its turning's up, and its
                // middle on the axle.
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_translation(Vec3::new(0.0, 0.0, -SHEAVE_RADIUS)),
            ));
        });
    (ground, 12.0)
}

/// Where an adit stands: its front's face [`ENTRANCE_FACE`] from the
/// road's centre line, facing it, its rock reaching back into the wall, its
/// floor a little under the ground in front of it.
fn entrance_placed(track: &Track, terrain: &Terrain, entrance: &Entrance) -> Transform {
    let side = entrance.side.sign();
    let (_, rotation) = beside_road(track, entrance.along, side * ENTRANCE_FACE);
    // Its front (+Z) towards the road.
    let rotation = rotation * Quat::from_rotation_y(FRAC_PI_2);
    let (front, _) = beside_road(track, entrance.along, side * (WALL_DISTANCE + 1.0));
    let (spot, _) = beside_road(
        track,
        entrance.along,
        side * (ENTRANCE_FACE + ENTRANCE_FRONT),
    );
    Transform::from_xyz(spot.x, terrain.height(front) - 0.3, spot.y).with_rotation(rotation)
}

/// Lanterns on wooden posts along the road, each hanging from an arm over
/// it, its glass glowing orange.
fn spawn_lanterns(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    mine: &Mine,
    pack: &PropPack,
    assets: &mut Assets3d,
) {
    if mine.lanterns.is_empty() {
        return;
    }
    let glass = pack.piece(LANTERN_GLASS).mesh.clone();
    let glow = assets.materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.75, 0.4),
        emissive: LinearRgba::rgb(10.0, 5.0, 1.3),
        ..default()
    });
    for row in mine.lanterns {
        for (index, point) in row_points(track, row) {
            let toward = track.offset_point(index, 0.0) - point;
            // The arm (+Z) towards the road.
            let rotation = Quat::from_rotation_y((-toward.y).atan2(toward.x) + FRAC_PI_2);
            let foot = Vec3::new(point.x, terrain.height(point), point.y);
            let placed =
                Transform::from_translation(foot - rotation * POST_FOOT).with_rotation(rotation);
            spawn_piece(world, pack, LANTERN_POST, placed, &mut assets.mirrored);
            world.spawn((placed, Mesh3d(glass.clone()), MeshMaterial3d(glow.clone())));
        }
    }
}

/// A pile beside the road: stacked crates with barrels beside them, or a
/// heap of ore with gold in it, turned as its place along the road has it.
fn spawn_pile(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    pile: &Pile,
    pack: &PropPack,
    mirrored: &mut Vec<MirrorPoint>,
) -> Footprint {
    let index = track.index_at(pile.along);
    let ground = track.offset_point(index, pile.side.sign() * pile.lateral);
    let base = Vec3::new(ground.x, terrain.height(ground) - PILE_SUNK, ground.y);
    let seed = (pile.along * 10.0) as u32;
    let turn = |n: u32| Quat::from_rotation_y(random01(seed * 13 + n) * TAU);
    let pieces: &[(&str, Vec3)] = match pile.kind {
        PileKind::Supplies => &[
            (CRATES, Vec3::new(-1.0, 0.0, 0.0)),
            (BARRELS, Vec3::new(2.0, 0.0, 0.0)),
        ],
        PileKind::Ore => &[(ORE_HEAP, Vec3::ZERO)],
    };
    let whole = turn(0);
    for (n, &(name, at)) in pieces.iter().enumerate() {
        let placed =
            Transform::from_translation(base + whole * at).with_rotation(turn(n as u32 + 1));
        spawn_piece(world, pack, name, placed, mirrored);
    }
    (ground, 5.0)
}

#[cfg(test)]
/// The piece `name` of the props' pack, read as the game reads it: its
/// corners.
pub(crate) fn piece_corners(name: &str) -> Vec<Vec3> {
    crate::game::register();
    let mesh = motorust_engine::bike::model::imported::read(motorust_engine::content::file(
        &format!("models/{PACK}/props.bin"),
    ))
    .meshes
    .into_iter()
    .find(|piece| piece.name == name)
    .unwrap_or_else(|| panic!("{name} is in the pack"))
    .mesh;
    let Some(bevy::render::mesh::VertexAttributeValues::Float32x3(points)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("{name} has positions");
    };
    points.iter().map(|point| Vec3::from(*point)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;

    #[test]
    fn the_trestle_leaves_the_road_clear_and_the_wheel_turns_on_its_headframe() {
        for name in [HEADFRAME, SHEAVE_WHEEL, TRESTLE, ORE_CART] {
            assert!(!piece_corners(name).is_empty(), "{name}");
        }
        // Nothing of the trestle less than 5 m over the road, between its
        // walls: its bents stand beyond them.
        let lowest = piece_corners(TRESTLE)
            .iter()
            .filter(|point| point.x.abs() < WALL_DISTANCE)
            .map(|point| point.y)
            .fold(f32::MAX, f32::min);
        let clear = lowest - (TRESTLE_DECK + SLEEPER_DEPTH - TRESTLE_HEIGHT);
        assert!(clear > 5.0, "{clear}");
        // The wheel is as big as it is said to be, and its axle is up on the
        // headframe's top, in the middle of its depth.
        let wheel = piece_corners(SHEAVE_WHEEL);
        let top = wheel.iter().map(|point| point.y).fold(0.0, f32::max);
        assert!((top - 2.0 * SHEAVE_RADIUS).abs() < 0.05, "{top}");
        let headframe = piece_corners(HEADFRAME);
        let height = headframe.iter().map(|point| point.y).fold(0.0, f32::max);
        assert!(SHEAVE_AXLE.y > 0.9 * height && SHEAVE_AXLE.y < height);
        assert!(SHEAVE_AXLE.z.abs() < 0.2);
    }

    #[test]
    fn lanterns_stand_on_their_posts_foot_and_hang_their_glass_out() {
        let post = piece_corners(LANTERN_POST);
        let lowest = post.iter().map(|point| point.y).fold(f32::MAX, f32::min);
        assert!(lowest.abs() < 0.01, "{lowest}");
        let foot: Vec<_> = post.iter().filter(|point| point.y < 0.2).collect();
        assert!(foot.iter().all(|point| point.distance(POST_FOOT) < 0.3));
        let glass = piece_corners(LANTERN_GLASS);
        // Out on the arm, the road's side of the post, and hanging below it.
        assert!(
            glass.iter().all(|point| point.z > POST_FOOT.z + 0.8),
            "{glass:?}"
        );
        assert!(glass.iter().all(|point| point.y > 1.5 && point.y < 3.0));
        for name in [CRATES, BARRELS, ORE_HEAP] {
            let corners = piece_corners(name);
            let reach = corners
                .iter()
                .map(|point| point.xz().length())
                .fold(0.0, f32::max);
            assert!(reach < 5.0, "{name} reaches {reach} m");
        }
    }

    #[test]
    fn trains_go_up_and_down_their_line_gently() {
        crate::game::register();
        let length = 120.0;
        let mut last = train_distance(length, 0.0);
        let mut fastest = 0.0f32;
        let (mut lowest, mut highest) = (f32::MAX, 0.0f32);
        for step in 1..20_000 {
            let time = step as f32 * 0.01;
            let distance = train_distance(length, time);
            fastest = fastest.max((distance - last).abs() / 0.01);
            lowest = lowest.min(distance);
            highest = highest.max(distance);
            last = distance;
        }
        assert!(fastest <= CART_SPEED * 1.01, "{fastest}");
        assert!(lowest < 0.01 && highest > length - 0.01);
    }

    #[test]
    fn a_rail_path_is_measured_along_its_points() {
        crate::game::register();
        let path = RailPath::new(vec![
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -10.0),
            Vec3::new(10.0, 0.0, -10.0),
        ]);
        assert_eq!(path.length(), 20.0);
        let (at, way) = path.at(15.0);
        assert!(at.distance(Vec3::new(5.0, 0.0, -10.0)) < 1e-4);
        assert!(way.distance(Vec3::X) < 1e-4);
        assert_eq!(path.at(-3.0).0, Vec3::ZERO);
        assert_eq!(path.at(99.0).0, Vec3::new(10.0, 0.0, -10.0));
    }

    #[test]
    fn mine_rails_run_beside_the_road_on_the_ground() {
        crate::game::register();
        for circuit in CIRCUITS.iter() {
            let Some(mine) = circuit.scenery.themes.get::<Mine>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            for rails in mine.rails {
                assert!(rails.lateral > WALL_DISTANCE + 2.0, "{}", circuit.name);
                let path = rail_path(&track, &terrain, rails);
                assert!(path.length() > 50.0);
                for pair in path.points.windows(2) {
                    // Never buried, never far above the ground, never
                    // steep.
                    for point in pair {
                        let ground = terrain.height(Vec2::new(point.x, point.z));
                        let above = point.y - ground;
                        assert!((0.0..0.8).contains(&above), "{} {above}", circuit.name);
                        assert!(
                            track.distance_to_centerline(Vec2::new(point.x, point.z))
                                > WALL_DISTANCE + 1.0
                        );
                    }
                    let grade = (pair[1].y - pair[0].y) / pair[0].distance(pair[1]);
                    assert!(grade.abs() < 0.2, "{} {grade}", circuit.name);
                }
            }
        }
    }

    #[test]
    fn trestles_run_from_rock_to_rock_high_over_the_road() {
        crate::game::register();
        for circuit in CIRCUITS.iter() {
            let Some(mine) = circuit.scenery.themes.get::<Mine>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            for trestle in mine.trestles {
                let (_, center, _, left) = road_frame(&track, trestle.along);
                let deck = center.y + TRESTLE_HEIGHT;
                // Into the rock on both sides, where the cart goes.
                for side in [-1.0, 1.0] {
                    let end = Vec3::new(center.x, 0.0, center.z) + left * side * TRESTLE_RUN;
                    let rock = terrain.height(Vec2::new(end.x, end.z));
                    assert!(
                        rock > deck + 1.5,
                        "{} at {}: {rock} {deck}",
                        circuit.name,
                        trestle.along
                    );
                }
            }
        }
    }

    #[test]
    fn adits_stand_at_the_foot_of_the_rock_and_go_into_it() {
        crate::game::register();
        let adit = piece_corners(ENTRANCE);
        let front = adit.iter().map(|point| point.z).fold(f32::MIN, f32::max);
        let top = adit.iter().map(|point| point.y).fold(0.0, f32::max);
        // Its rails reach out before its face, still short of the walls.
        assert!(front > ENTRANCE_FRONT && ENTRANCE_FACE + ENTRANCE_FRONT - front > WALL_DISTANCE);
        let mut found = false;
        for circuit in CIRCUITS.iter() {
            let Some(mine) = circuit.scenery.themes.get::<Mine>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            for entrance in mine.entrances {
                found = true;
                let placed = entrance_placed(&track, &terrain, entrance);
                // Its rock, from a little behind its face to its back,
                // under the wall's.
                for point in &adit {
                    if point.z > ENTRANCE_FRONT - 4.0 || point.y < 1.0 {
                        continue;
                    }
                    let at = placed.transform_point(*point);
                    let rock = terrain.height(Vec2::new(at.x, at.z));
                    assert!(
                        rock > at.y,
                        "{} at {}: {at} under rock at {rock}",
                        circuit.name,
                        entrance.along
                    );
                }
                assert!(top > 8.0);
            }
        }
        assert!(found);
    }

    #[test]
    fn a_locomotive_runs_on_the_carts_rails() {
        let locomotive = piece_corners(LOCOMOTIVE);
        let length = locomotive
            .iter()
            .map(|point| point.x)
            .fold(f32::MIN, f32::max)
            - locomotive
                .iter()
                .map(|point| point.x)
                .fold(f32::MAX, f32::min);
        // Clear of the last cart behind it (its length along its Z).
        let cart = piece_corners(ORE_CART);
        let cart = cart.iter().map(|point| point.z).fold(f32::MIN, f32::max)
            - cart.iter().map(|point| point.z).fold(f32::MAX, f32::min);
        assert!(
            LOCOMOTIVE_GAP > (length + cart) / 2.0 + 0.2,
            "{length} {cart}"
        );
    }
}
