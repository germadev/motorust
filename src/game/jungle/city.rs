//! The stone city the forest has grown over, in Selva del Jaguar: the great
//! pyramid the lap goes up through and leaps off, the ball court round its
//! start, the white causeway's borders, and what stands round about.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use super::carving::*;
use super::kit::*;
use super::plants;
use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::Span;
use motorust_engine::world::terrain::Terrain;

/// How far under the ground its walls go down (m).
const BURIED: f32 = 3.0;

/// A temple on its steep pyramid: its steps to +Z.
pub fn temple(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let (levels, rise) = (7, 2.7);
    let half = |k: usize| 13.0 - 1.35 * k as f32;
    let foot = Vec2::splat(half(0) + 0.6);
    let deep = at(0.0, -BURIED, 0.0);
    battered(&mut mesh, deep, foot, foot, BURIED + 0.3, DARK_STONE);
    for k in 0..levels {
        let color = if (k + seed as usize) % 3 == 1 {
            DARK_STONE
        } else {
            STONE
        };
        let on = at(0.0, 0.3 + rise * k as f32, 0.0);
        let sort = (color, [true; 4], seed + k as u32);
        level(&mut mesh, on, Vec2::splat(half(k)), rise, [1.3; 2], sort);
        let over = on * at(0.0, rise, 0.0);
        overgrown(
            &mut mesh,
            over,
            Vec2::splat(half(k) - 0.2),
            4.4,
            seed * 7 + 40 * k as u32,
        );
    }
    let top = 0.3 + rise * levels as f32;
    let front = half(levels - 1) - 0.4;
    stairs(
        &mut mesh,
        Vec3::new(0.0, 0.0, half(0) + 3.6),
        Vec3::new(0.0, top, front),
        5.0,
        26,
    );
    let size = Vec3::new(7.4, 4.6, 5.2);
    shrine(&mut mesh, at(0.0, top, -0.9), size, 3);
    let roof = at(0.0, top + 0.6 + size.y, -0.9);
    overgrown(&mut mesh, roof, size.xz() / 2.0, 2.2, seed + 900);
    fallen(&mut mesh, Transform::IDENTITY, foot, 16, seed + 77);
    mesh
}

/// A long house of many doorways, on its platform, with steps to +Z.
pub fn palace() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let half = Vec2::new(23.0, 9.0);
    let deep = at(0.0, -BURIED, 0.0);
    battered(&mut mesh, deep, half + 1.0, half + 0.6, BURIED, STONE);
    let color = (STONE, [true; 4], 5);
    level(
        &mut mesh,
        at(0.0, 0.0, 0.0),
        half + 0.3,
        1.7,
        [1.2; 2],
        color,
    );
    level(
        &mut mesh,
        at(0.0, 1.7, 0.0),
        half - 1.4,
        1.6,
        [1.2; 2],
        color,
    );
    overgrown(&mut mesh, at(0.0, 1.7, 0.0), half, 3.6, 31);
    stairs(
        &mut mesh,
        Vec3::new(0.0, 0.0, half.y + 3.0),
        Vec3::new(0.0, 3.3, half.y - 2.2),
        14.0,
        9,
    );
    for (x, wide, doors) in [(-10.5, 20.0, 6), (12.0, 16.0, 5)] {
        let on = at(x, 3.3, -0.5);
        let size = Vec3::new(wide, 4.6, 8.0);
        hall(&mut mesh, on, size, doors, (CREAM, RELIEF));
        let roof = on * at(0.0, size.y + 0.1, 0.0);
        overgrown(&mut mesh, roof, size.xz() / 2.0, 3.0, 57 + doors as u32);
    }
    // Its tower, three floors open to the four winds.
    for floor in 0..3 {
        let y = 7.9 + 3.3 * floor as f32;
        let out = 2.6 - 0.25 * floor as f32;
        for (s, t) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let post = at(1.0 + s * (out - 0.6), y, -0.8 + t * (out - 0.6));
            let thick = Vec2::splat(0.62);
            battered(&mut mesh, post, thick, thick, 2.5, CREAM);
            let foot = thick + 0.1;
            battered(&mut mesh, post, foot, foot, 0.3, WHITE_STONE);
        }
        let roof = at(1.0, y + 2.4, -0.8);
        for (up, more, less, tall, color) in [
            (0.0, 0.42, 0.42, 0.16, WHITE_STONE),
            (0.16, 0.24, 0.05, 0.6, RELIEF),
            (0.76, 0.3, 0.36, 0.14, WHITE_STONE),
        ] {
            let (foot, top) = (Vec2::splat(out + more), Vec2::splat(out + less));
            battered(&mut mesh, roof * at(0.0, up, 0.0), foot, top, tall, color);
        }
        for k in 0..4 {
            let way = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2 * k as f32));
            let mask = roof * way * at(0.0, 0.46, out + 0.2).with_scale(Vec3::splat(0.36));
            mesh.join(rain(), mask);
        }
    }
    comb(&mut mesh, at(1.0, 17.8, -0.8), 1.7, 2.6);
    fallen(&mut mesh, Transform::IDENTITY, half + 1.0, 14, 19);
    mesh
}

/// A round tower on two platforms, its dome half fallen in: they watched the
/// stars from it.
pub fn observatory() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let deep = Vec2::splat(13.4);
    battered(&mut mesh, at(0.0, -BURIED, 0.0), deep, deep, BURIED, STONE);
    for (half, y, tall) in [(13.2, 0.0, 2.0), (9.0, 2.0, 2.2)] {
        let sort = (STONE, [true; 4], y as u32);
        level(
            &mut mesh,
            at(0.0, y, 0.0),
            Vec2::splat(half),
            tall,
            [1.6; 2],
            sort,
        );
        let over = at(0.0, y + tall, 0.0);
        overgrown(&mut mesh, over, Vec2::splat(half - 0.2), 3.4, 71 + y as u32);
    }
    stairs(
        &mut mesh,
        Vec3::new(0.0, 0.0, 16.5),
        Vec3::new(0.0, 4.2, 8.6),
        6.0,
        11,
    );
    let wall = [
        (6.0, 4.2),
        (6.0, 4.6),
        (5.6, 4.7),
        (5.5, 7.6),
        (5.9, 7.7),
        (5.9, 7.95),
        (5.65, 8.0),
        (5.7, 8.7),
        (6.1, 8.8),
        (6.15, 9.05),
        (5.3, 9.1),
    ];
    drum(&mut mesh, Transform::IDENTITY, &wall, 24, |k| match k {
        6 => RED_RELIEF,
        0 | 1 | 4 | 8 | 9 => WHITE_STONE,
        _ => STONE,
    });
    for k in 0..12 {
        let way = Quat::from_rotation_y(TAU * (k as f32 + 0.5) / 12.0);
        let mask = Transform::from_translation(way * Vec3::new(0.0, 8.35, 5.7))
            .with_rotation(way)
            .with_scale(Vec3::splat(0.46));
        mesh.join(rain(), mask);
    }
    let dome = [
        (5.3, 9.0),
        (5.1, 10.6),
        (4.2, 12.2),
        (2.8, 13.3),
        (1.6, 13.6),
    ];
    drum(&mut mesh, Transform::IDENTITY, &dome, 20, |_| DARK_STONE);
    drum(
        &mut mesh,
        Transform::IDENTITY,
        &[(1.6, 13.6), (1.3, 12.0), (0.0, 11.9)],
        20,
        |_| SHADE,
    );
    for k in 0..4 {
        let way = Quat::from_rotation_y(TAU * k as f32 / 4.0);
        let door = Transform::from_translation(way * Vec3::new(0.0, 5.6, 5.1)).with_rotation(way);
        slab(&mut mesh, door, Vec3::new(1.3, 2.8, 1.1), SHADE);
        // Its jambs and its lintel, out from the wall.
        for side in [-1.0, 1.0] {
            let jamb = door * at(side * 0.85, 0.0, 0.25);
            slab(&mut mesh, jamb, Vec3::new(0.4, 2.8, 0.9), WHITE_STONE);
        }
        let over = door * at(0.0, 1.6, 0.25);
        slab(&mut mesh, over, Vec3::new(2.5, 0.42, 1.0), RELIEF);
    }
    let brim = at(0.0, 9.1, 0.0);
    overgrown(&mut mesh, brim, Vec2::splat(4.4), 2.6, 88);
    fallen(&mut mesh, Transform::IDENTITY, Vec2::splat(13.4), 14, 91);
    mesh
}

/// A stone as tall as three men, carved all over with a king and his dates.
pub fn stela(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let tall = 3.4 + 1.2 * random01(seed);
    let lean = Transform::from_xyz(0.0, 0.0, 0.0)
        .with_rotation(Quat::from_rotation_z(0.12 * (random01(seed + 1) - 0.5)));
    battered(
        &mut mesh,
        at(0.0, -1.0, 0.0),
        Vec2::new(1.5, 1.1),
        Vec2::new(1.4, 1.0),
        1.35,
        DARK_STONE,
    );
    battered(
        &mut mesh,
        lean,
        Vec2::new(0.85, 0.36),
        Vec2::new(0.95, 0.32),
        tall,
        RELIEF,
    );
    let head = lean * at(0.0, tall, 0.0);
    battered(
        &mut mesh,
        head,
        Vec2::new(0.95, 0.32),
        Vec2::new(0.5, 0.25),
        0.5,
        RELIEF,
    );
    // The king it is of, out of it, and his dates down its edges.
    let figure = lean * at(0.0, 0.42, 0.3).with_scale(Vec3::new(0.72, tall * 0.26, 0.62));
    mesh.join(king(), figure);
    for side in [-1.0, 1.0] {
        for k in 0..5 {
            let y = tall * (0.14 + 0.17 * k as f32);
            let glyph = lean * at(side * 0.72, y, 0.36);
            slab(&mut mesh, glyph, Vec3::new(0.26, 0.12 * tall, 0.1), RELIEF);
        }
    }
    plants::tuft(&mut mesh, Vec3::new(1.1, 0.3, 0.6), 0.6, seed);
    // The altar at its foot.
    drum(
        &mut mesh,
        at(0.0, 0.0, 2.3),
        &[(0.85, -0.6), (0.9, 0.55), (0.0, 0.56)],
        14,
        |_| RELIEF,
    );
    mesh
}

/// A house of poles under a tall roof of thatch, round at its ends, its
/// doorway to +Z.
pub fn hut(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let long = 2.2 + 1.2 * random01(seed);
    let wide = 2.5;
    // An oval: two half rounds and what is between them.
    let oval = |u: f32, out: f32| {
        let way = Vec2::from_angle(TAU * u);
        Vec2::new(
            way.x * out + long * way.x.signum() * (way.x.abs() * 4.0).min(1.0),
            way.y * out,
        )
    };
    let around = TAU * wide + 4.0 * long;
    battered(
        &mut mesh,
        at(0.0, -1.2, 0.0),
        Vec2::new(long + wide + 0.5, wide + 0.5),
        Vec2::new(long + wide + 0.4, wide + 0.4),
        1.5,
        WHITE_STONE,
    );
    sheet(
        &mut mesh,
        (28, 1),
        Vec2::new(around, 2.0),
        |u, v| {
            let on = oval(u, wide);
            Vec3::new(on.x, 0.3 + 2.0 * v, on.y)
        },
        |_, _| CREAM,
    );
    // The poles it is of, out of the daub.
    for k in 0..36 {
        let on = oval(k as f32 / 36.0, wide + 0.04);
        let foot = Vec3::new(on.x, 0.2, on.y);
        mesh.beam(foot, foot + Vec3::Y * 2.0, 0.11, 0.11, WOOD);
    }
    let ridge = long * 0.7;
    sheet(
        &mut mesh,
        (28, 4),
        Vec2::new(around, 4.6),
        |u, v| {
            let eave = oval(u, wide + 0.9);
            let top = Vec2::new((eave.x * 0.6).clamp(-ridge, ridge), 0.0);
            let on = eave.lerp(top, v);
            // (A little hollow, as thatch lies.)
            Vec3::new(on.x, 1.9 + 3.6 * v.powf(0.86), on.y)
        },
        |_, _| THATCH,
    );
    slab(
        &mut mesh,
        at(0.0, 1.2, wide - 0.05),
        Vec3::new(1.1, 1.8, 0.35),
        SHADE,
    );
    mesh.beam(
        Vec3::new(-ridge - 0.2, 5.5, 0.0),
        Vec3::new(ridge + 0.2, 5.5, 0.0),
        0.4,
        0.3,
        THATCH,
    );
    mesh
}

/// A stall of the market's: a cloth of palm on four poles, over baskets of
/// what there is.
pub fn stall(seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    for (x, z) in [(-1.6, -1.1), (1.6, -1.1), (-1.6, 1.1), (1.6, 1.1)] {
        let top = if z > 0.0 { 2.2 } else { 2.7 };
        mesh.beam(Vec3::new(x, -0.4, z), Vec3::new(x, top, z), 0.1, 0.1, WOOD);
    }
    let roof = Transform::from_xyz(0.0, 2.5, 0.0).with_rotation(Quat::from_rotation_x(0.22));
    slab(&mut mesh, roof, Vec3::new(3.9, 0.14, 3.0), THATCH);
    for k in 0..4 {
        let color = [FRUIT, JADE, STUCCO, BONE][(k + seed as usize) % 4];
        let foot = at(-1.2 + 0.8 * k as f32, 0.0, 0.5);
        drum(
            &mut mesh,
            foot,
            &[
                (0.26, 0.0),
                (0.38, 0.5),
                (0.36, 0.5),
                (0.2, 0.66),
                (0.0, 0.7),
            ],
            9,
            |part| if part < 2 { THATCH } else { color },
        );
    }
    mesh
}

/// A canoe, dug out of one trunk.
pub fn canoe() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let hull = |u: f32, inside: f32| {
        move |v: f32| {
            let z = 3.4 * (2.0 * u - 1.0);
            let wide = (0.62 - inside) * (1.0 - (z / 3.4).powi(4)).max(0.02);
            let round = PI * v;
            let sheer = 0.25 * (z / 3.4).powi(2);
            Vec3::new(
                wide * round.cos(),
                0.42 + sheer - (0.62 - inside) * round.sin(),
                z,
            )
        }
    };
    for inside in [0.0, 0.1] {
        sheet(
            &mut mesh,
            (12, 6),
            Vec2::new(6.8, 1.9),
            |u, v| hull(u, inside)(v),
            |_, _| WOOD,
        );
    }
    slab(
        &mut mesh,
        at(0.0, 0.35, 0.9),
        Vec3::new(1.1, 0.06, 0.3),
        WOOD,
    );
    mesh
}

/// What is left of a wall, with a corbelled arch through it.
pub fn arch() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    for side in [-1.0, 1.0] {
        battered(
            &mut mesh,
            at(side * 4.6, -BURIED, 0.0),
            Vec2::new(2.6, 1.7),
            Vec2::new(2.4, 1.5),
            BURIED + 4.0,
            STONE,
        );
        // Each course out over the one under it, to meet in the middle.
        for k in 0..4 {
            let into = 2.2 - 0.62 * (k + 1) as f32;
            let (low, high) = (4.0 + 0.7 * k as f32, 4.7 + 0.7 * k as f32);
            let (a, b) = (side * into.max(0.0), side * 7.0);
            boxed(
                &mut mesh,
                Vec3::new(a.min(b), low, -1.5),
                Vec3::new(a.max(b), high, 1.5),
                STONE,
            );
        }
    }
    battered(
        &mut mesh,
        at(0.0, 6.8, 0.0),
        Vec2::new(7.3, 1.8),
        Vec2::new(7.0, 1.4),
        1.9,
        RELIEF,
    );
    for (y, out) in [(6.75, 0.2), (8.6, 0.35)] {
        let half = Vec2::new(7.3, 1.8) + out;
        battered(&mut mesh, at(0.0, y, 0.0), half, half, 0.26, WHITE_STONE);
    }
    for k in 0..5 {
        let x = 2.7 * (k as f32 - 2.0);
        for way in [0.0, PI] {
            let face = Transform::from_rotation(Quat::from_rotation_y(way));
            let mask = face * at(x, 7.8, 1.66).with_scale(Vec3::splat(0.8));
            mesh.join(rain(), mask);
        }
    }
    comb(&mut mesh, at(0.0, 8.8, 0.0), 3.6, 3.0);
    overgrown(&mut mesh, at(0.0, 8.86, 0.0), Vec2::new(7.2, 1.8), 1.9, 45);
    fallen(&mut mesh, Transform::IDENTITY, Vec2::new(7.0, 1.7), 9, 12);
    mesh
}

/// The great pyramid, the lap up through it to its top and off that: where
/// the lap goes up onto it, the middle of it, and where it comes down off
/// what is past it (m along the lap), the middle on a straight.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pyramid {
    pub from: f32,
    pub middle: f32,
    pub brink: f32,
    pub to: f32,
}

/// Its levels: how many, how high each is, how far the lowest reaches from
/// the middle to either side and along the lap, and how much less each does.
const LEVELS: usize = 8;
const RISE: f32 = 3.0;
const REACH: Vec2 = Vec2::new(52.0, 46.0);
const IN: Vec2 = Vec2::new(4.9, 4.4);
/// How many of them the lap goes up to, and through the rest in a cleft.
const CLIMBED: f32 = 4.7;
/// How far past the track's walls its own stand (m).
const PAST: f32 = 0.8;
/// How far over the track what bridges the cleft is (m).
const GATE: f32 = 8.4;

impl Pyramid {
    /// A frame at its middle, on its lowest level: +Z the way the lap goes.
    pub fn frame(&self, track: &Track) -> Transform {
        let index = track.index_at(self.middle);
        let here = track.offset_point(index, 0.0);
        let on = track.offset_point(track.index_at(self.middle + 6.0), 0.0) - here;
        let foot = track.surface_point(index, 0.0).y - RISE * CLIMBED;
        Transform::from_xyz(here.x, foot, here.y)
            .with_rotation(Quat::from_rotation_y(on.x.atan2(on.y)))
    }

    /// The room it takes: a round for each quarter of it.
    pub fn takes(&self, track: &Track) -> Vec<Footprint> {
        let frame = self.frame(track);
        let quarter = REACH / 2.0;
        [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .map(|(s, t)| frame.transform_point(Vec3::new(quarter.x * s, 0.0, quarter.y * t)))
            .map(|middle| (middle.xz(), quarter.length()))
            .to_vec()
    }

    pub fn built(&self, track: &Track, terrain: &Terrain) -> MeshBuilder {
        let mut mesh = MeshBuilder::default();
        let frame = self.frame(track);
        let inner = track.wall() + PAST;
        let half = |k: usize| REACH - IN * k as f32;
        let top = RISE * LEVELS as f32;
        for side in [-1.0, 1.0] {
            for k in 0..LEVELS {
                let out = half(k);
                let (low, tall) = if k == 0 {
                    (-9.0, 9.0 + RISE)
                } else {
                    (RISE * k as f32, RISE)
                };
                let middle = (inner + out.x) / 2.0;
                let wide = Vec2::new((out.x - inner) / 2.0, out.y);
                let on = frame * at(side * middle, low, 0.0);
                let color = if k % 2 == 1 { DARK_STONE } else { STONE };
                let outer = if side > 0.0 { [0.0, 2.0] } else { [2.0, 0.0] };
                // To whoever comes, out to the forest and, where the lap goes
                // through, to who rides between.
                let deep = if k == 0 { 9.0 } else { 0.0 };
                if deep > 0.0 {
                    battered(&mut mesh, on, wide, wide, deep, color);
                }
                let through = k >= CLIMBED as usize;
                let carved = [true, side > 0.0 || through, true, side < 0.0 || through];
                let sort = (color, carved, 11 * k as u32 + (side > 0.0) as u32);
                let up = on * at(0.0, deep, 0.0);
                level(&mut mesh, up, wide, tall - deep, outer, sort);
                let over = up * at(0.0, tall - deep, 0.0);
                let seed = 300 * k as u32 + (side > 0.0) as u32 * 50;
                // (Nothing on the edge of the cleft: it would hang over it.)
                let aside = over * at(side * 1.6, 0.0, 0.0);
                let half = wide - Vec2::new(1.6, 0.2);
                overgrown(&mut mesh, aside, half, 5.5, seed);
            }
            // A stair up each flank.
            let foot = Vec3::new(side * (half(0).x + 4.0), 0.0, 0.0);
            let brow = Vec3::new(side * (half(LEVELS - 1).x - 0.6), top, 0.0);
            let mut flank = MeshBuilder::default();
            stairs(&mut flank, foot, brow, 9.0, 36);
            mesh.join(flank, frame);
            // The jaguars that look down the ramp, either side of the cleft.
            let k = CLIMBED as usize;
            let out = inner + 5.4;
            let deep = -half(k).y - 0.2;
            let mask = frame
                * at(side * out, RISE * k as f32 + 0.4, deep)
                    .with_rotation(Quat::from_rotation_y(PI))
                    .with_scale(Vec3::splat(0.95));
            mesh.join(jaguar(), mask);
        }
        // What bridges the cleft, and the temple on it, over whoever rides
        // through.
        let low = RISE * CLIMBED + GATE;
        let long = 2.0 * half(LEVELS - 1).y - 6.0;
        slab(
            &mut mesh,
            frame * at(0.0, (low + top) / 2.0 + 0.3, 0.0),
            Vec3::new(2.0 * inner + 0.4, top - low + 0.6, long),
            RED_RELIEF,
        );
        // Mouldings across it, and the god of rain looking down from it.
        for (y, out) in [(low - 0.05, 0.3), (top - 0.35, 0.35), (top + 0.35, 0.6)] {
            let across = Vec3::new(2.0 * inner + 0.6, 0.5, long + 2.0 * out);
            slab(
                &mut mesh,
                frame * at(0.0, y + 0.25, 0.0),
                across,
                WHITE_STONE,
            );
        }
        for way in [0.0, PI] {
            for k in 0..3 {
                let face = Transform::from_rotation(Quat::from_rotation_y(way));
                let x = 4.6 * (k as f32 - 1.0);
                let y = (low + top) / 2.0;
                let mask = at(x, y, long / 2.0 + 0.1).with_scale(Vec3::splat(0.42 * (top - low)));
                mesh.join(rain(), frame * face * mask);
            }
        }
        let look = Quat::from_rotation_y(PI);
        let on = frame * at(0.0, top + 0.55, 0.0).with_rotation(look);
        shrine(&mut mesh, on, Vec3::new(24.0, 6.4, 11.0), 5);
        let roof = on * at(0.0, 7.0, 0.0);
        overgrown(&mut mesh, roof, Vec2::new(12.0, 5.5), 3.0, 640);
        self.ramp(track, terrain, &mut mesh);
        mesh
    }

    /// What the lap itself is on: the earth on the ramp, up to the brink and
    /// past it on a causeway, and its masonry down to the ground either side.
    fn ramp(&self, track: &Track, terrain: &Terrain, mesh: &mut MeshBuilder) {
        let step = track.step_length();
        let index = |s: f32| track.index_at(s);
        let count = ((self.to - self.from) / step).round() as usize;
        const LANES: usize = 6;
        let wall = track.wall() + PAST;
        for k in 0..count {
            let (a, b) = (
                self.from + k as f32 * step,
                self.from + (k + 1) as f32 * step,
            );
            let on = |s: f32, out: f32| {
                let reach = out.clamp(-track.wall(), track.wall());
                let up = track.surface_point(index(s), reach).y;
                track.offset_point(index(s), out).extend(up).xzy()
            };
            for lane in 0..LANES {
                let out =
                    [lane, lane + 1].map(|lane| wall * (2.0 * lane as f32 / LANES as f32 - 1.0));
                let corners = [(a, out[0]), (b, out[0]), (b, out[1]), (a, out[1])]
                    .map(|(s, out)| (on(s, out), Vec2::new(out, s)));
                mesh.quad(corners, Vec3::Y, EARTH);
            }
            for side in [-1.0, 1.0] {
                let (near, far) = (on(a, side * wall), on(b, side * wall));
                let away = (near - on(a, 0.0)).with_y(0.0).normalize_or(Vec3::X);
                let down = |top: Vec3| {
                    let ground = terrain.height(top.xz()).min(top.y) - 2.5;
                    (top + away * 0.08 * (top.y - ground)).with_y(ground)
                };
                let (deep, far_deep) = (down(near), down(far));
                mesh.quad(
                    [
                        (near, Vec2::new(a, near.y)),
                        (far, Vec2::new(b, far.y)),
                        (far_deep, Vec2::new(b, far_deep.y)),
                        (deep, Vec2::new(a, deep.y)),
                    ],
                    away,
                    STONE,
                );
                // A border of white stone along the causeway past the brink.
                if a > self.brink {
                    let up = Vec3::Y * 0.28;
                    mesh.beam(near + up, far + up, 0.7, 0.75, WHITE_STONE);
                }
            }
        }
    }
}

/// The gate over the start: two towers of stone either side of the track, a
/// lintel from one to the other, and a comb over it.
pub fn gate(track: &Track, terrain: &Terrain, along: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let index = track.index_at(along);
    let here = track.offset_point(index, 0.0);
    let on = track.offset_point(track.index_at(along + 6.0), 0.0) - here;
    let road = track.surface_point(index, 0.0).y;
    let frame = Transform::from_xyz(here.x, road, here.y)
        .with_rotation(Quat::from_rotation_y(on.x.atan2(on.y) + PI));
    let inner = track.wall() + PAST;
    let deep = (road - terrain.height(here)).max(0.0) + BURIED;
    const TALL: f32 = 7.2;
    for side in [-1.0, 1.0] {
        let tower = frame * at(side * (inner + 1.9), -deep, 0.0);
        let half = Vec2::new(1.9, 2.0);
        battered(
            &mut mesh,
            tower,
            half,
            half - Vec2::new(0.0, 0.3),
            deep + TALL,
            STONE,
        );
        for (y, color) in [(2.3, RELIEF), (4.9, RED_RELIEF)] {
            let band = frame * at(side * (inner + 1.9), y, 0.0);
            slab(&mut mesh, band, Vec3::new(3.1, 1.7, 4.0), color);
        }
    }
    let wide = 2.0 * inner + 8.6;
    for (y, tall, more, color) in [
        (TALL + 0.3, 0.6, 0.3, WHITE_STONE),
        (TALL + 1.6, 2.0, 0.0, RED_RELIEF),
        (TALL + 2.9, 0.6, 0.5, WHITE_STONE),
    ] {
        slab(
            &mut mesh,
            frame * at(0.0, y, 0.0),
            Vec3::new(wide + more, tall, 3.6 + more),
            color,
        );
    }
    let mask = frame * at(0.0, TALL + 0.3, 1.9).with_scale(Vec3::splat(0.5));
    mesh.join(jaguar(), mask);
    for way in [0.0, PI] {
        let face = Transform::from_rotation(Quat::from_rotation_y(way));
        for k in 0..6 {
            let x = [-9.6, -6.9, -4.2, 4.2, 6.9, 9.6][k] * wide / 22.6;
            let here = face * at(x, TALL + 1.6, 1.85).with_scale(Vec3::splat(1.05));
            mesh.join(rain(), frame * here);
        }
    }
    comb(
        &mut mesh,
        frame * at(0.0, TALL + 3.2, -0.6),
        0.36 * wide,
        4.2,
    );
    let roof = frame * at(0.0, TALL + 3.2, 0.0);
    overgrown(&mut mesh, roof, Vec2::new(wide / 2.0, 1.9), 2.4, 210);
    mesh
}

/// The ball court along `span`: either side of the track, a bench, a wall
/// aslant and one upright over it, with a ring of stone in the middle.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Court {
    pub span: Span,
}

/// How far from the middle of the track its foot is (m), and its wall as
/// (how far out from there, how high).
pub const COURT: f32 = 12.4;
const BANK: [(f32, f32); 8] = [
    (0.0, -2.0),
    (0.0, 1.3),
    (2.2, 1.35),
    (6.4, 4.6),
    (6.4, 6.2),
    (6.0, 6.25),
    (6.0, 6.7),
    (12.5, 6.7),
];

impl Court {
    pub fn built(&self, track: &Track) -> MeshBuilder {
        let mut mesh = MeshBuilder::default();
        let long = self.span.length(track.lap_length());
        let pieces = (long / 4.0).round() as usize;
        let foot = |s: f32, out: f32, up: f32| {
            let index = track.index_at(self.span.from + s);
            let road = track.surface_point(index, 0.0).y - track.jump_at(index);
            (track.offset_point(index, out).extend(road + up)).xzy()
        };
        for side in [-1.0, 1.0] {
            let on = |k: usize, part: usize| {
                let (out, up) = BANK[part];
                foot(long * k as f32 / pieces as f32, side * (COURT + out), up)
            };
            for k in 0..pieces {
                let toward = (foot(0.0, 0.0, 0.0) - foot(0.0, side, 0.0)).normalize();
                let s = [k, k + 1].map(|k| long * k as f32 / pieces as f32);
                let mut up = 0.0;
                for part in 0..BANK.len() - 1 {
                    let (a, b) = (Vec2::from(BANK[part]), Vec2::from(BANK[part + 1]));
                    let tall = a.distance(b);
                    let color = match part {
                        2 => CREAM,
                        3 => RED_RELIEF,
                        4 | 5 => WHITE_STONE,
                        _ => STONE,
                    };
                    let corners = [
                        (on(k, part), Vec2::new(s[0], up)),
                        (on(k + 1, part), Vec2::new(s[1], up)),
                        (on(k + 1, part + 1), Vec2::new(s[1], up + tall)),
                        (on(k, part + 1), Vec2::new(s[0], up + tall)),
                    ];
                    mesh.quad(corners, toward + 0.8 * Vec3::Y, color);
                    up += tall;
                }
                // Its back, to the forest.
                let (a, b) = (on(k, BANK.len() - 1), on(k + 1, BANK.len() - 1));
                let deep = |p: Vec3| p - Vec3::Y * 10.0 - toward * 1.2;
                let corners = [
                    (a, Vec2::new(s[0], 0.0)),
                    (b, Vec2::new(s[1], 0.0)),
                    (deep(b), Vec2::new(s[1], 10.0)),
                    (deep(a), Vec2::new(s[0], 10.0)),
                ];
                mesh.quad(corners, -toward, STONE);
            }
            // Its ends.
            for (k, way) in [(0, -1.0), (pieces, 1.0)] {
                let ahead = foot(1.0, 0.0, 0.0) - foot(0.0, 0.0, 0.0);
                for (part, (from, _)) in BANK.iter().enumerate().take(BANK.len() - 1) {
                    let (a, b) = (on(k, part), on(k, part + 1));
                    let corners = [
                        a,
                        b,
                        b.with_y(a.y.min(b.y) - 9.0),
                        a.with_y(a.y.min(b.y) - 9.0),
                    ]
                    .map(|p| (p, Vec2::new((p.xz() - a.xz()).length() + from, p.y)));
                    if (b - a).with_y(0.0).length() > 0.3 {
                        mesh.quad(corners, ahead * way, STONE);
                    }
                }
            }
            // Along its foot, carved panels between posts, as the games they
            // tell of; plants on what tops it.
            for k in 0..(long / 6.5) as u32 {
                let s = 6.5 * (k as f32 + 0.5);
                let here = foot(s, side * (COURT - 0.05), 0.75);
                let ahead = foot(s + 1.0, 0.0, 0.0) - foot(s, 0.0, 0.0);
                let turned = Transform::from_translation(here).looking_to(ahead, Vec3::Y);
                slab(&mut mesh, turned, Vec3::new(0.16, 0.8, 3.4), RED_RELIEF);
                let post = turned * at(0.0, -0.1, 3.0);
                slab(&mut mesh, post, Vec3::new(0.3, 1.5, 0.5), WHITE_STONE);
                let random = |n: u32| random01(k * 9 + n + 400 * (side > 0.0) as u32);
                if random(0) < 0.7 {
                    let out = COURT + 6.3 + 1.6 * random(1);
                    let edge = foot(s + 5.0 * random(2), side * out, 6.75);
                    plants::tuft(&mut mesh, edge, 0.7 + 0.8 * random(3), k * 31);
                }
                if random(4) < 0.5 {
                    let edge = foot(s, side * (COURT + 6.2), 6.4);
                    plants::creeper(&mut mesh, edge, 1.4 + 2.0 * random(5), k * 17);
                }
            }
            // The rings, the ball through them once in a lifetime.
            for share in [0.3, 0.62] {
                let middle = foot(long * share, side * (COURT + 5.5), 5.4);
                let out = foot(long * share, side * (COURT + 7.0), 5.4) - middle;
                let ahead = foot(long * share + 1.0, 0.0, 0.0) - foot(long * share, 0.0, 0.0);
                let turned = Transform::from_translation(middle)
                    .looking_to(ahead, Vec3::Y)
                    .with_scale(Vec3::splat(1.0));
                let ring = turned * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2));
                let profile = [
                    (0.45, -0.22),
                    (1.15, -0.22),
                    (1.15, 0.22),
                    (0.45, 0.22),
                    (0.45, -0.22),
                ];
                drum(&mut mesh, ring, &profile, 16, |_| RELIEF);
                mesh.beam(middle + out * 0.6, middle + out, 0.5, 0.5, STONE);
            }
        }
        mesh
    }
}

/// The border of a white causeway along `span`: two courses of stone, a
/// block missing here and there.
pub fn causeway(track: &Track, terrain: &Terrain, span: Span) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let long = span.length(track.lap_length());
    const BLOCK: f32 = 2.1;
    for side in [-1.0, 1.0] {
        for k in 0..(long / BLOCK) as usize {
            let random = |n: u32| random01(k as u32 * 7 + n + 900 * (side > 0.0) as u32);
            if random(0) < 0.07 {
                continue;
            }
            let index = track.index_at(span.from + (k as f32 + 0.5) * BLOCK);
            let ahead = track
                .offset_point(track.index_at(span.from + (k as f32 + 1.5) * BLOCK), 0.0)
                - track.offset_point(index, 0.0);
            let here = track.offset_point(index, side * (track.wall() + 0.95 + 0.12 * random(1)));
            let turn = ahead.x.atan2(ahead.y) + 0.06 * (random(2) - 0.5);
            let tall = 0.75 + 0.2 * random(3);
            let on = Transform::from_xyz(here.x, terrain.height(here) - 0.5, here.y)
                .with_rotation(Quat::from_rotation_y(turn));
            let half = Vec2::new(0.5, BLOCK * 0.48);
            battered(&mut mesh, on, half, half - 0.06, tall + 0.5, WHITE_STONE);
        }
    }
    mesh
}
