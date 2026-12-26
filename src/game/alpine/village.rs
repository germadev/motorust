//! What stands in Puerto Alpino's village and up on its pass: chalets of logs
//! on a foot of plaster, the church with its onion spire, the station, barns
//! in the meadows, the refuge by the lake, a fountain, crosses, signposts,
//! and the cattle.
//!
//! Each is made about its middle, on the ground, its front to +Z.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::kit::*;
use crate::game::shapes::{Paint, ball, curve, surface};
use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

/// How far down their walls go, for the ground to slope under them (m).
const FOOT: f32 = 2.6;

fn turned(at: Vec3, yaw: f32) -> Transform {
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw))
}

/// A window `size` metres wide and high on a wall that looks `yaw`, its frame
/// and its sashes white, and its `shutters`, open.
fn window(mesh: &mut MeshBuilder, at: Vec3, yaw: f32, size: Vec2, shutters: Option<Color>) {
    let on = turned(at, yaw);
    let piece = |mesh: &mut MeshBuilder, x: f32, y: f32, z: f32, size: Vec3, color: Color| {
        slab(mesh, on * Transform::from_xyz(x, y, z), size, color);
    };
    piece(mesh, 0.0, 0.0, 0.02, size.extend(0.08), GLASS);
    let frame = 0.1;
    for side in [-1.0, 1.0] {
        let (x, y) = (0.5 * size.x * side, 0.5 * size.y * side);
        let (tall, wide) = (
            Vec3::new(frame, size.y, 0.16),
            Vec3::new(size.x, frame, 0.16),
        );
        piece(mesh, x, 0.0, 0.04, tall, WHITE);
        piece(mesh, 0.0, y, 0.04, wide, WHITE);
        if let Some(color) = shutters {
            let leaf = Vec3::new(0.46 * size.x, size.y + 0.1, 0.07);
            piece(mesh, side * 0.76 * size.x, 0.0, 0.06, leaf, color);
        }
    }
    piece(mesh, 0.0, 0.0, 0.06, Vec3::new(0.06, size.y, 0.08), WHITE);
    if size.x > 1.0 {
        piece(
            mesh,
            0.0,
            0.1 * size.y,
            0.06,
            Vec3::new(size.x, 0.06, 0.08),
            WHITE,
        );
    }
}

/// A box of geraniums `long` metres long at `at`.
fn flowers(mesh: &mut MeshBuilder, at: Vec3, long: f32, seed: u32) {
    slab(mesh, turned(at, 0.0), Vec3::new(long, 0.22, 0.26), TIMBER);
    let bunches = (long / 0.52) as u32;
    for k in 0..bunches {
        let random = |n: u32| random01(seed * 71 + k * 5 + n);
        let x = (k as f32 + 0.5) / bunches as f32 - 0.5;
        let size = Vec3::new(0.32, 0.18 + 0.08 * random(1), 0.24);
        let middle = at + Vec3::new(x * long, 0.2, 0.05 * random(2));
        ball(
            mesh,
            middle,
            size,
            6,
            if random(3) < 0.72 { RED } else { LEAF },
        );
    }
}

/// The triangle of a gable: from `low` up to a ridge `rise` higher over its
/// middle, `half` metres each way, at `z`, facing `out` along Z.
fn gable(mesh: &mut MeshBuilder, half: f32, low: f32, rise: f32, z: f32, out: f32, color: Color) {
    let on = [(-half, low), (half, low), (0.0, low + rise)];
    let on = on.map(|(x, y)| (Vec3::new(x, y, z), Vec2::new(x, y)));
    mesh.triangle(on, Vec3::Z * out, color);
}

/// A roof of two sides, its ridge along Z at `top`, its eaves `half` metres
/// out and `down` lower, from `back` to `front`.
fn roof(
    mesh: &mut MeshBuilder,
    (half, top, down): (f32, f32, f32),
    (back, front): (f32, f32),
    color: Color,
) {
    const THICK: f32 = 0.24;
    let slope = Vec2::new(half, down).length();
    for side in [-1.0, 1.0] {
        let edge = |z: f32, up: f32| Vec3::new(side * half, top - down + up, z);
        let ridge = |z: f32, up: f32| Vec3::new(0.0, top + up, z);
        let out = Vec3::new(side * down, half, 0.0).normalize();
        let long = front - back;
        mesh.quad(
            [
                (edge(back, THICK), Vec2::ZERO),
                (edge(front, THICK), Vec2::new(long, 0.0)),
                (ridge(front, THICK), Vec2::new(long, slope)),
                (ridge(back, THICK), Vec2::new(0.0, slope)),
            ],
            out,
            color,
        );
        flat(
            mesh,
            [
                edge(back, 0.0),
                edge(front, 0.0),
                ridge(front, 0.0),
                ridge(back, 0.0),
            ],
            -out,
            TIMBER,
        );
        for (z, facing) in [(back, -Vec3::Z), (front, Vec3::Z)] {
            flat(
                mesh,
                [edge(z, 0.0), ridge(z, 0.0), ridge(z, THICK), edge(z, THICK)],
                facing,
                TIMBER,
            );
        }
        flat(
            mesh,
            [
                edge(back, 0.0),
                edge(front, 0.0),
                edge(front, THICK),
                edge(back, THICK),
            ],
            Vec3::X * side,
            TIMBER,
        );
    }
}

/// A chimney of stone up to `top`, under a little roof.
fn chimney(mesh: &mut MeshBuilder, at: Vec3, top: f32) {
    boxed(
        mesh,
        at - Vec3::new(0.45, 0.0, 0.45),
        Vec3::new(at.x + 0.45, top, at.z + 0.45),
        PALE_STONE,
    );
    slab(
        mesh,
        turned(Vec3::new(at.x, top + 0.35, at.z), 0.0),
        Vec3::new(1.25, 0.12, 1.25),
        SHINGLES[2],
    );
    for (x, z) in [(-0.35, -0.35), (0.35, -0.35), (0.35, 0.35), (-0.35, 0.35)] {
        let foot = Vec3::new(at.x + x, top, at.z + z);
        bar(mesh, foot, foot + 0.32 * Vec3::Y, 0.12, TIMBER);
    }
}

/// A balcony along a front at `z`, `half` metres each way, its floor at
/// `floor`, with its flowers.
fn balcony(mesh: &mut MeshBuilder, half: f32, floor: f32, z: f32, seed: u32) {
    const DEEP: f32 = 1.25;
    boxed(
        mesh,
        Vec3::new(-half, floor - 0.16, z),
        Vec3::new(half, floor, z + DEEP),
        TIMBER,
    );
    let posts = (2.0 * half / 0.42) as usize;
    for k in 0..=posts {
        let x = -half + 2.0 * half * k as f32 / posts as f32;
        // (Boards, cut out between.)
        let low = Vec3::new(x - 0.13, floor, z + DEEP - 0.06);
        boxed(mesh, low, low + Vec3::new(0.26, 0.92, 0.05), TIMBER);
    }
    for side in [-1.0, 1.0] {
        let end = Vec3::new(side * half, floor + 0.5, z + 0.5 * DEEP);
        slab(mesh, turned(end, 0.0), Vec3::new(0.06, 0.9, DEEP), TIMBER);
        // What holds it up, from the wall.
        let foot = Vec3::new(side * 0.8 * half, floor - 1.2, z);
        bar(
            mesh,
            foot,
            foot + Vec3::new(0.0, 1.1, 0.9 * DEEP),
            0.18,
            TIMBER,
        );
    }
    let rail = Vec3::new(0.0, floor + 0.98, z + DEEP - 0.03);
    slab(
        mesh,
        turned(rail, 0.0),
        Vec3::new(2.0 * half, 0.1, 0.2),
        TIMBER,
    );
    flowers(mesh, rail + Vec3::new(0.0, -0.1, 0.24), 1.9 * half, seed);
}

/// A chalet `wide` metres by `deep`, of a plastered ground floor and one or
/// two of logs, under one broad roof, no two alike (`seed`).
pub fn chalet(wide: f32, deep: f32, floors: u32, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let random = |n: u32| random01(seed * 13 + n);
    let wood = WOODS[(random(1) * 3.99) as usize];
    let shingle = SHINGLES[(random(2) * 2.99) as usize];
    let shutters = [RED, GREEN, GREEN, BLUE][(random(3) * 3.99) as usize];
    let plaster = if random(4) < 0.6 { PLASTER } else { CREAM };
    let (half, z) = (wide / 2.0, deep / 2.0);
    const GROUND: f32 = 2.8;
    let eaves = GROUND + 2.55 * floors as f32;
    let rise = 0.44 * half;
    boxed(
        &mut mesh,
        Vec3::new(-half, -FOOT, -z),
        Vec3::new(half, 0.5, z),
        STONE,
    );
    let (low, high) = (
        Vec3::new(-half + 0.06, 0.4, -z + 0.06),
        Vec3::new(half - 0.06, GROUND, z - 0.06),
    );
    boxed(&mut mesh, low, high, plaster);
    let (low, high) = (
        Vec3::new(-half - 0.12, GROUND, -z - 0.12),
        Vec3::new(half + 0.12, eaves, z + 0.12),
    );
    boxed(&mut mesh, low, high, wood);
    for side in [-1.0, 1.0] {
        gable(
            &mut mesh,
            half + 0.12,
            eaves,
            rise,
            side * (z + 0.12),
            side,
            wood,
        );
    }
    // Its roof reaches far out over its walls and its balconies.
    let over = 1.5;
    let share = (half + over) / (half + 0.12);
    roof(
        &mut mesh,
        (half + over, eaves + rise, rise * share),
        (-z - 1.1, z + 2.1),
        shingle,
    );
    // The beams under it that show at the front.
    for x in [-half, 0.0, half] {
        let y = eaves + rise * (1.0 - x.abs() / (half + 0.12)) - 0.22;
        bar(
            &mut mesh,
            Vec3::new(x, y, z - 0.4),
            Vec3::new(x, y, z + 1.9),
            0.26,
            TIMBER,
        );
    }
    chimney(
        &mut mesh,
        Vec3::new(0.45 * half, eaves, -0.35 * z),
        eaves + rise + 1.0,
    );
    // The ground floor's door and windows.
    let door = if random(5) < 0.5 { -0.5 } else { 0.5 } * half;
    slab(
        &mut mesh,
        turned(Vec3::new(door, 1.15, z), 0.0),
        Vec3::new(1.15, 2.2, 0.14),
        wood,
    );
    slab(
        &mut mesh,
        turned(Vec3::new(door, 0.04, z + 0.6), 0.0),
        Vec3::new(1.9, 0.3, 1.2),
        PALE_STONE,
    );
    window(
        &mut mesh,
        Vec3::new(-door, 1.6, z - 0.05),
        0.0,
        Vec2::new(1.15, 1.15),
        Some(shutters),
    );
    window(
        &mut mesh,
        Vec3::new(0.1 * door, 1.6, z - 0.05),
        0.0,
        Vec2::new(0.8, 1.0),
        None,
    );
    for floor in 0..floors {
        let foot = GROUND + 2.55 * floor as f32;
        let across = if wide > 11.0 { 4 } else { 3 };
        for k in 0..across {
            let x = ((k as f32 + 0.5) / across as f32 - 0.5) * 1.7 * half;
            for (z, yaw) in [(z + 0.12, 0.0), (-z - 0.12, PI)] {
                window(
                    &mut mesh,
                    Vec3::new(x, foot + 1.35, z),
                    yaw,
                    Vec2::new(0.95, 1.25),
                    Some(shutters),
                );
            }
        }
        for side in [-1.0, 1.0] {
            for x in [-0.5, 0.5] {
                let at = Vec3::new(side * (half + 0.12), foot + 1.35, x * z);
                window(
                    &mut mesh,
                    at,
                    side * PI / 2.0,
                    Vec2::new(0.9, 1.15),
                    Some(shutters),
                );
            }
        }
        balcony(&mut mesh, half - 0.2, foot + 0.1, z + 0.12, seed + floor);
    }
    // Under the ridge, one window more.
    let at = Vec3::new(0.0, eaves + 0.34 * rise, z + 0.12);
    window(&mut mesh, at, 0.0, Vec2::new(0.8, 0.9), None);
    // Its winter's wood, against a side wall.
    let side = if random(6) < 0.5 { -1.0 } else { 1.0 };
    let long = 0.7 * deep;
    let stack = Vec3::new(side * (half + 0.35), 0.75, -0.1 * z);
    slab(
        &mut mesh,
        turned(stack, 0.0),
        Vec3::new(0.7, 1.5, long),
        WOODS[2],
    );
    mesh
}

/// A barn of logs dark with the sun, on feet of stone, its hay showing.
pub fn barn() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let (half, z, eaves) = (3.4, 4.0, 3.4);
    for (x, at) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let foot = Vec3::new(x * (half - 0.4), 0.0, at * (z - 0.4));
        boxed(
            &mut mesh,
            foot - Vec3::new(0.4, 1.8, 0.4),
            foot + Vec3::new(0.4, 0.55, 0.4),
            STONE,
        );
        slab(
            &mut mesh,
            turned(foot + 0.6 * Vec3::Y, 0.0),
            Vec3::new(1.2, 0.14, 1.2),
            PALE_STONE,
        );
    }
    boxed(
        &mut mesh,
        Vec3::new(-half, 0.66, -z),
        Vec3::new(half, eaves, z),
        WOODS[3],
    );
    for side in [-1.0, 1.0] {
        gable(&mut mesh, half, eaves, 1.7, side * z, side, WOODS[3]);
    }
    roof(
        &mut mesh,
        (half + 0.8, eaves + 1.7, 1.7 * (half + 0.8) / half),
        (-z - 0.7, z + 0.9),
        SHINGLES[0],
    );
    slab(
        &mut mesh,
        turned(Vec3::new(0.0, 2.0, z), 0.0),
        Vec3::new(2.0, 2.2, 0.1),
        DARK,
    );
    ball(
        &mut mesh,
        Vec3::new(0.0, 1.35, z + 0.1),
        Vec3::new(0.95, 0.65, 0.4),
        10,
        HAY,
    );
    for k in 0..4 {
        let at = Vec3::new(1.7, 0.9 + 0.6 * k as f32, z + 0.3);
        bar(
            &mut mesh,
            at - 0.4 * Vec3::X,
            at + 0.4 * Vec3::X,
            0.09,
            TIMBER,
        );
    }
    for x in [1.3, 2.1] {
        bar(
            &mut mesh,
            Vec3::new(x, -0.4, z + 0.5),
            Vec3::new(x, 3.2, z + 0.15),
            0.1,
            TIMBER,
        );
    }
    mesh
}

/// The church: a nave under a steep roof, its choir round, and before it the
/// tower, whose spire swells into an onion, 37 m up.
pub fn church() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let (half, back, front, eaves, rise) = (4.8, -12.0, 8.0, 7.4, 6.2);
    boxed(
        &mut mesh,
        Vec3::new(-half - 0.2, -FOOT, back - 0.2),
        Vec3::new(half + 0.2, 0.9, front + 0.2),
        STONE,
    );
    boxed(
        &mut mesh,
        Vec3::new(-half, 0.8, back),
        Vec3::new(half, eaves, front),
        PLASTER,
    );
    for (z, out) in [(back, -1.0), (front, 1.0)] {
        gable(&mut mesh, half, eaves, rise, z, out, PLASTER);
    }
    roof(
        &mut mesh,
        (half + 0.6, eaves + rise, rise * (half + 0.6) / half),
        (back - 0.4, front + 0.4),
        SHINGLES[0],
    );
    // Its choir, half round.
    let choir = Transform::from_xyz(0.0, 0.0, back);
    drum(
        &mut mesh,
        choir,
        &[(3.9, -FOOT), (3.9, 0.9), (3.7, 0.9), (3.7, 6.2)],
        20,
        |k| match k {
            0 | 1 => STONE,
            _ => PLASTER,
        },
    );
    drum(&mut mesh, choir, &[(4.2, 6.1), (0.0, 9.8)], 20, |_| {
        SHINGLES[0]
    });
    // Tall windows, arched, down either side.
    for side in [-1.0, 1.0] {
        for k in 0..4 {
            let z = back + 3.4 + 4.2 * k as f32;
            let yaw = side * PI / 2.0;
            let on = turned(Vec3::new(side * half, 4.2, z), yaw);
            slab(&mut mesh, on, Vec3::new(1.3, 3.4, 0.12), GLASS);
            for edge in [-1.0, 1.0] {
                let jamb = on * Transform::from_xyz(0.75 * edge, 0.0, 0.03);
                slab(&mut mesh, jamb, Vec3::new(0.24, 3.4, 0.2), PALE_STONE);
            }
            let sill = on * Transform::from_xyz(0.0, -1.75, 0.08);
            slab(&mut mesh, sill, Vec3::new(1.9, 0.2, 0.34), PALE_STONE);
            arch(&mut mesh, on * Transform::from_xyz(0.0, 1.7, 0.0), 0.65);
        }
    }
    tower(&mut mesh, Vec3::new(0.0, 0.0, front + 2.2));
    // The churchyard's wall, open at the front.
    let (wide, deep, ahead) = (13.0, 18.0, 15.5);
    for (low, high) in [
        (Vec2::new(-wide, -deep), Vec2::new(wide, -deep + 0.6)),
        (Vec2::new(-wide, -deep), Vec2::new(-wide + 0.6, ahead)),
        (Vec2::new(wide - 0.6, -deep), Vec2::new(wide, ahead)),
        (Vec2::new(-wide, ahead - 0.6), Vec2::new(-2.4, ahead)),
        (Vec2::new(2.4, ahead - 0.6), Vec2::new(wide, ahead)),
    ] {
        boxed(
            &mut mesh,
            Vec3::new(low.x, -FOOT, low.y),
            Vec3::new(high.x, 1.0, high.y),
            STONE,
        );
    }
    mesh
}

/// The half round top of a window `half` metres each way, where `at` says.
fn arch(mesh: &mut MeshBuilder, at: Transform, half: f32) {
    let on = |turn: f32, out: f32, z: f32| {
        at.transform_point(Vec3::new(turn.cos() * out, turn.sin() * out, z))
    };
    for k in 0..8 {
        let (a, b) = (PI * k as f32 / 8.0, PI * (k + 1) as f32 / 8.0);
        let out = at.rotation * Vec3::Z;
        let pane = [on(a, 0.0, 0.06), on(a, half, 0.06), on(b, half, 0.06)];
        mesh.triangle(pane.map(|p| (p, Vec2::ZERO)), out, GLASS);
        let ring = [
            on(a, half, 0.13),
            on(a, half + 0.22, 0.13),
            on(b, half + 0.22, 0.13),
            on(b, half, 0.13),
        ];
        mesh.quad(ring.map(|p| (p, p.xy())), out, PALE_STONE);
    }
}

fn tower(mesh: &mut MeshBuilder, foot: Vec3) {
    const HALF: f32 = 2.7;
    const TALL: f32 = 20.5;
    let at = |x: f32, y: f32, z: f32| foot + Vec3::new(x, y, z);
    boxed(
        mesh,
        at(-HALF - 0.25, -FOOT, -HALF - 0.25),
        at(HALF + 0.25, 1.6, HALF + 0.25),
        STONE,
    );
    boxed(mesh, at(-HALF, 1.5, -HALF), at(HALF, TALL, HALF), PLASTER);
    // Dressed stones up its corners, and a string at each floor.
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        for k in 0..20 {
            let long = if k % 2 == 0 { 0.42 } else { 0.28 };
            let middle = at(x * (HALF - 0.3), 2.0 + 0.95 * k as f32, z * (HALF - 0.3));
            slab(
                mesh,
                turned(middle, 0.0),
                Vec3::new(0.7 + long, 0.5, 0.7 + long),
                PALE_STONE,
            );
        }
    }
    for y in [8.0, 14.6, TALL] {
        let size = Vec3::new(2.0 * HALF + 0.5, 0.35, 2.0 * HALF + 0.5);
        slab(mesh, turned(at(0.0, y, 0.0), 0.0), size, PALE_STONE);
    }
    slab(
        mesh,
        turned(at(0.0, 1.5, HALF), 0.0),
        Vec3::new(1.9, 3.0, 0.3),
        WOODS[1],
    );
    arch(mesh, turned(at(0.0, 3.0, HALF + 0.1), 0.0), 0.95);
    for k in 0..4 {
        let yaw = k as f32 * PI / 2.0;
        let on = Transform::from_translation(foot)
            * Transform::from_rotation(Quat::from_rotation_y(yaw));
        // The clock, its hour and its minutes.
        let clock = on * Transform::from_xyz(0.0, 12.4, HALF);
        let dial = clock * Transform::from_rotation(Quat::from_rotation_x(PI / 2.0));
        drum(
            mesh,
            dial,
            &[(1.45, 0.0), (1.45, 0.14), (1.2, 0.14), (0.0, 0.14)],
            24,
            |k| match k {
                0 | 1 => GOLD,
                _ => WHITE,
            },
        );
        for (turn, long) in [(0.9_f32, 0.7), (-0.6, 1.05)] {
            let tip = clock.transform_point(Vec3::new(turn.sin() * long, turn.cos() * long, 0.2));
            bar(mesh, clock.transform_point(0.2 * Vec3::Z), tip, 0.1, DARK);
        }
        // The belfry's openings, louvred.
        for x in [-0.95, 0.95] {
            let opening = on * Transform::from_xyz(x, 17.2, HALF);
            slab(mesh, opening, Vec3::new(1.1, 3.0, 0.1), DARK);
            arch(mesh, opening * Transform::from_xyz(0.0, 1.5, 0.0), 0.55);
            for k in 0..7 {
                let slat = Transform::from_xyz(0.0, -1.3 + 0.42 * k as f32, 0.12)
                    .with_rotation(Quat::from_rotation_x(0.6));
                slab(mesh, opening * slat, Vec3::new(1.1, 0.05, 0.36), TIMBER);
            }
        }
        window(
            mesh,
            on.transform_point(Vec3::new(0.0, 6.0, HALF)),
            yaw,
            Vec2::new(0.6, 1.4),
            None,
        );
    }
    // The spire: out over the tower, in, out again into its onion, and up.
    let top = Transform::from_translation(at(0.0, TALL + 0.1, 0.0));
    let spire = [
        (3.75, 0.0),
        (2.9, 1.5),
        (1.75, 2.6),
        (1.45, 3.5),
        (2.35, 5.0),
        (2.3, 6.4),
        (1.2, 8.4),
        (0.42, 10.6),
        (0.12, 13.2),
    ];
    lathe(mesh, top, &spire, (16, 40), |_| COPPER);
    let tip = at(0.0, TALL + 13.2, 0.0);
    ball(mesh, tip + 0.25 * Vec3::Y, Vec3::splat(0.36), 12, GOLD);
    bar(mesh, tip, tip + 2.5 * Vec3::Y, 0.14, GOLD);
    bar(
        mesh,
        tip + Vec3::new(-0.65, 1.8, 0.0),
        tip + Vec3::new(0.65, 1.8, 0.0),
        0.14,
        GOLD,
    );
}

/// The station: a long house of stone and logs, a canopy over its platform
/// along the front, a clock and its lamps.
pub fn station() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let (half, z, eaves) = (10.0, 3.6, 5.8);
    boxed(
        &mut mesh,
        Vec3::new(-half, -FOOT, -z),
        Vec3::new(half, 3.0, z),
        PALE_STONE,
    );
    boxed(
        &mut mesh,
        Vec3::new(-half - 0.1, 3.0, -z - 0.1),
        Vec3::new(half + 0.1, eaves, z + 0.1),
        WOODS[0],
    );
    // Its roof runs along it: made across, and turned.
    let mut top = MeshBuilder::default();
    let across = z + 1.3;
    roof(
        &mut top,
        (across, eaves + 2.2, 2.2 * across / z),
        (-half - 1.0, half + 1.0),
        SHINGLES[1],
    );
    for side in [-1.0, 1.0] {
        gable(
            &mut top,
            z + 0.1,
            eaves,
            2.2,
            side * (half + 0.1),
            side,
            WOODS[0],
        );
    }
    join(
        &mut mesh,
        top,
        Transform::from_rotation(Quat::from_rotation_y(PI / 2.0)),
    );
    for k in 0..7 {
        let x = (k as f32 - 3.0) * 2.75;
        for (z, yaw) in [(z, 0.0), (-z, PI)] {
            if k % 3 == 1 {
                slab(
                    &mut mesh,
                    turned(Vec3::new(x, 1.3, z), yaw),
                    Vec3::new(1.5, 2.6, 0.16),
                    GREEN,
                );
            } else {
                window(
                    &mut mesh,
                    Vec3::new(x, 1.7, z),
                    yaw,
                    Vec2::new(1.2, 1.5),
                    None,
                );
            }
            let up = Vec3::new(x, 4.4, z + 0.1 * z.signum());
            window(&mut mesh, up, yaw, Vec2::new(0.9, 1.1), Some(GREEN));
        }
    }
    // The canopy over the platform.
    let out = z + 3.6;
    let roof = Transform::from_xyz(0.0, 3.25, z + 1.8).with_rotation(Quat::from_rotation_x(0.1));
    slab(
        &mut mesh,
        roof,
        Vec3::new(2.0 * half + 1.0, 0.16, 3.9),
        SHINGLES[2],
    );
    for k in 0..6 {
        let x = (k as f32 / 5.0 - 0.5) * 1.9 * half;
        let foot = Vec3::new(x, 0.2, out - 0.3);
        bar(&mut mesh, foot, foot + 2.7 * Vec3::Y, 0.18, GREEN);
        for side in [-0.8, 0.8] {
            let arm = foot + Vec3::new(side, 2.7, 0.0);
            bar(&mut mesh, foot + 1.9 * Vec3::Y, arm, 0.11, GREEN);
        }
    }
    let clock =
        Transform::from_xyz(0.0, 2.6, out - 0.1).with_rotation(Quat::from_rotation_x(PI / 2.0));
    drum(
        &mut mesh,
        clock,
        &[(0.0, -0.1), (0.55, -0.1), (0.55, 0.1), (0.0, 0.1)],
        18,
        |k| match k {
            1 => DARK,
            _ => WHITE,
        },
    );
    // The platform itself.
    let (low, high) = (
        Vec3::new(-30.0, -FOOT, z + 0.4),
        Vec3::new(30.0, 0.35, out + 0.4),
    );
    boxed(&mut mesh, low, high, CONCRETE);
    for k in 0..5 {
        let x = [-26.0, -18.0, 15.0, 22.0, 28.0][k];
        let foot = Vec3::new(x, 0.35, z + 1.0);
        bar(&mut mesh, foot, foot + 3.6 * Vec3::Y, 0.12, GREEN);
        ball(
            &mut mesh,
            foot + 3.8 * Vec3::Y,
            Vec3::splat(0.26),
            10,
            WHITE,
        );
        let bench = Vec3::new(x + 2.0, 0.8, z + 1.0);
        slab(&mut mesh, turned(bench, 0.0), Vec3::new(1.8, 0.1, 0.5), RED);
        slab(
            &mut mesh,
            turned(bench - 0.25 * Vec3::Y, 0.0),
            Vec3::new(1.4, 0.45, 0.12),
            DARK,
        );
    }
    mesh
}

/// Adds what is in `other` to `mesh`, where `at` puts it.
fn join(mesh: &mut MeshBuilder, other: MeshBuilder, at: Transform) {
    mesh.join(other, at);
}

/// The refuge on the pass: a house of stone with chevrons on its shutters, a
/// terrace towards the lake, and its flag.
pub fn refuge() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let (half, z, eaves, rise) = (6.5, 4.6, 6.2, 3.4);
    boxed(
        &mut mesh,
        Vec3::new(-half, -FOOT, -z),
        Vec3::new(half, eaves, z),
        STONE,
    );
    for side in [-1.0, 1.0] {
        gable(&mut mesh, half, eaves, rise, side * z, side, WOODS[1]);
    }
    roof(
        &mut mesh,
        (half + 0.8, eaves + rise, rise * (half + 0.8) / half),
        (-z - 0.8, z + 1.2),
        SHINGLES[2],
    );
    chimney(&mut mesh, Vec3::new(-2.6, eaves, -1.0), eaves + rise + 0.8);
    for y in [1.7, 4.5] {
        for k in 0..4 {
            let x = (k as f32 - 1.5) * 3.0;
            if y < 2.0 && k == 2 {
                slab(
                    &mut mesh,
                    turned(Vec3::new(x, 1.2, z), 0.0),
                    Vec3::new(1.3, 2.4, 0.2),
                    RED,
                );
                continue;
            }
            for (z, yaw) in [(z, 0.0), (-z, PI)] {
                window(
                    &mut mesh,
                    Vec3::new(x, y, z),
                    yaw,
                    Vec2::new(1.0, 1.25),
                    Some(WHITE),
                );
                let on = turned(Vec3::new(x, y, z), yaw);
                for (side, up) in [(-1.0, -0.35), (-1.0, 0.3), (1.0, -0.35), (1.0, 0.3)] {
                    let band = Transform::from_xyz(side * 0.76, up, 0.1)
                        .with_rotation(Quat::from_rotation_z(-0.6 * side));
                    slab(&mut mesh, on * band, Vec3::new(0.5, 0.22, 0.04), RED);
                }
            }
        }
    }
    let (low, high) = (Vec3::new(-half, -FOOT, z), Vec3::new(half, 0.1, z + 5.0));
    boxed(&mut mesh, low, high, STONE);
    for x in [-4.4, -1.4, 4.4] {
        let table = Vec3::new(x, 0.85, z + 2.9);
        slab(
            &mut mesh,
            turned(table, 0.0),
            Vec3::new(2.0, 0.08, 0.8),
            WOODS[2],
        );
        for side in [-0.75, 0.75] {
            let bench = table + Vec3::new(0.0, -0.32, side);
            slab(
                &mut mesh,
                turned(bench, 0.0),
                Vec3::new(2.0, 0.07, 0.3),
                WOODS[2],
            );
            let leg = table + Vec3::new(0.9 * side, -0.4, 0.0);
            slab(
                &mut mesh,
                turned(leg, 0.0),
                Vec3::new(0.1, 0.75, 1.4),
                TIMBER,
            );
        }
    }
    // Its flag, blowing.
    let foot = Vec3::new(half + 2.0, -1.0, z);
    bar(&mut mesh, foot, foot + 10.0 * Vec3::Y, 0.12, WHITE);
    for (low, color) in [(0.0, YELLOW), (0.5, RED)] {
        let on = |u: f32, v: f32| {
            let wave = 0.22 * (5.0 * u).sin() * u;
            foot + Vec3::new(0.06 + 2.5 * u, 8.0 + 0.8 * low * 2.0 + 0.8 * v, wave)
        };
        for back in [false, true] {
            // (Seen from both sides.)
            surface(
                &mut mesh,
                (10, 1),
                |u, v| on(if back { 1.0 - u } else { u }, v),
                |_, _| Paint::from(color),
            );
        }
    }
    mesh
}

/// A fountain of stone: its trough, its post and its flowers.
pub fn fountain() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    boxed(
        &mut mesh,
        Vec3::new(-2.4, -1.0, -0.9),
        Vec3::new(2.4, 0.9, 0.9),
        PALE_STONE,
    );
    boxed(
        &mut mesh,
        Vec3::new(-2.15, 0.89, -0.65),
        Vec3::new(2.15, 0.92, 0.65),
        GLASS,
    );
    boxed(
        &mut mesh,
        Vec3::new(-0.35, 0.0, -1.5),
        Vec3::new(0.35, 2.7, -0.85),
        PALE_STONE,
    );
    ball(
        &mut mesh,
        Vec3::new(0.0, 2.95, -1.17),
        Vec3::splat(0.36),
        12,
        PALE_STONE,
    );
    bar(
        &mut mesh,
        Vec3::new(0.0, 1.7, -0.9),
        Vec3::new(0.0, 1.6, -0.2),
        0.12,
        DARK,
    );
    flowers(&mut mesh, Vec3::new(-1.5, 1.05, 1.0), 1.5, 3);
    flowers(&mut mesh, Vec3::new(1.5, 1.05, 1.0), 1.5, 4);
    mesh
}

/// A cross by the wayside, under its little roof.
pub fn cross() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    boxed(
        &mut mesh,
        Vec3::new(-0.8, -1.2, -0.8),
        Vec3::new(0.8, 0.5, 0.8),
        STONE,
    );
    bar(&mut mesh, Vec3::ZERO, 4.4 * Vec3::Y, 0.24, TIMBER);
    bar(
        &mut mesh,
        Vec3::new(-0.95, 3.3, 0.0),
        Vec3::new(0.95, 3.3, 0.0),
        0.22,
        TIMBER,
    );
    for side in [-1.0, 1.0] {
        let roof = Transform::from_xyz(side * 0.62, 4.35, 0.0)
            .with_rotation(Quat::from_rotation_z(-0.75 * side));
        slab(&mut mesh, roof, Vec3::new(1.75, 0.08, 0.7), SHINGLES[0]);
    }
    mesh
}

/// A walkers' signpost, its yellow arms pointing about.
pub fn signpost() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    bar(&mut mesh, -0.6 * Vec3::Y, 3.1 * Vec3::Y, 0.12, STEEL);
    for (k, yaw) in [0.3_f32, 2.7, -0.9].into_iter().enumerate() {
        let y = 2.85 - 0.34 * k as f32;
        let on = turned(Vec3::Y * y, yaw);
        slab(
            &mut mesh,
            on * Transform::from_xyz(0.7, 0.0, 0.0),
            Vec3::new(1.3, 0.26, 0.05),
            YELLOW,
        );
        let tip =
            on * Transform::from_xyz(1.35, 0.0, 0.0).with_rotation(Quat::from_rotation_z(PI / 4.0));
        slab(&mut mesh, tip, Vec3::new(0.18, 0.18, 0.05), YELLOW);
    }
    mesh
}

/// A pole by the road that shows where it is under the snow, in bands.
pub fn snow_pole() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    for k in 0..6 {
        let (low, high) = (0.55 * k as f32 - 0.5, 0.55 * (k + 1) as f32 - 0.5);
        let color = if k % 2 == 0 { DARK } else { YELLOW };
        drum(
            &mut mesh,
            Transform::default(),
            &[(0.07, low), (0.07, high)],
            7,
            |_| color,
        );
    }
    mesh
}

/// A cow 2.4 m long, her head to +Z: `grazing`, or looking up; of the
/// colour of `hide`.
pub fn cow(grazing: bool, hide: Color, seed: u32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let patches = 17.0 * random01(seed + 5);
    // Her body, from rump to breast: how far along, how wide half of it is,
    // and between how low and how high it goes.
    let rings = [
        (-1.1, 0.08, 1.0, 1.24),
        (-1.04, 0.28, 0.74, 1.45),
        (-0.8, 0.39, 0.6, 1.5),
        (-0.3, 0.48, 0.46, 1.46),
        (0.2, 0.47, 0.46, 1.43),
        (0.6, 0.39, 0.52, 1.48),
        (0.84, 0.29, 0.62, 1.46),
        (0.98, 0.1, 0.86, 1.28),
    ];
    let ring = |v: f32| {
        let at = v.clamp(0.0, 1.0) * (rings.len() - 1) as f32;
        let k = (at as usize).min(rings.len() - 2);
        let (a, b, t) = (rings[k], rings[k + 1], at - k as f32);
        let t = t * t * (3.0 - 2.0 * t) * 0.4 + t * 0.6;
        [
            a.0.lerp(b.0, t),
            a.1.lerp(b.1, t),
            a.2.lerp(b.2, t),
            a.3.lerp(b.3, t),
        ]
    };
    surface(
        &mut mesh,
        (14, 14),
        |u, v| {
            let [z, wide, low, high] = ring(v);
            let (sin, cos) = (TAU * u).sin_cos();
            // (Boxier than round.)
            let boxy = |x: f32| x.signum() * x.abs().powf(0.75);
            let y = (low + high) / 2.0 + boxy(sin) * (high - low) / 2.0;
            Vec3::new(-boxy(cos) * wide, y, z)
        },
        |u, v| Paint::new(hide, Vec2::new(u * 2.4 + patches, v * 2.2)),
    );
    // Her neck and her head.
    let neck = if grazing {
        [
            Vec3::new(0.0, 1.16, 0.75),
            Vec3::new(0.0, 0.92, 1.2),
            Vec3::new(0.0, 0.52, 1.42),
        ]
    } else {
        [
            Vec3::new(0.0, 1.16, 0.75),
            Vec3::new(0.0, 1.42, 1.12),
            Vec3::new(0.0, 1.62, 1.34),
        ]
    };
    let line = curve(&neck, 6);
    let skin = |along: f32| Paint::new(hide, Vec2::new(patches + 3.0, along + 9.0));
    crate::game::shapes::rope(&mut mesh, &line, 9, |along| 0.36 - 0.17 * along, skin);
    let (at, down) = (neck[2], if grazing { 1.25 } else { 0.45 });
    let head = Transform::from_translation(at).with_rotation(Quat::from_rotation_x(down));
    let on = |x: f32, y: f32, z: f32| head.transform_point(Vec3::new(x, y, z));
    let face = [
        on(0.0, 0.04, -0.12),
        on(0.0, 0.02, 0.16),
        on(0.0, -0.02, 0.46),
    ];
    crate::game::shapes::rope(
        &mut mesh,
        &curve(&face, 5),
        9,
        |along| 0.215 - 0.08 * along,
        skin,
    );
    ball(
        &mut mesh,
        on(0.0, -0.02, 0.48),
        Vec3::splat(0.125),
        8,
        Color::srgba(0.5, 0.36, 0.3, 0.2),
    );
    for side in [-1.0, 1.0] {
        let ear = [on(0.14 * side, 0.1, -0.02), on(0.38 * side, 0.08, -0.04)];
        crate::game::shapes::rope(&mut mesh, &ear, 5, |along| 0.08 - 0.05 * along, skin);
        let horn = [
            on(0.1 * side, 0.17, 0.0),
            on(0.24 * side, 0.24, 0.02),
            on(0.27 * side, 0.38, 0.06),
        ];
        crate::game::shapes::tube(&mut mesh, &curve(&horn, 4), 0.04, 0.012, CREAM);
        ball(
            &mut mesh,
            on(0.15 * side, 0.08, 0.15),
            Vec3::splat(0.035),
            6,
            DARK,
        );
        // Her legs, a step apart.
        for (z, step) in [(0.66, 0.1), (-0.78, -0.08)] {
            let (x, foot) = (0.24 * side, z + step * side);
            let leg = [
                Vec3::new(x, 0.86, z),
                Vec3::new(x, 0.44, z + 0.3 * step),
                Vec3::new(x, 0.0, foot),
            ];
            crate::game::shapes::rope(
                &mut mesh,
                &curve(&leg, 5),
                7,
                |along| 0.13 - 0.07 * (2.0 * along).min(1.0) + 0.02 * along,
                |along| match along > 0.9 {
                    true => Paint::from(DARK),
                    false => skin(along),
                },
            );
        }
    }
    ball(
        &mut mesh,
        Vec3::new(0.0, 0.58, -0.62),
        Vec3::new(0.2, 0.17, 0.22),
        8,
        Color::srgba(0.72, 0.52, 0.45, 0.2),
    );
    let tail = [
        Vec3::new(0.0, 1.36, -1.08),
        Vec3::new(0.02, 1.0, -1.2),
        Vec3::new(0.03, 0.5, -1.16),
    ];
    crate::game::shapes::tube(
        &mut mesh,
        &curve(&tail, 5),
        0.035,
        0.02,
        hide.with_alpha(0.2),
    );
    ball(
        &mut mesh,
        Vec3::new(0.03, 0.44, -1.16),
        Vec3::new(0.05, 0.14, 0.05),
        6,
        hide.with_alpha(0.2),
    );
    // Her bell.
    let throat = line[3] - Vec3::Y * 0.3;
    drum(
        &mut mesh,
        Transform::from_translation(throat),
        &[(0.09, -0.08), (0.05, 0.08), (0.0, 0.1)],
        8,
        |_| GOLD,
    );
    mesh
}
