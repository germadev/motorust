//! What fills the shop's floor: its aisles of shelves, and the great things
//! put up between them for all to see from the road (a Ferris wheel and a
//! carousel going round, a marble run, a pool of balls, a carpet with a town
//! on it, a bear on its stand), with bins, cartons, balloons, the signs
//! hanging over them and the columns that carry the roof. A circuit's file
//! says where each is, in its store's `displays`.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

use super::kit::{
    self, CARPET, CHROME, GRAPHITE, LAMP, LIGHT, MAPLE, PAINT, PRINT, Shop, Wears, shaded,
};
use super::shelves::{BALLS, PLUSHES, Run, ball_paint, one_of, orb, shelf_run, soft_toy};
use super::{ToyStore, y};
use crate::game::space::kit::{bar, boxed, drum, slab};

/// Something put up on the shop's floor (or hanging over it), its middle at
/// `center` (x, z), turned `heading`, `base` over the floor.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Display {
    pub kind: DisplayKind,
    pub center: Vec2,
    #[serde(default)]
    pub heading: f32,
    #[serde(default)]
    pub base: f32,
}

#[derive(Clone, Copy, PartialEq, Debug, serde::Deserialize)]
pub enum DisplayKind {
    /// Shelves back to back down an aisle, `length` along (x before it is
    /// turned) and `height` tall, a poster at either end.
    Aisle { length: f32, height: f32 },
    /// A bin of balls, or of soft toys if `plush`.
    Bin { plush: bool },
    /// Cartons stacked on a pallet, so many `high`.
    Cartons { high: u32 },
    /// A pool full of balls, `radius` round, a slide down into it.
    BallPool { radius: f32 },
    /// A marble run: chutes winding down a tower `height` tall, balls
    /// running down them.
    MarbleRun { height: f32 },
    /// A carousel of soft toys on their poles, `radius` round, turning.
    Carousel { radius: f32 },
    /// A Ferris wheel of plastic rods, `radius` round, turning (its axle
    /// along x before it is turned).
    FerrisWheel { radius: f32 },
    /// A soft toy sitting on a round stand of three steps, lit round their
    /// edges, all of it `height` tall.
    Stand { height: f32 },
    /// A carpet with a town's streets on it, `size` across, wooden houses,
    /// trees and cars on it.
    Town { size: Vec2 },
    /// A column of the building's, up to the roof, posters round it.
    Column,
    /// A sign hanging from the roof (see [`kit::sign`]).
    Sign { which: u32 },
    /// Balloons on their strings, off a weight on the floor.
    Balloons,
}

const AISLE_DEEP: f32 = 5.0;
const BIN: f32 = 3.2;
const COLUMN: f32 = 2.4;
const SIGN_WIDE: f32 = 26.0;

#[cfg(test)]
impl Display {
    /// How far it reaches either way of its middle (x and z, before it is
    /// turned), and from how low to how high (m over the floor), in a room
    /// `ceiling` high.
    pub fn takes(&self, ceiling: f32) -> (Vec2, f32, f32) {
        let round = |radius: f32| Vec2::splat(radius);
        let (half, low, high) = match self.kind {
            DisplayKind::Aisle { length, height } => (
                Vec2::new(length / 2.0 + 1.2, AISLE_DEEP + 0.6),
                0.0,
                height + 8.0,
            ),
            DisplayKind::Bin { .. } => (round(BIN + 0.6), 0.0, 6.0),
            DisplayKind::Cartons { high } => (Vec2::new(5.4, 4.4), 0.0, 1.0 + 5.0 * high as f32),
            DisplayKind::BallPool { radius } => (round(radius + 1.4), 0.0, 13.0),
            DisplayKind::MarbleRun { height } => (round(0.3 * height), 0.0, height + 3.0),
            DisplayKind::Carousel { radius } => (round(radius + 1.6), 0.0, 1.5 * radius + 4.0),
            DisplayKind::FerrisWheel { radius } => {
                (Vec2::new(6.0, radius + 3.5), 0.0, 2.0 * radius + 8.0)
            }
            DisplayKind::Stand { height } => (round(0.36 * height), 0.0, height),
            DisplayKind::Town { size } => (size / 2.0, 0.0, 6.0),
            DisplayKind::Column => (round(COLUMN + 0.4), 0.0, ceiling),
            DisplayKind::Sign { .. } => (
                Vec2::new(SIGN_WIDE / 2.0 + 0.5, 1.6),
                -4.0,
                ceiling - self.base,
            ),
            DisplayKind::Balloons => (round(4.0), 0.0, 17.0),
        };
        (half, self.base + low, self.base + high)
    }
}

/// Something of the shop's that moves.
#[derive(Component, Clone, Copy, Debug)]
pub enum Moves {
    /// Turning about its own upright, or its own x if it `rolls`, so many
    /// turns a second.
    Turns {
        rolls: bool,
        speed: f32,
        start: Quat,
    },
    /// Going round `middle` in the plane across `axle`, hanging upright:
    /// `radius` off, starting `phase` of a turn round, so many turns a
    /// second.
    Rides {
        middle: Vec3,
        axle: Vec3,
        radius: f32,
        phase: f32,
        speed: f32,
    },
}

/// What moves, to be put in the world: its mesh is made once for all that
/// share it.
pub struct Moving {
    pub mesh: Mesh,
    pub each: Vec<(Transform, Moves)>,
}

impl Moving {
    pub fn put(self, world: &mut ChildSpawnerCommands, meshes: &mut Assets<Mesh>) {
        let mesh = meshes.add(self.mesh);
        for (at, moves) in self.each {
            world.spawn((Mesh3d(mesh.clone()), Wears::default(), at, moves));
        }
    }
}

/// Moves what moves in the shop.
pub fn run(time: Res<Time>, mut all: Query<(&mut Transform, &Moves)>) {
    let elapsed = time.elapsed_secs_wrapped();
    for (mut at, moves) in &mut all {
        *at = moves.at(elapsed, *at);
    }
}

impl Moves {
    fn at(&self, elapsed: f32, now: Transform) -> Transform {
        match *self {
            Moves::Turns {
                rolls,
                speed,
                start,
            } => {
                let angle = TAU * (speed * elapsed).fract();
                let turn = if rolls {
                    Quat::from_rotation_x(angle)
                } else {
                    Quat::from_rotation_y(angle)
                };
                now.with_rotation(start * turn)
            }
            Moves::Rides {
                middle,
                axle,
                radius,
                phase,
                speed,
            } => {
                let turn = Quat::from_axis_angle(axle, TAU * (phase + speed * elapsed).fract());
                now.with_translation(middle + turn * Vec3::Y * radius)
            }
        }
    }
}

/// Everything on the floor of `store`: what stands still in `shop`, and what
/// moves.
pub fn put_up(shop: &mut Shop, store: &ToyStore) -> Vec<Moving> {
    let mut moving = Vec::new();
    for (number, display) in store.displays.iter().enumerate() {
        let seed = 40_000 + number as u32 * 53;
        let foot = Vec3::new(display.center.x, y(display.base), display.center.y);
        let at =
            Transform::from_translation(foot).with_rotation(Quat::from_rotation_y(display.heading));
        match display.kind {
            DisplayKind::Aisle { length, height } => aisle(shop, display, length, height, seed),
            DisplayKind::Bin { plush } => shop.stand(bin(plush, seed), at),
            DisplayKind::Cartons { high } => shop.stand(cartons(high, seed), at),
            DisplayKind::BallPool { radius } => shop.stand(ball_pool(radius, seed), at),
            DisplayKind::MarbleRun { height } => shop.stand(marble_run(height, seed), at),
            DisplayKind::Carousel { radius } => {
                let (stands, turns) = carousel(radius, seed);
                shop.stand(stands, at);
                let moves = Moves::Turns {
                    rolls: false,
                    speed: 0.05,
                    start: at.rotation,
                };
                moving.push(Moving {
                    mesh: turns.build(),
                    each: vec![(at, moves)],
                });
            }
            DisplayKind::FerrisWheel { radius } => {
                moving.extend(ferris_wheel(shop, at, radius));
            }
            DisplayKind::Stand { height } => shop.stand(stand(height, seed), at),
            DisplayKind::Town { size } => shop.stand(town(size, seed), at),
            DisplayKind::Column => shop.stand(column(store.ceiling, seed), at),
            DisplayKind::Sign { which } => {
                let mesh = shop.at(display.center);
                kit::sign_box(mesh, at, SIGN_WIDE, which, true);
                for side in [-0.42, 0.42] {
                    let hook = at.transform_point(Vec3::new(side * SIGN_WIDE, 3.4, 0.0));
                    bar(mesh, hook, hook.with_y(y(store.ceiling)), 0.12, GRAPHITE);
                }
            }
            DisplayKind::Balloons => shop.stand(balloons(seed), at),
        }
    }
    moving
}

const WHITE: Color = kit::of(0.9, 0.89, 0.86, PAINT);
const RED: Color = Color::srgb(0.8, 0.09, 0.07);
const YELLOW: Color = Color::srgb(0.96, 0.72, 0.08);
const BLUE: Color = Color::srgb(0.08, 0.3, 0.76);
const GREEN: Color = Color::srgb(0.1, 0.55, 0.24);
const CREAM: Color = Color::srgb(0.93, 0.89, 0.78);

/// An aisle's shelves, back to back, a panel at either end with a poster on
/// it, and a lit board along the top of them.
fn aisle(shop: &mut Shop, display: &Display, length: f32, height: f32, seed: u32) {
    let turn = Quat::from_rotation_y(display.heading);
    let on = |local: Vec2| display.center + (turn * Vec3::new(local.x, 0.0, local.y)).xz();
    for side in [1.0, -1.0] {
        let front = |s: f32| on(Vec2::new(s * length / 2.0, side * AISLE_DEEP));
        let inward = (display.center - on(Vec2::Y * side)).normalize_or_zero();
        let run = Run::new(front(-1.0), front(1.0), -inward, AISLE_DEEP, height);
        shelf_run(
            shop,
            run,
            seed * 31 + if side > 0.0 { 0 } else { 11 },
            false,
        );
    }
    let foot = Vec3::new(display.center.x, y(0.0), display.center.y);
    let at = Transform::from_translation(foot).with_rotation(turn);
    let mut mesh = MeshBuilder::default();
    // Its top, and the board along it.
    let r = |k: u32| random01(seed + k);
    let color = one_of(&[RED, BLUE, GREEN, YELLOW], r(0));
    let painted = shaded(color, PAINT, 1.0);
    boxed(
        &mut mesh,
        Vec3::new(-length / 2.0, height - 0.3, -AISLE_DEEP),
        Vec3::new(length / 2.0, height + 0.1, AISLE_DEEP),
        WHITE,
    );
    let wide = (length * 0.7).min(22.0);
    let sign = Transform::from_xyz(0.0, height + 3.9, 0.0);
    kit::sign_box(&mut mesh, sign, wide, (r(1) * 16.0) as u32, true);
    for side in [-0.35, 0.35] {
        let foot = Vec3::new(side * wide, height, 0.0);
        bar(&mut mesh, foot, foot + Vec3::Y * 1.4, 0.4, GRAPHITE);
    }
    for (k, end) in [-1.0_f32, 1.0].into_iter().enumerate() {
        // The panel, rounded over its top, in the aisle's colour.
        let x = end * (length / 2.0 + 0.45);
        boxed(
            &mut mesh,
            Vec3::new(x - 0.4, 0.0, -AISLE_DEEP - 0.4),
            Vec3::new(x + 0.4, height + 1.4, AISLE_DEEP + 0.4),
            painted,
        );
        let tall = (height * 0.62).min(2.6 * AISLE_DEEP);
        let poster = Transform::from_xyz(x + end * 0.55, height * 0.56, 0.0)
            .with_rotation(Quat::from_rotation_y(end * PI / 2.0));
        slab(
            &mut mesh,
            poster.with_translation(poster.translation - Vec3::X * end * 0.08),
            Vec3::new(tall / 1.5 + 0.6, tall + 0.6, 0.2),
            WHITE,
        );
        let design = kit::front((r(2 + k as u32) * kit::FRONTS as f32) as u32);
        kit::picture(
            &mut mesh,
            poster.with_translation(poster.translation + Vec3::X * end * 0.05),
            Vec2::new(tall / 1.5, tall),
            design,
            kit::of(1.0, 1.0, 1.0, PRINT),
        );
        // A strip of light over it.
        let up = height * 0.56 + tall / 2.0 + 0.9;
        boxed(
            &mut mesh,
            Vec3::new(x + end * 0.7 - 0.25, up, -tall / 3.0),
            Vec3::new(x + end * 0.7 + 0.25, up + 0.3, tall / 3.0),
            LAMP,
        );
    }
    shop.stand(mesh, at);
}

/// A round bin, heaped with balls or soft toys.
fn bin(plush: bool, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let r = |k: u32| random01(seed + k);
    let color = one_of(&[RED, BLUE, YELLOW, GREEN], r(0));
    let tall = 3.4;
    drum(
        &mut mesh,
        Transform::IDENTITY,
        &[
            (BIN - 0.4, 0.0),
            (BIN, 0.5 * tall),
            (BIN, tall),
            (BIN + 0.25, tall),
            (BIN + 0.25, tall + 0.35),
            (BIN - 0.2, tall + 0.35),
            (BIN - 0.2, tall - 0.6),
            (0.0, tall - 0.6),
        ],
        24,
        |k| if k == 1 { CREAM } else { color },
    );
    let count = if plush { 7 } else { 26 };
    for k in 0..count {
        let r = |j: u32| random01(seed * 7 + k * 17 + j);
        // (Round and round out from the middle, lower toward the rim.)
        let share = (k as f32 + 0.5) / count as f32;
        let way = Vec2::from_angle(k as f32 * 2.4) * share.sqrt() * (BIN - 0.9);
        let up = tall - 0.2 + 1.9 * (1.0 - share);
        let on = Vec3::new(way.x, up, way.y);
        if plush {
            let toy = (one_of(&PLUSHES, r(0)), r(1) < 0.4);
            soft_toy(
                &mut mesh,
                on - Vec3::Y * 0.6,
                TAU * r(2),
                0.62,
                toy,
                false,
                |_| 0.95,
            );
        } else {
            let paint = ball_paint(one_of(&BALLS, r(0)), (r(1) * 3.0) as u32);
            let turn = Quat::from_rotation_z(3.0 * r(2)) * Quat::from_rotation_x(3.0 * r(3));
            orb(&mut mesh, on, Vec3::splat(0.85), turn, (7, 12), paint);
        }
    }
    mesh
}

/// A box of the shop's prints standing at `at` (its foot's middle), its
/// front along +Z.
fn print_box(mesh: &mut MeshBuilder, at: Transform, size: Vec3, design: u32, tint: Color) {
    let (from, part) = kit::front(design);
    let plain = (from + part * Vec2::new(0.5, 0.905), Vec2::ZERO);
    let tint = shaded(tint, PRINT, 1.0);
    let middle = Vec3::Y * size.y / 2.0;
    for (turn, wide, deep, face) in [
        (0.0, size.x, size.z, (from, part)),
        (PI, size.x, size.z, (from, part)),
        (PI / 2.0, size.z, size.x, plain),
        (-PI / 2.0, size.z, size.x, plain),
    ] {
        let turn = Quat::from_rotation_y(turn);
        let on = Transform::from_translation(middle + turn * Vec3::Z * deep / 2.0);
        let on = at * on.with_rotation(turn);
        kit::picture(mesh, on, Vec2::new(wide, size.y), face, tint);
    }
    let top = Transform::from_translation(Vec3::Y * size.y)
        .with_rotation(Quat::from_rotation_x(-PI / 2.0));
    kit::picture(mesh, at * top, size.xz(), plain, tint);
}

/// Cartons and big boxes on a pallet, two by two, the top ones fewer.
fn cartons(high: u32, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let half = Vec2::new(4.9, 3.9);
    for k in 0..7 {
        let x = -half.x + 2.0 * half.x * k as f32 / 6.0;
        boxed(
            &mut mesh,
            Vec3::new(x - 0.45, 0.6, -half.y),
            Vec3::new(x + 0.45, 0.8, half.y),
            MAPLE,
        );
    }
    for z in [-1.0, 0.0, 1.0] {
        boxed(
            &mut mesh,
            Vec3::new(-half.x, 0.0, z * (half.y - 0.4) - 0.4),
            Vec3::new(half.x, 0.6, z * (half.y - 0.4) + 0.4),
            MAPLE,
        );
    }
    const BIG: [u32; 7] = [12, 16, 5, 27, 22, 23, 4];
    let design = BIG[(random01(seed) * BIG.len() as f32) as usize % BIG.len()];
    let size = Vec3::new(4.4, 4.9, 3.4);
    for level in 0..high {
        for k in 0..4 {
            let r = |j: u32| random01(seed * 3 + level * 31 + k * 7 + j);
            // (The top one is half sold.)
            if level + 1 == high && level > 0 && r(0) < 0.5 {
                continue;
            }
            let on = Vec2::new([-1.0, 1.0][k as usize % 2], [-1.0, 1.0][k as usize / 2]);
            let on = on * Vec2::new(size.x, size.z) * 0.52;
            let at = Transform::from_xyz(on.x, 0.8 + level as f32 * size.y, on.y)
                .with_rotation(Quat::from_rotation_y(0.07 * (r(1) - 0.5)));
            print_box(&mut mesh, at, size * 0.99, design, Color::WHITE);
        }
    }
    mesh
}

/// A pool of balls in a round padded wall, in segments of four colours, and
/// a slide down into it from a little tower.
fn ball_pool(radius: f32, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let paints = [RED, YELLOW, BLUE, GREEN];
    const SIDES: usize = 48;
    let profile = [
        (1.1, 0.0),
        (1.3, 1.4),
        (1.2, 2.6),
        (0.7, 3.2),
        (0.0, 3.4),
        (-0.7, 3.2),
        (-1.1, 2.6),
        (-1.1, 1.4),
    ];
    for part in 0..12 {
        let color = shaded(paints[part % 4], CARPET, 1.0);
        mesh.sheet((SIDES / 12, profile.len() - 1), |k, ring| {
            let angle = TAU * (part as f32 + k as f32 / (SIDES / 12) as f32) / 12.0;
            let way = Vec2::from_angle(angle);
            let (out, up) = profile[ring];
            let before = profile[ring.saturating_sub(1)];
            let after = profile[(ring + 1).min(profile.len() - 1)];
            let slope = Vec2::new(after.1 - before.1, before.0 - after.0).normalize_or(Vec2::Y);
            let on = way * (radius + out);
            (
                Vec3::new(on.x, up, on.y),
                Vec3::new(way.x * slope.x, slope.y, way.y * slope.x),
                Vec2::ZERO,
                color,
            )
        });
    }
    // The balls: what is seen of them, a layer of them over a floor of the
    // same colours in the dark between them.
    let ball = 0.62;
    let across = (radius / (1.75 * ball)) as i32;
    drum(
        &mut mesh,
        Transform::IDENTITY,
        &[(radius - 0.9, 1.75), (0.0, 1.75)],
        32,
        |_| kit::of(0.16, 0.08, 0.1, CARPET),
    );
    for i in -across..=across {
        for j in -across..=across {
            let k = (i * 97 + j * 1009 + 500_000) as u32;
            let r = |n: u32| random01(seed + k * 5 + n);
            let shift = if j % 2 == 0 { 0.0 } else { 0.5 };
            let on = Vec2::new(i as f32 + shift + 0.25 * r(0), j as f32 * 0.87 + 0.2 * r(1));
            let on = on * 1.75 * ball;
            if on.length() > radius - 1.4 {
                continue;
            }
            let up = 1.9 + 0.5 * r(2) + 0.25 * (on.x * 0.5).sin();
            let color = one_of(&BALLS, r(3));
            orb(
                &mut mesh,
                Vec3::new(on.x, up, on.y),
                Vec3::splat(ball),
                Quat::IDENTITY,
                (3, 6),
                |_| color,
            );
        }
    }
    // The tower, on four posts, a pointed roof over it, and its chute.
    let foot = Vec3::new(0.0, 0.0, -radius + 0.4);
    let (wide, floor) = (2.2, 6.0);
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let on = foot + Vec3::new(x * wide, 0.0, z * wide);
        bar(&mut mesh, on, on + Vec3::Y * 10.0, 0.45, YELLOW);
        for up in [floor + 1.0, floor + 2.0] {
            if z < 0.0 {
                bar(
                    &mut mesh,
                    on + Vec3::Y * up,
                    foot + Vec3::new(-x * wide, up, z * wide),
                    0.2,
                    BLUE,
                );
            }
        }
    }
    boxed(
        &mut mesh,
        foot + Vec3::new(-wide, floor - 0.3, -wide),
        foot + Vec3::new(wide, floor, wide),
        BLUE,
    );
    drum(
        &mut mesh,
        Transform::from_translation(foot + Vec3::Y * 9.6),
        &[(3.7, 0.0), (0.0, 3.2)],
        8,
        |_| RED,
    );
    let down = |t: f32| {
        let fall = 1.0 - (1.0 - t) * (1.0 - t);
        let z = foot.z + wide + t * (0.95 * radius);
        Vec3::new(0.0, floor - 3.4 * (0.35 * t + 0.65 * fall), z)
    };
    mesh.sheet((8, 14), |k, along| {
        let t = along as f32 / 14.0;
        let round = PI * (k as f32 / 8.0);
        let out = Vec3::new(-round.cos() * 1.3, 0.0, 0.0);
        let dip = Vec3::Y * (1.0 - round.sin()) * 1.1;
        let facing = Vec3::new(round.cos(), round.sin().max(0.2), 0.3).normalize();
        (down(t) + out + dip, facing, Vec2::ZERO, RED)
    });
    mesh.sheet((8, 14), |k, along| {
        let t = along as f32 / 14.0;
        let round = PI * (k as f32 / 8.0);
        let out = Vec3::new(-round.cos() * 1.42, -0.12, 0.0);
        let dip = Vec3::Y * (1.0 - round.sin()) * 1.1;
        let facing = Vec3::new(-round.cos(), -round.sin().max(0.2), -0.3).normalize();
        (down(t) + out + dip, facing, Vec2::ZERO, RED)
    });
    mesh
}

/// A marble run: four posts, chutes going down round them in one long
/// spiral, in changing colours, with balls on them, a funnel at the top and
/// a tray at the foot.
fn marble_run(height: f32, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let out = 0.2 * height;
    let paints = [RED, YELLOW, GREEN, BLUE, Color::srgb(0.6, 0.2, 0.72)];
    for k in 0..4 {
        let way = Vec2::from_angle(TAU * (k as f32 + 0.5) / 4.0) * out;
        let foot = Vec3::new(way.x, 0.0, way.y);
        // (Its rods in lengths, a collar at each joint.)
        let pieces = (height / 6.0).ceil() as usize;
        for piece in 0..pieces {
            let up = |piece: usize| height * piece as f32 / pieces as f32;
            let color = paints[(piece + k) % paints.len()];
            drum(
                &mut mesh,
                Transform::from_translation(foot),
                &[
                    (0.42, up(piece)),
                    (0.42, up(piece + 1) - 0.6),
                    (0.62, up(piece + 1) - 0.6),
                    (0.62, up(piece + 1)),
                    (0.0, up(piece + 1)),
                ],
                10,
                |k| if k == 0 { color } else { WHITE },
            );
        }
    }
    drum(
        &mut mesh,
        Transform::IDENTITY,
        &[
            (1.35 * out, 0.0),
            (1.4 * out, 1.2),
            (1.3 * out, 1.2),
            (1.25 * out, 0.4),
            (0.0, 0.4),
        ],
        36,
        |_| BLUE,
    );
    let turns = (height / 6.0).round();
    let run = |t: f32| {
        let angle = TAU * turns * t;
        let way = Vec2::from_angle(angle) * (out + 0.4);
        Vec3::new(way.x, height - 1.6 - t * (height - 3.2), way.y)
    };
    let steps = (turns * 28.0) as usize;
    let part = 14;
    let gutter = 1.05;
    for from in (0..steps).step_by(part) {
        let color = paints[from / part % paints.len()];
        for (inside, radius) in [(true, gutter), (false, gutter + 0.14)] {
            let long = part.min(steps - from);
            mesh.sheet((6, long), |k, along| {
                let on = run((from + along) as f32 / steps as f32);
                let out = Vec3::new(on.x, 0.0, on.z).normalize_or(Vec3::X);
                let round = PI * k as f32 / 6.0;
                let away = out * round.cos() - Vec3::Y * round.sin();
                let facing = if inside { -away } else { away };
                (on + away * radius, facing, Vec2::ZERO, color)
            });
        }
    }
    let count = (turns * 3.0) as u32;
    for k in 0..count {
        let r = |j: u32| random01(seed + k * 11 + j);
        let on = run((k as f32 + 0.8 * r(0)) / count as f32) - Vec3::Y * 0.35;
        let color = one_of(&BALLS, r(1));
        orb(
            &mut mesh,
            on,
            Vec3::splat(0.68),
            Quat::IDENTITY,
            (8, 12),
            |_| color,
        );
    }
    drum(
        &mut mesh,
        Transform::from_translation(Vec3::Y * (height - 0.4)),
        &[(0.5, 0.0), (1.12 * out, 2.6), (1.0 * out, 2.6), (0.4, 0.5)],
        24,
        |_| RED,
    );
    mesh
}

/// A carousel: what stands still of it (its step), and what turns: its
/// floor, its middle, its striped top with lamps round it, and soft toys on
/// poles of brass.
fn carousel(radius: f32, seed: u32) -> (MeshBuilder, MeshBuilder) {
    let mut stands = MeshBuilder::default();
    let mut turns = MeshBuilder::default();
    drum(
        &mut stands,
        Transform::IDENTITY,
        &[
            (radius + 1.5, 0.0),
            (radius + 1.5, 0.6),
            (radius + 0.6, 0.6),
            (radius + 0.6, 1.1),
        ],
        40,
        |k| {
            if k == 0 {
                shaded(BLUE, PAINT, 1.0)
            } else {
                MAPLE
            }
        },
    );
    drum(
        &mut turns,
        Transform::IDENTITY,
        &[(radius, 0.7), (radius, 1.5), (0.0, 1.5)],
        40,
        |k| if k == 0 { YELLOW } else { MAPLE },
    );
    let tall = 1.05 * radius;
    const SIDES: usize = 16;
    let gold = Color::srgb(0.86, 0.6, 0.18);
    // The middle, its panels painted by turns.
    let on = |k: usize, radius: f32, up: f32| {
        let way = Vec2::from_angle(TAU * k as f32 / SIDES as f32) * radius;
        Vec3::new(way.x, up, way.y)
    };
    let half = |k: usize| {
        let way = Vec2::from_angle(TAU * (k as f32 + 0.5) / SIDES as f32);
        Vec3::new(way.x, 0.0, way.y)
    };
    for k in 0..SIDES {
        let out = half(k);
        let mut ring = |(a, up_a): (f32, f32), (b, up_b): (f32, f32), facing: Vec3, color| {
            let corners = [
                on(k, a, up_a),
                on(k + 1, a, up_a),
                on(k + 1, b, up_b),
                on(k, b, up_b),
            ];
            turns.quad(corners.map(|corner| (corner, Vec2::ZERO)), facing, color);
        };
        let stripe = if k % 2 == 0 { RED } else { CREAM };
        let middle = if k % 2 == 0 {
            CREAM
        } else {
            Color::srgb(0.25, 0.58, 0.72)
        };
        ring((0.24 * radius, 1.5), (0.24 * radius, tall), out, middle);
        // Its top: a skirt, the cone, and a crown over it.
        let eaves = radius + 0.9;
        ring((eaves, tall - 1.5), (eaves, tall), out, stripe);
        ring(
            (eaves, tall),
            (0.3 * radius, tall + 0.3 * radius),
            out + Vec3::Y * 2.4,
            stripe,
        );
        ring((eaves, tall - 0.1), (0.0, tall - 0.1), Vec3::NEG_Y, CREAM);
        let crown = tall + 0.3 * radius;
        ring(
            (0.3 * radius, crown),
            (0.0, crown + 0.16 * radius),
            out + Vec3::Y,
            gold,
        );
        // Its lamps.
        for share in [0.0, 0.5] {
            let way = Vec2::from_angle(TAU * (k as f32 + share) / SIDES as f32) * (eaves + 0.1);
            let on = Vec3::new(way.x, tall - 0.15, way.y);
            orb(
                &mut turns,
                on,
                Vec3::splat(0.26),
                Quat::IDENTITY,
                (5, 8),
                |_| LAMP,
            );
        }
    }
    let mounts = 10;
    for k in 0..mounts {
        let r = |j: u32| random01(seed + k * 13 + j);
        let angle = TAU * k as f32 / mounts as f32;
        let way = Vec2::from_angle(angle) * 0.74 * radius;
        let lift = 1.5 + [0.4, 1.3][k as usize % 2];
        let foot = Vec3::new(way.x, 1.5, way.y);
        bar(&mut turns, foot, foot.with_y(tall), 0.24, gold);
        // (Facing on round, the way it turns.)
        let yaw = PI - angle;
        let toy = (PLUSHES[k as usize % PLUSHES.len()], r(0) < 0.4);
        let scale = 0.115 * radius;
        soft_toy(&mut turns, foot.with_y(lift), yaw, scale, toy, true, |_| {
            1.0
        });
    }
    (stands, turns)
}

/// A Ferris wheel of plastic rods: its legs, put up in `shop`; its wheel and
/// its cabins, turning.
fn ferris_wheel(shop: &mut Shop, at: Transform, radius: f32) -> [Moving; 3] {
    let hub = Vec3::Y * (radius + 5.0);
    let mut legs = MeshBuilder::default();
    let plate = Vec3::new(5.6, 0.4, 0.5 * radius);
    boxed(&mut legs, -plate.with_y(0.0), plate.with_y(0.8), GREEN);
    for side in [-1.0, 1.0] {
        let top = hub + Vec3::X * side * 3.4;
        for z in [-1.0, 1.0] {
            let foot = Vec3::new(side * 4.4, 0.8, z * 0.42 * radius);
            legs.beam(foot, top, 0.8, 0.8, YELLOW);
            // (A rung across, half way up.)
            let half = foot.lerp(top, 0.45);
            bar(
                &mut legs,
                half,
                half * Vec3::new(1.0, 1.0, -1.0),
                0.4,
                YELLOW,
            );
        }
        orb(
            &mut legs,
            top,
            Vec3::splat(0.95),
            Quat::IDENTITY,
            (8, 14),
            |_| RED,
        );
    }
    bar(
        &mut legs,
        hub - Vec3::X * 3.4,
        hub + Vec3::X * 3.4,
        0.7,
        CHROME,
    );
    shop.stand(legs, at);

    const CABINS: usize = 12;
    let mut wheel = MeshBuilder::default();
    let on = |k: f32, radius: f32, x: f32| {
        let turn = Quat::from_rotation_x(TAU * k / CABINS as f32);
        turn * Vec3::Y * radius + Vec3::X * x
    };
    for x in [-2.3, 2.3] {
        for k in 0..CABINS {
            let k = k as f32;
            let color = [RED, BLUE][k as usize % 2];
            bar(&mut wheel, on(k, 1.0, x), on(k, radius, x), 0.38, color);
            for part in 0..3 {
                let [a, b] = [part, part + 1].map(|part| k + part as f32 / 3.0);
                bar(
                    &mut wheel,
                    on(a, radius, x),
                    on(b, radius, x),
                    0.5,
                    WHITE.with_alpha(1.0),
                );
                bar(
                    &mut wheel,
                    on(a, 0.62 * radius, x),
                    on(b, 0.62 * radius, x),
                    0.3,
                    YELLOW,
                );
            }
            bar(
                &mut wheel,
                on(k, 0.62 * radius, x),
                on(k + 1.0, radius, x),
                0.24,
                YELLOW,
            );
            orb(
                &mut wheel,
                on(k + 0.5, radius, x),
                Vec3::splat(0.42),
                Quat::IDENTITY,
                (5, 8),
                |_| LAMP,
            );
        }
        let cap = Transform::from_translation(Vec3::X * x)
            .with_rotation(Quat::from_rotation_z(-x.signum() * PI / 2.0));
        drum(
            &mut wheel,
            cap,
            &[(1.7, 0.0), (1.7, 0.5), (0.0, 0.9)],
            16,
            |_| RED,
        );
    }
    for k in 0..CABINS {
        bar(
            &mut wheel,
            on(k as f32, radius, -2.3),
            on(k as f32, radius, 2.3),
            0.3,
            CHROME,
        );
    }
    let speed = 0.028;
    let middle = at.transform_point(hub);
    let wheel = Moving {
        mesh: wheel.build(),
        each: vec![(
            at.with_translation(middle),
            Moves::Turns {
                rolls: true,
                speed,
                start: at.rotation,
            },
        )],
    };
    // The cabins, in two colours by turns: a tub, a roof on two posts, a
    // bear in it.
    let cabins = [(RED, 0, PLUSHES[1]), (BLUE, 1, PLUSHES[2])].map(|(color, first, bear)| {
        let mut cabin = MeshBuilder::default();
        let tub = [
            (0.9, -4.4),
            (1.7, -3.6),
            (1.8, -2.6),
            (1.6, -2.6),
            (1.5, -3.6),
            (0.0, -3.9),
        ];
        drum(&mut cabin, Transform::IDENTITY, &tub, 14, |k| {
            if k == 2 { WHITE } else { color }
        });
        for x in [-1.6, 1.6] {
            bar(
                &mut cabin,
                Vec3::new(x, -2.7, 0.0),
                Vec3::new(0.7 * x, -0.4, 0.0),
                0.16,
                CHROME,
            );
        }
        drum(
            &mut cabin,
            Transform::from_xyz(0.0, -0.5, 0.0),
            &[(2.0, 0.0), (1.9, 0.25), (0.0, 0.9)],
            14,
            |_| YELLOW,
        );
        soft_toy(
            &mut cabin,
            Vec3::Y * -3.8,
            0.0,
            0.62,
            (bear, false),
            false,
            |_| 0.9,
        );
        let each = (first..CABINS)
            .step_by(2)
            .map(|k| {
                let moves = Moves::Rides {
                    middle,
                    axle: at.rotation * Vec3::X,
                    radius,
                    phase: k as f32 / CABINS as f32,
                    speed,
                };
                (moves.at(0.0, at), moves)
            })
            .collect();
        Moving {
            mesh: cabin.build(),
            each,
        }
    });
    let [red, blue] = cabins;
    [wheel, red, blue]
}

/// A soft toy on a round stand, `height` tall together, presents about its
/// feet.
fn stand(height: f32, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let r = |k: u32| random01(seed + k);
    let out = 0.34 * height;
    let step = 0.055 * height;
    let color = shaded(
        one_of(&[RED, BLUE, Color::srgb(0.48, 0.22, 0.66)], r(0)),
        CARPET,
        1.0,
    );
    for k in 0..3 {
        let radius = out * (1.0 - 0.2 * k as f32);
        let low = step * k as f32;
        drum(
            &mut mesh,
            Transform::IDENTITY,
            &[
                (radius, low),
                (radius, low + 0.72 * step),
                (radius + 0.06, low + 0.72 * step),
                (radius + 0.06, low + 0.88 * step),
                (radius, low + 0.88 * step),
                (radius, low + step),
                (0.55 * radius, low + step),
            ],
            44,
            |k| match k {
                2 => LAMP,
                5 => color,
                _ => WHITE,
            },
        );
    }
    let top = 3.0 * step;
    drum(
        &mut mesh,
        Transform::IDENTITY,
        &[(0.6 * out, top), (0.0, top)],
        32,
        |_| color,
    );
    let toy = (one_of(&PLUSHES[..3], r(1)), false);
    soft_toy(
        &mut mesh,
        Vec3::Y * top,
        PI,
        (height - top) / 3.6,
        toy,
        true,
        |_| 1.0,
    );
    let boxes = 9;
    for k in 0..boxes {
        let r = |j: u32| random01(seed * 5 + k * 19 + j);
        let angle = TAU * (k as f32 + 0.5 * r(0)) / boxes as f32;
        let way = Vec2::from_angle(angle) * 0.9 * out;
        let size = 0.05 * height * (0.8 + 0.7 * r(1));
        let paint = one_of(&BALLS, r(2));
        let ribbon = one_of(&[CREAM, YELLOW, RED], r(3));
        let at = Transform::from_xyz(way.x, step, way.y)
            .with_rotation(Quat::from_rotation_y(TAU * r(4)));
        present(&mut mesh, at, size, (paint, ribbon));
    }
    mesh
}

/// A present, a cube `size` each way standing at `at`, tied with a ribbon.
fn present(mesh: &mut MeshBuilder, at: Transform, size: f32, (paint, ribbon): (Color, Color)) {
    let middle = at * Transform::from_xyz(0.0, size / 2.0, 0.0);
    slab(mesh, middle, Vec3::splat(size), shaded(paint, PAINT, 1.0));
    slab(
        mesh,
        middle,
        Vec3::new(0.2 * size, 1.02 * size, 1.02 * size),
        ribbon,
    );
    slab(
        mesh,
        middle,
        Vec3::new(1.02 * size, 1.02 * size, 0.2 * size),
        ribbon,
    );
    for side in [-1.0, 1.0] {
        let bow = at.transform_point(Vec3::new(0.2 * side * size, 1.1 * size, 0.0));
        let turn = at.rotation * Quat::from_rotation_z(0.5 * side);
        let loop_ = Vec3::new(0.22, 0.11, 0.1) * size;
        orb(mesh, bow, loop_, turn, (5, 8), |_| ribbon);
    }
}

/// A carpet with a town on it: blocks of green between grey streets with
/// their lines, wooden houses and trees on the blocks, toy cars along the
/// streets.
fn town(size: Vec2, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let half = size / 2.0;
    let flat = |mesh: &mut MeshBuilder, low: Vec2, high: Vec2, up: f32, color: Color| {
        let on = |x: f32, z: f32| (Vec3::new(x, up, z), Vec2::ZERO);
        let corners = [
            on(low.x, low.y),
            on(high.x, low.y),
            on(high.x, high.y),
            on(low.x, high.y),
        ];
        mesh.quad(corners, Vec3::Y, color);
    };
    let edge = kit::of(0.1, 0.24, 0.5, CARPET);
    boxed(
        &mut mesh,
        Vec3::new(-half.x, 0.0, -half.y),
        Vec3::new(half.x, 0.16, half.y),
        edge,
    );
    let road = kit::of(0.24, 0.25, 0.28, CARPET);
    let line = kit::of(0.86, 0.85, 0.8, CARPET);
    let inside = half - 1.0;
    flat(&mut mesh, -inside, inside, 0.19, road);
    // As many blocks each way as go in, `STREET` between them.
    const STREET: f32 = 4.6;
    let blocks = ((2.0 * inside - STREET) / 21.0).round().max(Vec2::ONE);
    let block = (2.0 * inside - STREET) / blocks - STREET;
    let pitch = block + STREET;
    let mut cars = 0;
    for i in 0..blocks.x as u32 {
        for j in 0..blocks.y as u32 {
            let r = |k: u32| random01(seed + (i * 41 + j) * 97 + k);
            let low = -inside + STREET + pitch * Vec2::new(i as f32, j as f32);
            let high = low + block;
            let middle = (low + high) / 2.0;
            let kerb = kit::of(0.7, 0.68, 0.62, CARPET);
            flat(&mut mesh, low, high, 0.22, kerb);
            let ground = one_of(
                &[
                    kit::of(0.24, 0.52, 0.2, CARPET),
                    kit::of(0.36, 0.6, 0.24, CARPET),
                    kit::of(0.78, 0.66, 0.42, CARPET),
                    kit::of(0.2, 0.5, 0.74, CARPET),
                ],
                r(0) * 0.999,
            );
            flat(&mut mesh, low + 0.8, high - 0.8, 0.25, ground);
            for k in 0..4 {
                let quarter = Vec2::new([-1.0, 1.0][k % 2], [-1.0, 1.0][k / 2]);
                let on = middle + quarter * block * 0.24;
                let r = |j: u32| r(20 + k as u32 * 9 + j);
                let foot = Vec3::new(on.x, 0.25, on.y);
                if r(0) < 0.55 {
                    wooden_house(&mut mesh, foot, block.min_element() * 0.34, r);
                } else {
                    wooden_tree(&mut mesh, foot, 0.75 + 0.5 * r(1));
                }
            }
            // The lines down the middle of the streets by it, and a car on
            // each.
            for (along, long) in [(Vec2::X, block.x), (Vec2::Y, block.y)] {
                let across = Vec2::new(along.y, along.x);
                let street = low - across * STREET / 2.0;
                let dashes = (long / 3.2) as u32;
                for k in 0..dashes {
                    let from = street + along * long * (k as f32 + 0.25) / dashes as f32;
                    let to = from + along * 0.5 * long / dashes as f32;
                    flat(
                        &mut mesh,
                        from - across * 0.13,
                        to + across * 0.13,
                        0.22,
                        line,
                    );
                }
                cars += 1;
                let r = |k: u32| random01(seed * 3 + cars * 23 + k);
                if r(0) < 0.85 {
                    let back = r(1) < 0.5;
                    let side = if back { -1.0 } else { 1.0 };
                    let on = street + along * long * r(2) + across * side * STREET * 0.25;
                    let way = if back { -along } else { along };
                    let at = Transform::from_xyz(on.x, 0.2, on.y)
                        .with_rotation(Quat::from_rotation_y(way.x.atan2(way.y)));
                    car(&mut mesh, at, one_of(&BALLS, r(3)));
                }
            }
        }
    }
    mesh
}

/// A house of painted wooden blocks, `wide` metres, on the town's carpet.
fn wooden_house(mesh: &mut MeshBuilder, foot: Vec3, wide: f32, r: impl Fn(u32) -> f32) {
    let paint = one_of(
        &[CREAM, YELLOW, RED, BLUE, Color::srgb(0.9, 0.55, 0.62)],
        r(2),
    );
    let paint = shaded(paint, PAINT, 1.0);
    let tall = wide * (0.7 + 0.7 * r(3));
    let half = Vec3::new(wide / 2.0, tall / 2.0, wide * 0.4);
    let middle = foot + Vec3::Y * half.y;
    boxed(mesh, middle - half, middle + half, paint);
    let dark = kit::of(0.14, 0.2, 0.3, PAINT);
    for side in [-1.0_f32, 1.0] {
        for (x, up, size) in [(-0.27, 0.62, 0.2), (0.27, 0.62, 0.2), (0.0, 0.2, 0.2)] {
            let on = foot + Vec3::new(x * wide, up * tall, side * (half.z + 0.03));
            let at = Transform::from_translation(on);
            let color = if up < 0.5 { MAPLE } else { dark };
            let size = Vec3::new(size * wide, if up < 0.5 { 0.4 } else { 0.28 } * tall, 0.06);
            slab(mesh, at, size, color);
        }
    }
    let roof = shaded(one_of(&[RED, GREEN, BLUE], r(4)), PAINT, 1.0);
    let (eaves, ridge) = (foot.y + tall, foot.y + tall + 0.42 * wide);
    let on = |x: f32, up: f32, z: f32| {
        (
            Vec3::new(foot.x + x * wide * 0.56, up, foot.z + z * half.z * 1.12),
            Vec2::ZERO,
        )
    };
    for side in [-1.0, 1.0] {
        mesh.quad(
            [
                on(side, eaves, -1.0),
                on(side, eaves, 1.0),
                on(0.0, ridge, 1.0),
                on(0.0, ridge, -1.0),
            ],
            Vec3::new(side, 1.0, 0.0),
            roof,
        );
        mesh.triangle(
            [
                on(-1.0, eaves, side),
                on(1.0, eaves, side),
                on(0.0, ridge, side),
            ],
            Vec3::Z * side,
            paint,
        );
    }
}

fn wooden_tree(mesh: &mut MeshBuilder, foot: Vec3, scale: f32) {
    let at = Transform::from_translation(foot).with_scale(Vec3::splat(scale));
    drum(mesh, at, &[(0.35, 0.0), (0.35, 1.4)], 8, |_| MAPLE);
    let green = kit::of(0.1, 0.42, 0.18, PAINT);
    for (radius, low, high) in [(1.6, 1.2, 3.4), (1.2, 2.5, 4.8)] {
        drum(
            mesh,
            at,
            &[(0.0, low), (radius, low), (0.0, high)],
            12,
            |_| green,
        );
    }
}

/// A toy car about 3 m long at `at`, its front along +Z.
fn car(mesh: &mut MeshBuilder, at: Transform, color: Color) {
    let part = |x: f32, up: f32, z: f32| at * Transform::from_xyz(x, up, z);
    slab(mesh, part(0.0, 0.66, 0.0), Vec3::new(1.5, 0.6, 3.1), color);
    slab(
        mesh,
        part(0.0, 1.18, -0.15),
        Vec3::new(1.3, 0.5, 1.6),
        Color::srgb(0.06, 0.09, 0.13),
    );
    slab(
        mesh,
        part(0.0, 1.46, -0.15),
        Vec3::new(1.34, 0.1, 1.5),
        color,
    );
    let light = kit::of(1.0, 0.95, 0.8, LIGHT).with_luminance(0.5);
    for x in [-0.5, 0.5] {
        slab(mesh, part(x, 0.74, 1.56), Vec3::new(0.32, 0.2, 0.05), light);
    }
    let tyre = Color::srgb(0.05, 0.05, 0.06);
    for (x, z) in [(-0.78, -0.95), (0.78, -0.95), (-0.78, 0.95), (0.78, 0.95)] {
        let wheel = part(x, 0.38, z)
            * Transform::from_rotation(Quat::from_rotation_z(-x.signum() * PI / 2.0));
        drum(
            mesh,
            wheel,
            &[(0.38, -0.1), (0.38, 0.12), (0.0, 0.16)],
            12,
            |k| {
                if k == 0 { tyre } else { CHROME }
            },
        );
    }
}

/// A column of the building's, `tall`: round, clad in the shop's colour at
/// its foot, posters round it, a ring of light over them.
fn column(tall: f32, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let paint = kit::of(0.66, 0.68, 0.7, PAINT);
    let foot = shaded(one_of(&[BLUE, RED, GREEN], random01(seed)), PAINT, 1.0);
    drum(
        &mut mesh,
        Transform::IDENTITY,
        &[
            (COLUMN + 0.3, 0.0),
            (COLUMN + 0.3, 4.0),
            (COLUMN + 0.05, 4.3),
            (COLUMN + 0.05, 5.0),
            (COLUMN, 5.0),
            (COLUMN, 21.0),
            (COLUMN + 0.3, 21.0),
            (COLUMN + 0.3, 21.8),
            (COLUMN, 21.8),
            (COLUMN, tall),
        ],
        28,
        |k| match k {
            0 | 1 => foot,
            2 => YELLOW,
            6 => LAMP,
            5 | 7 => foot,
            _ => paint,
        },
    );
    // The posters, bent round it.
    for k in 0..3 {
        let (from, part) = kit::front((random01(seed + 3 + k) * kit::FRONTS as f32) as u32);
        let wide = 1.75;
        let (low, high) = (8.0, 8.0 + wide * (COLUMN + 0.12) * 1.5 * 1.35);
        let middle = TAU * k as f32 / 3.0;
        let white = kit::of(1.0, 1.0, 1.0, PRINT);
        mesh.sheet((8, 1), |u, v| {
            let (u, v) = (u as f32 / 8.0, v as f32);
            // (Seen from outside, its left is further round.)
            let way = Vec2::from_angle(middle + wide * (0.5 - u));
            let on = way * (COLUMN + 0.1);
            let up = low + (high - low) * v;
            let told = from + part * Vec2::new(u, 1.0 - v);
            (
                Vec3::new(on.x, up, on.y),
                Vec3::new(way.x, 0.0, way.y),
                told,
                white,
            )
        });
    }
    mesh
}

/// Balloons in a bunch, on their strings.
fn balloons(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let r = |k: u32| random01(seed + k);
    let knot = Vec3::Y * 1.2;
    present(
        &mut mesh,
        Transform::IDENTITY,
        1.2,
        (one_of(&BALLS, r(0)), CREAM),
    );
    let count = 11;
    for k in 0..count {
        let r = |j: u32| random01(seed * 3 + k * 7 + j);
        let share = (k as f32 + 0.5) / count as f32;
        let way = Vec2::from_angle(k as f32 * 2.4) * 2.6 * share.sqrt();
        let on = Vec3::new(way.x, 15.0 - 5.0 * share + 0.8 * r(0), way.y);
        let color = one_of(&BALLS, r(1));
        let size = Vec3::new(1.12, 1.35, 1.12) * (0.9 + 0.25 * r(2));
        let tilt = Quat::from_rotation_z(-0.07 * way.x) * Quat::from_rotation_x(0.07 * way.y);
        orb(&mut mesh, on, size, tilt, (10, 16), |_| color);
        bar(&mut mesh, knot, on - Vec3::Y * size.y, 0.05, WHITE);
    }
    mesh
}

/// How much of the ground a display turned `heading` takes, in points about
/// a metre and a half apart over its rectangle.
#[cfg(test)]
pub fn ground_of(display: &Display, half: Vec2) -> Vec<Vec2> {
    let steps = (half / 0.75).ceil().max(Vec2::ONE).as_ivec2();
    let turn = Quat::from_rotation_y(display.heading);
    (0..=steps.x)
        .flat_map(|i| (0..=steps.y).map(move |j| Vec2::new(i as f32, j as f32)))
        .map(|at| {
            let local = half * (2.0 * at / steps.as_vec2() - 1.0);
            display.center + (turn * Vec3::new(local.x, 0.0, local.y)).xz()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests::{road_near, stores};
    use super::*;

    #[test]
    fn no_display_stands_in_the_way_of_the_roads() {
        crate::game::register();
        for (name, store, track) in stores() {
            assert!(!store.displays.is_empty(), "{name}");
            let mut wrong = Vec::new();
            for display in store.displays {
                let (half, low, high) = display.takes(store.ceiling);
                // (And three metres under the road, for its deck.)
                let near = ground_of(display, half)
                    .into_iter()
                    .map(|point| road_near(&track, point, low - 3.0, high + 3.0))
                    .fold(f32::INFINITY, f32::min);
                if near < track.wall() + 1.0 {
                    wrong.push(format!(
                        "{:?} at {}: {near:.1} m",
                        display.kind, display.center
                    ));
                }
            }
            assert!(wrong.is_empty(), "{name}:\n{}", wrong.join("\n"));
        }
    }

    #[test]
    fn the_displays_stand_clear_of_each_other_and_of_all_else() {
        crate::game::register();
        for (name, store, _) in stores() {
            let mut wrong = Vec::new();
            let (min, max) = store.room;
            let deep = super::super::shelves::WALL_SHELF_DEPTH;
            // Whether `point` is within the display, `spare` metres round it.
            let within = |display: &Display, half: Vec2, point: Vec2, spare: f32| {
                let turn = Quat::from_rotation_y(-display.heading);
                let off = point - display.center;
                let local = (turn * Vec3::new(off.x, 0.0, off.y)).xz();
                local.abs().cmple(half + spare).all()
            };
            for (k, display) in store.displays.iter().enumerate() {
                let what = format!("{:?} at {}", display.kind, display.center);
                let (half, low, high) = display.takes(store.ceiling);
                let ground = ground_of(display, half);
                if !(ground.iter())
                    .all(|at| at.cmpge(min + deep).all() && at.cmple(max - deep).all())
                {
                    wrong.push(format!("{what}: in the wall's shelves"));
                }
                for other in &store.displays[k + 1..] {
                    let (wide, from, to) = other.takes(store.ceiling);
                    if low < to && from < high {
                        let meet = ground.iter().any(|&at| within(other, wide, at, 0.0))
                            || (ground_of(other, wide).iter())
                                .any(|&at| within(display, half, at, 0.0));
                        if meet {
                            wrong.push(format!("{what}: {:?} at {}", other.kind, other.center));
                        }
                    }
                }
                for furniture in store.furniture {
                    let over = low < furniture.top - 0.01;
                    if over
                        && (ground.iter())
                            .any(|&at| furniture.local(at).abs().cmple(furniture.size / 2.0).all())
                    {
                        wrong.push(format!(
                            "{what}: under the furniture at {}",
                            furniture.center
                        ));
                    }
                }
                for tower in store.towers {
                    let near = (ground.iter())
                        .map(|at| at.distance(tower.center))
                        .fold(f32::INFINITY, f32::min);
                    if near < tower.radius + 3.0 {
                        wrong.push(format!("{what}: the tower at {}", tower.center));
                    }
                }
                for (at, foot, reach, tall) in super::super::tests::standing(store) {
                    if low < foot + tall && foot < high && within(display, half, at, 0.8 * reach) {
                        wrong.push(format!("{what}: what stands at {at}, {reach:.1} m round"));
                    }
                }
            }
            assert!(wrong.is_empty(), "{name}:\n{}", wrong.join("\n"));
        }
    }

    #[test]
    fn a_ferris_wheel_s_cabins_hang_upright_from_its_rim() {
        let at = Transform::from_xyz(3.0, 2.0, 5.0).with_rotation(Quat::from_rotation_y(0.7));
        let mut shop = Shop::default();
        let [wheel, red, blue] = ferris_wheel(&mut shop, at, 20.0);
        let (_, turns) = wheel.each[0];
        assert_eq!(red.each.len() + blue.each.len(), 12);
        for elapsed in [0.0, 3.0, 11.0] {
            let hub = turns.at(elapsed, wheel.each[0].0);
            for &(start, moves) in red.each.iter().chain(&blue.each) {
                let cabin = moves.at(elapsed, start);
                assert!(cabin.rotation.angle_between(at.rotation) < 1e-3);
                // On one of the wheel's spokes' ends.
                let local = hub.rotation.inverse() * (cabin.translation - hub.translation);
                assert!(local.x.abs() < 1e-3, "{local}");
                let spoke = local.y.atan2(local.z) / TAU * 12.0;
                assert!((spoke - spoke.round()).abs() < 1e-2, "{spoke}");
            }
        }
    }
}
