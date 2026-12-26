//! What the old city on the bay is known by: its church and its cathedral,
//! its bell tower, its great fountain, the palace with the arcade, the fort
//! on the rock by its harbour; and the bridge over the bay.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::kit::*;
use super::walls::{flag, square_tower};
use bevy::prelude::*;
use motorust_engine::track::Track;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::Span;

fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x, y, z)
}

/// A pointed or round opening on the plane z = `z`, its foot at (x, y):
/// framed, and dark inside.
fn arch(mesh: &mut MeshBuilder, (x, y, z): (f32, f32, f32), half: f32, tall: f32, inside: Color) {
    const PARTS: usize = 10;
    for (grown, out, color) in [(0.35, 0.05, FRAME), (0.0, 0.1, inside)] {
        let wide = half + grown;
        let springs = y + tall - half;
        let corners = [(-wide, y), (wide, y), (wide, springs), (-wide, springs)]
            .map(|(a, up)| (Vec3::new(x + a, up, z + out), Vec2::new(a, up)));
        mesh.quad(corners, Vec3::Z, color);
        let on = |k: usize| {
            let on = Vec2::from_angle(PI * k as f32 / PARTS as f32) * wide;
            (Vec3::new(x + on.x, springs + on.y, z + out), on)
        };
        for k in 0..PARTS {
            let middle = (Vec3::new(x, springs, z + out), Vec2::ZERO);
            mesh.triangle([middle, on(k), on(k + 1)], Vec3::Z, color);
        }
    }
}

/// A column from `foot`, `tall` metres with its base and its capital.
fn column(mesh: &mut MeshBuilder, foot: Vec3, out: f32, tall: f32) {
    let profile = [
        (1.35 * out, 0.0),
        (1.35 * out, 0.3),
        (out, 0.45),
        (0.86 * out, tall - 0.7),
        (1.3 * out, tall - 0.2),
        (1.3 * out, tall),
    ];
    drum(
        mesh,
        Transform::from_translation(foot),
        &profile,
        12,
        |_| WHITE_STONE,
    );
}

/// A dome on its drum, `out` metres out, its foot at `foot`: windows round
/// the drum, ribs of lead up the dome, a lantern and a cross on it.
fn dome(mesh: &mut MeshBuilder, foot: Vec3, out: f32) {
    let here = Transform::from_translation(foot);
    let tall = 0.85 * out;
    let drum_ = [
        (1.08 * out, 0.0),
        (1.08 * out, 0.4),
        (out, 0.4),
        (out, tall),
        (1.1 * out, tall + 0.15),
        (1.1 * out, tall + 0.55),
        (0.98 * out, tall + 0.6),
    ];
    drum(mesh, here, &drum_, 24, |k| {
        if k == 2 { HOUSES[2] } else { FRAME }
    });
    for k in 0..8 {
        let turned = here * Transform::from_rotation(Quat::from_rotation_y(TAU * k as f32 / 8.0));
        let mut window = MeshBuilder::default();
        arch(
            &mut window,
            (0.0, 0.18 * tall, 0.0),
            0.13 * out,
            0.66 * tall,
            GLASS,
        );
        mesh.join(window, turned * at(0.0, 0.0, out * 0.995));
        let rib = turned * Transform::from_rotation(Quat::from_rotation_y(PI / 8.0));
        slab(
            mesh,
            rib * at(0.0, tall / 2.0 + 0.2, out),
            Vec3::new(0.5, tall - 0.3, 0.4),
            FRAME,
        );
    }
    let round: Vec<(f32, f32)> = (0..=10)
        .map(|k| {
            let turn = FRAC_PI_2 * 0.93 * k as f32 / 10.0;
            (
                0.98 * out * turn.cos(),
                tall + 0.6 + 1.02 * out * turn.sin(),
            )
        })
        .collect();
    drum(mesh, here, &round, 24, |_| LEAD);
    let top = round[10].1;
    let lantern = [
        (0.15 * out, top - 0.1),
        (0.15 * out, top + 0.22 * out),
        (0.19 * out, top + 0.24 * out),
        (0.0, top + 0.44 * out),
    ];
    drum(
        mesh,
        here,
        &lantern,
        10,
        |k| if k < 2 { FRAME } else { LEAD },
    );
    let tip = foot + Vec3::Y * (top + 0.44 * out);
    bar(mesh, tip, tip + Vec3::Y * 1.6, 0.12, GOLD);
    let arm = Vec3::X * 0.45;
    let cross = tip + Vec3::Y * 1.15;
    bar(mesh, cross - arm, cross + arm, 0.12, GOLD);
}

/// A gabled roof of tiles over `half`, from `up`, its ridge along z.
fn gabled(mesh: &mut MeshBuilder, half: Vec2, up: f32, rise: f32, stone: Color) {
    let long = half.y;
    for side in [-1.0, 1.0] {
        let slope = (half.x * half.x + rise * rise).sqrt();
        let corners = [
            (Vec3::new(side * half.x, up, long), Vec2::new(0.0, 0.0)),
            (
                Vec3::new(side * half.x, up, -long),
                Vec2::new(2.0 * long, 0.0),
            ),
            (
                Vec3::new(0.0, up + rise, -long),
                Vec2::new(2.0 * long, slope),
            ),
            (Vec3::new(0.0, up + rise, long), Vec2::new(0.0, slope)),
        ];
        mesh.quad(corners, Vec3::new(side * rise, half.x, 0.0), TILES[0]);
        let gable = [(-half.x, up), (half.x, up), (0.0, up + rise)]
            .map(|(x, y)| (Vec3::new(x, y, side * (long - 0.2)), Vec2::new(x, y)));
        mesh.triangle(gable, Vec3::Z * side, stone);
    }
}

/// The church of the city's saint, its front to +Z up a flight of steps:
/// a front of columns under a curved gable with his statue on it, and a dome.
pub fn church() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let mesh_ = &mut mesh;
    const HALF: Vec2 = Vec2::new(10.5, 12.0);
    const TALL: f32 = 13.5;
    // Its steps.
    for k in 0..6 {
        let (out, up) = (3.4 - 0.55 * k as f32, 0.28 * (k + 1) as f32);
        boxed(
            mesh_,
            Vec3::new(-HALF.x - out, -2.0, -HALF.y),
            Vec3::new(HALF.x + out, up, HALF.y + out + 0.6),
            FRAME,
        );
    }
    boxed(
        mesh_,
        Vec3::new(-HALF.x, -2.0, -HALF.y),
        Vec3::new(HALF.x, TALL, HALF.y),
        HOUSES[2],
    );
    for (up, out) in [(TALL, 0.55), (TALL - 1.5, 0.22), (2.4, 0.25)] {
        let half = Vec3::new(HALF.x + out, 0.28, HALF.y + out);
        boxed(mesh_, -half + up * Vec3::Y, half + up * Vec3::Y, FRAME);
    }
    // A balustrade round its roof.
    for side in [-1.0, 1.0] {
        for k in 0..=14 {
            let z = HALF.y * (2.0 * k as f32 / 14.0 - 1.0);
            slab(
                mesh_,
                at(side * HALF.x, TALL + 0.75, z),
                Vec3::new(0.24, 0.9, 0.24),
                WHITE_STONE,
            );
        }
        let rail = Vec3::new(side * HALF.x, TALL + 1.28, 0.0);
        slab(
            mesh_,
            Transform::from_translation(rail),
            Vec3::new(0.4, 0.2, 2.0 * HALF.y),
            FRAME,
        );
    }
    let roof = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, z)| Vec3::new(x * HALF.x, TALL + 0.3, z * HALF.y));
    flat(mesh_, roof, Vec3::Y, LEAD);
    // Its front.
    let front = HALF.y + 0.02;
    for x in [-9.2, -4.2, 4.2, 9.2] {
        column(mesh_, Vec3::new(x, 1.7, front + 0.75), 0.62, 9.6);
        slab(
            mesh_,
            at(x, 11.7, front + 0.6),
            Vec3::new(1.8, 0.9, 1.5),
            FRAME,
        );
    }
    arch(mesh_, (0.0, 1.7, front), 1.75, 7.2, DOOR);
    for x in [-6.7, 6.7] {
        arch(mesh_, (x, 5.2, front), 0.95, 4.4, GLASS);
    }
    // The gable, curved, and its statues.
    const PARTS: usize = 14;
    let edge = |k: usize| {
        let x = 2.0 * k as f32 / PARTS as f32 - 1.0;
        (
            x * 5.6,
            TALL + 0.3 + 3.6 * (0.5 + 0.5 * (PI * x).cos()).powf(0.7),
        )
    };
    for k in 0..PARTS {
        let ((x0, y0), (x1, y1)) = (edge(k), edge(k + 1));
        for (z, facing) in [(front, Vec3::Z), (front - 1.1, Vec3::NEG_Z)] {
            let corners =
                [(x0, TALL), (x1, TALL), (x1, y1), (x0, y0)].map(|(x, y)| Vec3::new(x, y, z));
            flat(mesh_, corners, facing, HOUSES[2]);
        }
        let over = [
            Vec3::new(x0, y0, front + 0.3),
            Vec3::new(x1, y1, front + 0.3),
            Vec3::new(x1, y1, front - 1.1),
            Vec3::new(x0, y0, front - 1.1),
        ];
        flat(mesh_, over, Vec3::Y, FRAME);
    }
    for (x, up) in [(0.0, TALL + 3.9), (-9.6, TALL + 0.3), (9.6, TALL + 0.3)] {
        statue(mesh_, Vec3::new(x, up, front - 0.4), 2.5);
    }
    // The windows along its sides.
    for side in [-1.0, 1.0] {
        let turned = Transform::from_rotation(Quat::from_rotation_y(side * FRAC_PI_2));
        let mut windows = MeshBuilder::default();
        for x in [-7.5, 0.0, 7.5] {
            arch(&mut windows, (x, 5.0, HALF.x), 1.1, 5.0, GLASS);
        }
        mesh_.join(windows, turned);
    }
    dome(mesh_, Vec3::new(0.0, TALL + 0.3, -1.5), 5.6);
    mesh
}

/// Somebody of stone, robed, `tall` metres high.
pub(super) fn statue(mesh: &mut MeshBuilder, foot: Vec3, tall: f32) {
    let here = Transform::from_translation(foot);
    let t = tall / 2.5;
    let robe = [
        (0.42 * t, 0.0),
        (0.36 * t, 0.5 * t),
        (0.3 * t, 1.3 * t),
        (0.4 * t, 1.75 * t),
        (0.12 * t, 2.02 * t),
        (0.0, 2.05 * t),
    ];
    drum(mesh, here, &robe, 9, |_| WHITE_STONE);
    let head = [
        (0.0, 1.98 * t),
        (0.17 * t, 2.12 * t),
        (0.17 * t, 2.3 * t),
        (0.0, 2.5 * t),
    ];
    drum(mesh, here, &head, 9, |_| WHITE_STONE);
}

/// The cathedral: longer, two storeys to its front, a greater dome.
pub fn cathedral() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let mesh_ = &mut mesh;
    const LONG: f32 = 21.0;
    // The nave, and the aisles either side of it.
    for (half, low, high) in [(5.6, -2.0, 18.0), (11.5, -2.0, 11.0)] {
        boxed(
            mesh_,
            Vec3::new(-half, low, -LONG),
            Vec3::new(half, high, LONG),
            HOUSES[0],
        );
        let ledge = Vec3::new(half + 0.35, 0.25, LONG + 0.35);
        boxed(
            mesh_,
            -ledge + high * Vec3::Y,
            ledge + high * Vec3::Y,
            FRAME,
        );
    }
    let mut roof = MeshBuilder::default();
    gabled(&mut roof, Vec2::new(6.1, LONG + 0.2), 18.2, 2.9, HOUSES[0]);
    mesh_.join(roof, Transform::IDENTITY);
    for side in [-1.0, 1.0] {
        let corners = [
            Vec3::new(side * 11.9, 11.2, -LONG),
            Vec3::new(side * 11.9, 11.2, LONG),
            Vec3::new(side * 5.6, 14.0, LONG),
            Vec3::new(side * 5.6, 14.0, -LONG),
        ];
        flat(mesh_, corners, Vec3::new(side * 0.4, 1.0, 0.0), TILES[1]);
        // The front's scrolls, between the two.
        for (z, facing) in [(LONG + 0.05, Vec3::Z), (-LONG - 0.05, Vec3::NEG_Z)] {
            let scroll = [(11.4, 11.2), (5.6, 11.2), (5.6, 16.4)]
                .map(|(x, y)| (Vec3::new(side * x, y, z), Vec2::new(x, y)));
            mesh_.triangle(scroll, facing, HOUSES[0]);
        }
        let turned = Transform::from_rotation(Quat::from_rotation_y(side * FRAC_PI_2));
        let mut windows = MeshBuilder::default();
        for k in 0..6 {
            let x = 6.4 * (k as f32 - 2.5);
            arch(&mut windows, (x, 3.6, 11.5), 1.0, 4.6, GLASS);
            slab(
                &mut windows,
                at(x + 3.2, 4.5, 11.6),
                Vec3::new(0.8, 13.0, 0.35),
                FRAME,
            );
            if (k as f32 - 2.5).abs() > 1.0 {
                arch(&mut windows, (x, 14.6, 5.6), 0.8, 2.7, GLASS);
            }
        }
        mesh_.join(windows, turned);
    }
    let front = LONG + 0.03;
    for x in [-10.4, -5.0, 5.0, 10.4] {
        column(mesh_, Vec3::new(x, 0.0, front + 0.7), 0.6, 10.7);
    }
    for x in [-5.0, 5.0] {
        column(mesh_, Vec3::new(x, 11.3, front + 0.4), 0.45, 6.4);
    }
    arch(mesh_, (0.0, 0.0, front), 1.9, 7.4, DOOR);
    arch(mesh_, (0.0, 12.2, front), 1.4, 4.6, GLASS);
    for x in [-7.7, 7.7] {
        arch(mesh_, (x, 0.0, front), 1.1, 4.6, DOOR);
    }
    statue(mesh_, Vec3::new(0.0, 21.1, front - 0.4), 2.8);
    dome(mesh_, Vec3::new(0.0, 18.0, -7.0), 6.6);
    mesh
}

/// The bell tower at the end of the high street: slim and plain up to its
/// clock, its bell under an open loggia and a small dome.
pub fn bell_tower() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let mesh_ = &mut mesh;
    const HALF: f32 = 2.9;
    let level = |mesh: &mut MeshBuilder, up: f32, out: f32| {
        let half = Vec3::new(HALF + out, 0.22, HALF + out);
        boxed(mesh, -half + up * Vec3::Y, half + up * Vec3::Y, FRAME);
    };
    boxed(
        mesh_,
        Vec3::new(-HALF, -2.0, -HALF),
        Vec3::new(HALF, 23.0, HALF),
        HOUSES[2],
    );
    for up in [7.0, 14.0, 23.0] {
        level(mesh_, up, 0.35);
    }
    for turn in 0..4 {
        let turned = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2 * turn as f32));
        let mut side = MeshBuilder::default();
        arch(
            &mut side,
            (0.0, 0.0, HALF),
            1.2,
            4.4,
            if turn == 0 { DOOR } else { SHADED },
        );
        arch(&mut side, (0.0, 9.0, HALF), 0.5, 2.2, SHADED);
        // The clock.
        let face = at(0.0, 18.4, HALF) * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2));
        let rim = [
            (0.0, 0.16),
            (1.45, 0.16),
            (1.45, 0.24),
            (1.8, 0.24),
            (1.8, 0.0),
        ];
        drum(&mut side, face, &rim, 28, |k| {
            if k == 0 { SHADED } else { GOLD }
        });
        for (turn, long, thick) in [(0.9_f32, 0.8, 0.13), (3.6, 1.2, 0.09)] {
            let tip = Vec3::new(turn.sin() * long, 18.4 + turn.cos() * long, HALF + 0.24);
            bar(
                &mut side,
                Vec3::new(0.0, 18.4, HALF + 0.24),
                tip,
                thick,
                GOLD,
            );
        }
        // The loggia's opening.
        for x in [-HALF + 0.45, HALF - 0.45] {
            slab(
                &mut side,
                at(x, 25.4, HALF - 0.45),
                Vec3::new(0.9, 4.6, 0.9),
                FRAME,
            );
        }
        mesh_.join(side, turned);
    }
    level(mesh_, 27.8, 0.5);
    let bell = [
        (1.0, 24.2),
        (0.8, 24.7),
        (0.55, 25.5),
        (0.4, 26.2),
        (0.0, 26.4),
    ];
    drum(mesh_, Transform::IDENTITY, &bell, 14, |_| GOLD);
    bar(mesh_, Vec3::Y * 26.3, Vec3::Y * 27.7, 0.2, IRON);
    let cap = [
        (2.4, 28.0),
        (2.4, 29.4),
        (2.7, 29.5),
        (2.3, 30.6),
        (1.3, 31.6),
        (0.0, 32.0),
    ];
    drum(mesh_, Transform::IDENTITY, &cap, 16, |k| {
        if k < 2 { FRAME } else { LEAD }
    });
    bar(mesh_, Vec3::Y * 31.9, Vec3::Y * 34.0, 0.12, GOLD);
    mesh
}

/// The bell tower of a convent: tall and plain, its windows more and wider
/// from storey to storey, under a small dome on eight sides.
pub fn campanile() -> MeshBuilder {
    const HALF: f32 = 2.7;
    const STOREYS: [(f32, f32, f32, &[f32]); 4] = [
        // From where, how high and how wide the windows are, and where.
        (9.0, 2.2, 0.32, &[0.0]),
        (15.5, 2.6, 0.48, &[0.0]),
        (22.0, 2.8, 0.5, &[-0.75, 0.75]),
        (28.5, 3.2, 0.5, &[-1.35, 0.0, 1.35]),
    ];
    const TOP: f32 = 34.5;
    let mut mesh = MeshBuilder::default();
    let half = Vec3::new(HALF, 0.0, HALF);
    boxed(
        &mut mesh,
        -half - Vec3::Y * 3.0,
        half + Vec3::Y * TOP,
        HOUSES[0],
    );
    for up in STOREYS
        .map(|storey| storey.0 - 1.4)
        .into_iter()
        .chain([TOP])
    {
        let out = Vec3::new(HALF + 0.28, 0.2, HALF + 0.28);
        boxed(&mut mesh, up * Vec3::Y - out, up * Vec3::Y + out, FRAME);
    }
    for turn in 0..4 {
        let turned = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2 * turn as f32));
        let mut side = MeshBuilder::default();
        for (from, tall, wide, places) in STOREYS {
            for x in places {
                arch(&mut side, (*x, from, HALF), wide, tall, SHADED);
            }
        }
        mesh.join(side, turned);
    }
    let drum_ = [
        (2.35, TOP),
        (2.35, TOP + 3.0),
        (2.65, TOP + 3.1),
        (2.65, TOP + 3.35),
        (2.3, TOP + 3.4),
        (1.9, TOP + 4.7),
        (1.1, TOP + 5.6),
        (0.4, TOP + 6.0),
        (0.4, TOP + 6.9),
        (0.0, TOP + 7.5),
    ];
    drum(&mut mesh, Transform::IDENTITY, &drum_, 8, |k| match k {
        0..=2 => FRAME,
        _ => LEAD,
    });
    bar(
        &mut mesh,
        Vec3::Y * (TOP + 7.4),
        Vec3::Y * (TOP + 9.2),
        0.1,
        GOLD,
    );
    mesh
}

/// The great fountain: sixteen sides, a mask and a spout on each, under its
/// dome of brick.
pub fn fountain() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let here = Transform::IDENTITY;
    let steps = [
        (8.4, -1.0),
        (8.4, 0.22),
        (7.9, 0.22),
        (7.9, 0.44),
        (7.4, 0.44),
        (7.4, 1.35),
        (6.9, 1.35),
        (6.9, 1.0),
        (5.7, 1.0),
        (5.7, 4.2),
        (6.0, 4.35),
        (6.0, 4.9),
        (5.4, 5.0),
    ];
    drum(&mut mesh, here, &steps, 16, |k| match k {
        7 => GLASS,
        8 => HOUSES[1],
        _ => FRAME,
    });
    let round: Vec<(f32, f32)> = (0..=8)
        .map(|k| {
            let turn = FRAC_PI_2 * k as f32 / 8.0;
            (5.4 * turn.cos(), 5.0 + 3.3 * turn.sin())
        })
        .collect();
    drum(&mut mesh, here, &round, 16, |_| TILES[3]);
    for k in 0..16 {
        let turned = Quat::from_rotation_y(TAU * (k as f32 + 0.5) / 16.0);
        let corner = Transform::from_rotation(Quat::from_rotation_y(TAU * k as f32 / 16.0));
        let post = (corner * at(0.0, 0.0, 5.75)).translation;
        drum(
            &mut mesh,
            Transform::from_translation(post),
            &[(0.24, 1.0), (0.24, 4.2)],
            8,
            |_| WHITE_STONE,
        );
        let mask = Transform::from_rotation(turned) * at(0.0, 2.5, 5.65);
        slab(&mut mesh, mask, Vec3::new(0.75, 0.85, 0.3), WHITE_STONE);
        let spout = mask * at(0.0, -0.15, 0.3);
        slab(&mut mesh, spout, Vec3::new(0.09, 0.09, 0.5), GOLD);
        let water = mask * at(0.0, -0.75, 0.55);
        slab(&mut mesh, water, Vec3::new(0.05, 1.2, 0.05), LINE);
    }
    mesh
}

/// The palace with the arcade, `wide` metres of it, its front to +Z.
pub fn palace(wide: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let mesh_ = &mut mesh;
    let half = Vec2::new(wide / 2.0, 9.0);
    const TALL: f32 = 13.0;
    const DEEP: f32 = 3.6;
    boxed(
        mesh_,
        Vec3::new(-half.x, -2.0, -half.y),
        Vec3::new(half.x, 5.6, half.y - DEEP),
        HOUSES[0],
    );
    boxed(
        mesh_,
        Vec3::new(-half.x, 5.6, -half.y),
        Vec3::new(half.x, TALL, half.y),
        HOUSES[2],
    );
    for (up, out) in [(5.7, 0.2), (TALL - 0.1, 0.45)] {
        let ledge = Vec3::new(half.x + out, 0.2, half.y + out);
        boxed(mesh_, -ledge + up * Vec3::Y, ledge + up * Vec3::Y, FRAME);
    }
    let arches = (wide / 4.2).round() as usize;
    let every = wide / arches as f32;
    for k in 0..=arches {
        let x = -half.x + every * k as f32;
        let x = x.clamp(-half.x + 0.5, half.x - 0.5);
        column(mesh_, Vec3::new(x, 0.0, half.y - 0.5), 0.36, 3.5);
    }
    for k in 0..arches {
        let x = -half.x + every * (k as f32 + 0.5);
        // What is over each arch, up to the floor.
        const PARTS: usize = 10;
        let wide = every / 2.0 - 0.2;
        let on = |k: usize| {
            let on = Vec2::from_angle(PI * k as f32 / PARTS as f32) * Vec2::new(wide, 1.8);
            (x + on.x, 3.5 + on.y)
        };
        for k in 0..PARTS {
            let ((x0, y0), (x1, y1)) = (on(k), on(k + 1));
            let corners = [(x0, y0), (x1, y1), (x1, 5.6), (x0, 5.6)];
            for (z, facing) in [(half.y, Vec3::Z), (half.y - 0.7, Vec3::NEG_Z)] {
                flat(
                    mesh_,
                    corners.map(|(x, y)| Vec3::new(x, y, z)),
                    facing,
                    FRAME,
                );
            }
            let under = [
                Vec3::new(x0, y0, half.y),
                Vec3::new(x1, y1, half.y),
                Vec3::new(x1, y1, half.y - 0.7),
                Vec3::new(x0, y0, half.y - 0.7),
            ];
            flat(mesh_, under, Vec3::NEG_Y, SHADED);
        }
        arch(mesh_, (x, 0.0, half.y - DEEP), 0.9, 3.4, DOOR);
        // The windows of the great floor: in threes in the middle.
        arch(mesh_, (x, 7.0, half.y), 0.7, 3.4, GLASS);
        if k % 2 == 0 {
            arch(mesh_, (x, 11.0, half.y), 0.35, 1.0, GLASS);
        }
    }
    let ends = Vec3::new(half.x - 0.35, 2.75, half.y - DEEP / 2.0);
    for side in [-1.0, 1.0] {
        slab(
            mesh_,
            at(side * ends.x, ends.y + 1.4, ends.z),
            Vec3::new(0.7, 2.9, DEEP),
            FRAME,
        );
    }
    let mut roof = MeshBuilder::default();
    gabled(
        &mut roof,
        Vec2::new(half.y + 0.5, half.x + 0.4),
        TALL + 0.1,
        3.0,
        HOUSES[2],
    );
    mesh_.join(
        roof,
        Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    );
    mesh
}

/// The column in the square with its knight, and the city's flag over him.
pub fn standard() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    for k in 0..3 {
        let half = 1.7 - 0.45 * k as f32;
        boxed(
            &mut mesh,
            Vec3::new(-half, -1.0, -half),
            Vec3::new(half, 0.3 * (k + 1) as f32, half),
            FRAME,
        );
    }
    column(&mut mesh, Vec3::Y * 0.9, 0.34, 5.0);
    statue(&mut mesh, Vec3::new(0.0, 1.3, 0.55), 2.4);
    flag(&mut mesh, Vec3::Y * 5.9, 7.5, 0.7, CLOTHS[0]);
    mesh
}

/// The fort on its rock by the harbour, about (0, 0), its foot at 0: three
/// terraces of thick walls, each higher than the one before.
pub fn fort(mesh: &mut MeshBuilder, middle: Vec3, heading: f32) {
    let turned = Quat::from_rotation_y(heading);
    let place = |x: f32, z: f32| {
        let at = middle + turned * Vec3::new(x, 0.0, z);
        at.xz()
    };
    let low = middle.y - 12.0;
    let high = middle.y;
    for (x, z, half, up) in [
        (-11.0, 0.0, Vec2::new(9.0, 9.5), 11.0),
        (3.0, 1.0, Vec2::new(8.5, 11.5), 17.0),
        (14.5, -1.0, Vec2::new(6.5, 9.0), 23.5),
    ] {
        square_tower(mesh, place(x, z), heading, half, low, high + up);
    }
    let staff = place(14.5, -1.0);
    flag(
        mesh,
        Vec3::new(staff.x, high + 23.5, staff.y),
        9.0,
        0.5,
        RED,
    );
}

/// The bridge over the bay: the engine's deck, held up by the cables of one
/// tall tower at its middle.
pub fn cable_stayed(track: &Track, span: Span, water: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let lap = track.lap_length();
    let long = span.length(lap);
    let middle = track.index_at(span.from + 0.5 * long);
    let edge = track.wall_at(middle) + 1.6;
    let deck = track.surface_point(middle, 0.0);
    let ahead = (track.offset_point((middle + 1) % track.sample_count(), 0.0)
        - track.offset_point(middle, 0.0))
    .normalize_or(Vec2::X);
    let ahead = Vec3::new(ahead.x, 0.0, ahead.y);
    let left = track.offset_point(middle, 1.0) - track.offset_point(middle, 0.0);
    let left = Vec3::new(left.x, 0.0, left.y);
    let foot = deck.with_y(water - 6.0);
    const HIGH: f32 = 62.0;
    // Two legs that lean in to meet over the road, on one great footing.
    let top = deck.with_y(deck.y + HIGH);
    let pale = CLOTHS[0];
    for side in [1.0, -1.0] {
        let out = left * side * (edge + 1.6);
        let joint = deck + left * side * 1.3 + Vec3::Y * (HIGH - 22.0);
        mesh.beam(foot + out * 0.8, deck + out - Vec3::Y * 2.0, 3.4, 4.6, pale);
        mesh.beam(deck + out - Vec3::Y * 2.2, joint, 2.6, 3.8, pale);
        mesh.beam(
            joint - Vec3::Y * 0.5,
            top + left * side * 1.3,
            2.4,
            3.6,
            pale,
        );
        let level = deck - Vec3::Y * 2.6;
        mesh.beam(level, level + out, 2.0, 2.8, pale);
        let pier = Transform::from_translation(foot + out * 0.8);
        drum(
            &mut mesh,
            pier,
            &[(5.0, 0.0), (5.0, 7.6), (4.4, 8.0), (0.0, 8.0)],
            16,
            |_| FRAME,
        );
        // The cables, a fan of them each way.
        const CABLES: usize = 11;
        for way in [-1.0, 1.0] {
            for k in 1..=CABLES {
                let far = (0.5 * long - 6.0) * k as f32 / CABLES as f32;
                let index = track.index_at(span.from + 0.5 * long + way * far);
                let low = track.surface_point(index, side * (track.wall_at(index) + 1.0));
                let up = HIGH - 20.0 + 18.0 * k as f32 / CABLES as f32;
                let high = deck + left * side * 1.3 + Vec3::Y * up + ahead * way * 1.4;
                bar(&mut mesh, low - Vec3::Y * 0.4, high, 0.17, LINE);
            }
        }
    }
    mesh
}

/// A mole of rough blocks along `points`, a lamp at its end.
pub fn mole(points: &[Vec2], water: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let up = water + 2.2;
    for ends in points.windows(2) {
        let way = (ends[1] - ends[0]).normalize_or(Vec2::X);
        let out = way.perp();
        let on = |at: Vec2, lateral: f32, up: f32| {
            let at = at + out * lateral;
            Vec3::new(at.x, up, at.y)
        };
        let [a, b] = [ends[0] - way * 1.5, ends[1] + way * 1.5];
        let top = [
            on(a, -3.2, up),
            on(b, -3.2, up),
            on(b, 3.2, up),
            on(a, 3.2, up),
        ];
        flat(&mut mesh, top, Vec3::Y, STREET);
        for side in [-1.0, 1.0] {
            let wall = [
                on(a, 4.0 * side, up - 6.0),
                on(b, 4.0 * side, up - 6.0),
                on(b, 3.2 * side, up),
                on(a, 3.2 * side, up),
            ];
            let facing = out * side;
            flat(&mut mesh, wall, Vec3::new(facing.x, 0.1, facing.y), WALL);
        }
        for (at, side) in [(a, -1.0), (b, 1.0)] {
            let end = [
                on(at, -4.0, up - 6.0),
                on(at, 4.0, up - 6.0),
                on(at, 3.2, up),
                on(at, -3.2, up),
            ];
            flat(
                &mut mesh,
                end,
                Vec3::new(way.x * side, 0.0, way.y * side),
                WALL,
            );
        }
    }
    if let Some(end) = points.last() {
        let foot = Transform::from_xyz(end.x, up, end.y);
        let lamp = [
            (1.5, 0.0),
            (1.3, 0.6),
            (0.9, 0.8),
            (0.7, 5.0),
            (1.1, 5.2),
            (1.1, 5.5),
            (0.6, 5.5),
            (0.6, 6.7),
            (0.8, 6.8),
            (0.0, 7.6),
        ];
        drum(&mut mesh, foot, &lamp, 12, |k| match k {
            3 | 8 => RED,
            6 => GLASS,
            _ => WHITE_STONE,
        });
    }
    mesh
}
