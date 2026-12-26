//! What stands on the Moon: the gardens under their domes, the rovers, the
//! sheets of solar cells, a lander, the boulders, and the station's modules
//! over the road (and, on the Earth, the bridges in their place).

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use super::kit::*;
use super::{ARCH_HEIGHT, ARCH_SPAN};
use crate::game::shapes::{Paint, ball, tube};
use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

fn round(turn: f32, out: f32, up: f32) -> Vec3 {
    Vec3::new(turn.cos() * out, up, turn.sin() * out)
}

/// The triangles of a ball of radius 1 of `parts` a side to each of an
/// icosahedron's faces, a point of it up.
fn geodesic(parts: usize) -> Vec<[Vec3; 3]> {
    let ring = |up: f32, k: usize| {
        let out = (1.0 - up * up).sqrt();
        round(
            TAU * (k as f32 + if up > 0.0 { 0.0 } else { 0.5 }) / 5.0,
            out,
            up,
        )
    };
    let high = 1.0 / 5.0_f32.sqrt();
    let mut faces = Vec::new();
    for k in 0..5 {
        let (a, b) = (ring(high, k), ring(high, k + 1));
        let (c, d) = (ring(-high, k), ring(-high, k + 1));
        faces.extend([[Vec3::Y, a, b], [a, c, b], [b, c, d], [Vec3::NEG_Y, d, c]]);
    }
    let mut triangles = Vec::new();
    for [a, b, c] in faces {
        let at = |i: usize, j: usize| {
            let [i, j] = [i, j].map(|k| k as f32 / parts as f32);
            (a + (b - a) * i + (c - a) * j).normalize()
        };
        for i in 0..parts {
            for j in 0..parts - i {
                triangles.push([at(i, j), at(i + 1, j), at(i, j + 1)]);
                if i + j + 1 < parts {
                    triangles.push([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
        }
    }
    triangles
}

/// How deep the works' feet go into a slope (m).
const FOOTING: f32 = -22.0;

/// A garden under its dome of glass, `wide` metres of radius, its airlock at
/// +X: the house round its foot with its windows, the frame over it, and what
/// grows in it.
pub fn garden(wide: f32) -> Work {
    let mut work = Work::default();
    let here = Transform::IDENTITY;
    let sill = 3.4;
    drum(
        &mut work.hull,
        here,
        &[(wide + 1.2, FOOTING), (wide + 0.9, 0.7), (wide, 0.7)],
        48,
        |_| CONCRETE,
    );
    drum(
        &mut work.hull,
        here,
        &[
            (wide, 0.7),
            (wide, sill),
            (wide + 0.35, sill + 0.15),
            (wide + 0.35, sill + 0.75),
            (wide - 0.7, sill + 0.95),
        ],
        48,
        |k| if k == 0 { WHITE } else { GREY },
    );
    // Its windows, between ribs.
    for bay in 0..30 {
        let turn = TAU * bay as f32 / 30.0;
        let [low, high] = [0.7, sill + 0.1].map(|up| round(turn, wide + 0.1, up));
        bar(&mut work.hull, low, high, 0.32, STEEL);
        let to_door = (turn + 0.5 * TAU / 30.0 + PI).rem_euclid(TAU) - PI;
        if to_door.abs() < 0.3 {
            continue;
        }
        let corner = |t: f32, up: f32| (round(turn + TAU / 30.0 * t, wide + 0.06, up), Vec2::ZERO);
        let lit = (bay * 7) % 5 != 0;
        let (mesh, color) = match lit {
            true => (&mut work.warm, Color::WHITE),
            false => (&mut work.hull, GLASS),
        };
        mesh.quad(
            [
                corner(0.2, 1.5),
                corner(0.8, 1.5),
                corner(0.8, 2.7),
                corner(0.2, 2.7),
            ],
            round(turn + 0.5 * TAU / 30.0, 1.0, 0.0),
            color,
        );
    }
    // The dome: a ball let into the house, its frame, and a pane here and
    // there that is not of glass.
    let middle = Vec3::Y * (sill + 0.9 - 0.12 * wide);
    let ball_wide = (wide - 0.7) / (1.0 - 0.12_f32.powi(2)).sqrt();
    let mut bars: BTreeMap<[i32; 6], (Vec3, Vec3)> = BTreeMap::new();
    for (k, corners) in geodesic(4).into_iter().enumerate() {
        if corners.iter().any(|at| at.y < 0.02) {
            continue;
        }
        let out = (corners[0] + corners[1] + corners[2]).normalize();
        for (a, b) in [(0, 1), (1, 2), (2, 0)].map(|(a, b)| (corners[a], corners[b])) {
            let key = |at: Vec3| (at * 1e3).round().as_ivec3().to_array();
            let (low, high) = match key(a) < key(b) {
                true => (a, b),
                false => (b, a),
            };
            let [a, b, c] = key(low);
            let [d, e, f] = key(high);
            bars.insert([a, b, c, d, e, f], (low, high));
        }
        let choice = random01(k as u32 * 3 + 501);
        let color = match choice {
            _ if choice < 0.1 => WHITE,
            _ if choice < 0.17 => SOLAR,
            _ => continue,
        };
        let inside = corners.map(|at| at.lerp(out, 0.06));
        let across = (corners[1] - corners[0]).normalize();
        let up = out.cross(across);
        for (far, way) in [(0.004, 1.0), (-0.004, -1.0)] {
            let pane = inside.map(|at| {
                let on = Vec2::new(at.dot(across), at.dot(up)) * ball_wide;
                (middle + at * ball_wide * (1.0 + far), on)
            });
            work.lace.triangle(pane, out * way, color);
        }
    }
    for (a, b) in bars.values() {
        let [a, b] = [a, b].map(|at| middle + *at * ball_wide * 1.003);
        bar(&mut work.lace, a, b, 0.2, STEEL);
    }
    surface_of_glass(&mut work.clear, middle, ball_wide);
    // On its top, a lamp and its aerial.
    let top = middle + Vec3::Y * ball_wide;
    drum(
        &mut work.lace,
        Transform::from_translation(top),
        &[(1.5, -0.2), (1.5, 0.5), (0.9, 0.9), (0.0, 0.9)],
        20,
        |_| WHITE,
    );
    bar(&mut work.lace, top, top + 5.0 * Vec3::Y, 0.14, STEEL);
    slab(
        &mut work.red,
        Transform::from_translation(top + 5.1 * Vec3::Y),
        Vec3::splat(0.4),
        Color::WHITE,
    );
    // In it: earth, paths, trees, and lamps over them.
    let ground = sill + 0.55;
    drum(
        &mut work.hull,
        here,
        &[(wide - 0.7, ground), (0.0, ground + 0.5)],
        32,
        |_| SOIL,
    );
    for tree in 0..17 {
        let r = |k: u32| random01(tree * 7 + k + 301);
        let far = (wide - 4.0) * (0.15 + 0.85 * r(0)).sqrt();
        let foot = round(2.4 * tree as f32, far, ground);
        let room = (ball_wide.powi(2) - far * far).max(0.0).sqrt() + middle.y - ground;
        let tall = (3.4 + 5.0 * r(1)).min(0.62 * room);
        tube(
            &mut work.lace,
            &[foot, foot + tall * Vec3::new(0.08 * r(2), 0.9, 0.05)],
            0.2,
            0.1,
            Paint::from(SOIL),
        );
        let green = LEAF.mix(&Color::srgba(0.42, 0.5, 0.16, LEAF.alpha()), 0.7 * r(3));
        for lump in 0..4 {
            let off = round(
                1.9 * lump as f32 + r(4) * 6.0,
                0.24 * tall,
                0.1 * tall * lump as f32,
            );
            ball(
                &mut work.lace,
                foot + Vec3::Y * 0.72 * tall + off,
                Vec3::new(0.32, 0.26, 0.32) * tall,
                9,
                green,
            );
        }
    }
    for bush in 0..26 {
        let r = |k: u32| random01(bush * 5 + k + 611);
        let foot = round(TAU * r(0), (wide - 1.6) * (0.5 + 0.5 * r(1)), ground + 0.2);
        let size = 0.5 + 0.8 * r(2);
        let color = match bush % 5 {
            0 => Color::srgba(0.55, 0.22, 0.26, LEAF.alpha()),
            1 => Color::srgba(0.62, 0.52, 0.2, LEAF.alpha()),
            _ => LEAF,
        };
        ball(
            &mut work.lace,
            foot,
            Vec3::new(1.2, 0.8, 1.2) * size,
            7,
            color,
        );
    }
    for lamp in 0..6 {
        let foot = round(TAU * (lamp as f32 + 0.5) / 6.0, 0.62 * wide, ground);
        bar(&mut work.lace, foot, foot + 3.6 * Vec3::Y, 0.12, IRON);
        slab(
            &mut work.warm,
            Transform::from_translation(foot + 3.8 * Vec3::Y),
            Vec3::new(0.9, 0.3, 0.9),
            Color::WHITE,
        );
    }
    airlock(&mut work, wide);
    work
}

fn surface_of_glass(clear: &mut MeshBuilder, middle: Vec3, wide: f32) {
    let shell: Vec<(f32, f32)> = (0..=10)
        .map(|k| -0.1 + (FRAC_PI_2 + 0.1) * k as f32 / 10.0)
        .map(|up| (wide * 0.995 * up.cos(), wide * 0.995 * up.sin()))
        .collect();
    let at = Transform::from_translation(middle);
    lathe(clear, at, &shell, (40, 16), |_| Color::WHITE);
}

/// The tunnel to a garden's airlock, towards the road.
fn airlock(work: &mut Work, wide: f32) {
    let hull = &mut work.hull;
    let lying =
        |x: f32| Transform::from_xyz(x, 1.9, 0.0).with_rotation(Quat::from_rotation_z(-FRAC_PI_2));
    drum(
        hull,
        lying(wide - 1.0),
        &[
            (1.55, 0.0),
            (1.55, 2.2),
            (1.9, 2.2),
            (1.9, 2.7),
            (1.75, 2.7),
            (1.75, 3.2),
            (0.0, 3.2),
        ],
        24,
        |k| match k {
            1..=3 => FOIL,
            _ => WHITE,
        },
    );
    drum(
        hull,
        lying(wide + 2.2),
        &[(1.2, 0.0), (1.2, 0.08), (0.0, 0.1)],
        24,
        |_| DARK,
    );
    let ring: Vec<Vec3> = (0..=24)
        .map(|k| {
            let way = Vec2::from_angle(TAU * k as f32 / 24.0) * 1.3;
            Vec3::new(wide + 2.24, 1.9 + way.y, way.x)
        })
        .collect();
    tube(&mut work.cool, &ring, 0.09, 0.09, Color::WHITE);
    boxed(
        hull,
        Vec3::new(wide - 0.5, FOOTING, -2.2),
        Vec3::new(wide + 2.3, 0.35, 2.2),
        CONCRETE,
    );
    for side in [-1.0, 1.0] {
        let foot = Vec3::new(wide + 1.6, 0.35, side * 2.6);
        drum(
            hull,
            Transform::from_translation(foot),
            &[(0.55, 0.0), (0.55, 1.9), (0.3, 2.2), (0.0, 2.2)],
            16,
            |_| if side > 0.0 { ORANGE } else { FROST },
        );
    }
}

/// A rover, six wheels on their rockers, facing -Z: its cabin with its
/// windows, its load, its sheet of cells and its mast.
pub fn rover() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    for side in [-1.0, 1.0] {
        for z in [-2.35, 0.1, 2.35] {
            let hub = Vec3::new(side * 1.75, 0.72, z);
            let wheel = Transform::from_translation(hub)
                .with_rotation(Quat::from_rotation_z(-side * FRAC_PI_2));
            drum(
                hull,
                wheel,
                &[
                    (0.5, -0.3),
                    (0.66, -0.34),
                    (0.72, -0.2),
                    (0.72, 0.2),
                    (0.66, 0.34),
                    (0.5, 0.3),
                    (0.42, 0.12),
                    (0.16, 0.2),
                    (0.0, 0.26),
                ],
                22,
                |k| if k > 4 { STEEL } else { RUBBER },
            );
            for tread in 0..18 {
                let turn = TAU * tread as f32 / 18.0;
                let on = |up: f32| wheel.transform_point(round(turn, 0.73, up));
                bar(hull, on(-0.3), on(0.3), 0.06, IRON);
            }
            // (Its arm up to the rocker, a mudguard over it.)
            let knee = Vec3::new(side * 1.25, 1.35, 0.62 * z);
            bar(hull, hub - Vec3::X * side * 0.35, knee, 0.14, STEEL);
            let guard: Vec<Vec3> = (0..=6)
                .map(|k| {
                    let turn = PI * (0.18 + 0.64 * k as f32 / 6.0);
                    hub + Vec3::new(0.0, 0.92 * turn.sin(), 0.92 * turn.cos())
                })
                .collect();
            for ends in guard.windows(2) {
                hull.beam(ends[0], ends[1], 0.66, 0.05, ORANGE);
            }
        }
        bar(
            hull,
            Vec3::new(side * 1.25, 1.35, -1.6),
            Vec3::new(side * 1.25, 1.35, 1.6),
            0.2,
            STEEL,
        );
    }
    // Its bed, wrapped in foil, and its cabin, a capsule lying.
    slab(
        hull,
        Transform::from_xyz(0.0, 1.35, 0.1),
        Vec3::new(2.3, 0.5, 5.4),
        FOIL,
    );
    let lying = Transform::from_xyz(0.0, 2.55, 1.5)
        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
        .with_scale(Vec3::new(1.12, 1.0, 1.0));
    lathe(
        hull,
        lying,
        &[
            (0.0, -0.05),
            (0.7, 0.0),
            (1.05, 0.3),
            (1.05, 1.4),
            (1.05, 3.0),
            (1.05, 3.6),
            (0.8, 4.1),
            (0.0, 4.35),
        ],
        (28, 22),
        |v| {
            if (0.24..0.3).contains(&v) {
                ORANGE
            } else {
                WHITE
            }
        },
    );
    // Its windscreen: a band of glass round its nose, in its frame.
    for (from, to) in [(-1.0, -0.36), (-0.32, 0.32), (0.36, 1.0)] {
        let at = |across: f32, up: f32| {
            let turn = across * 1.05;
            let out = 1.0 - 0.34 * up;
            Vec3::new(
                1.2 * turn.sin() * out,
                2.68 + 0.62 * up,
                -1.72 - 0.84 * turn.cos() * out,
            )
        };
        let corner = |across: f32, up: f32| (at(across, up), Vec2::ZERO);
        let out = Vec3::new((from + to) * 0.5, 0.35, -1.0).normalize();
        hull.quad(
            [
                corner(from, 0.0),
                corner(to, 0.0),
                corner(to, 0.85),
                corner(from, 0.85),
            ],
            out,
            GLASS,
        );
        for up in [0.0, 0.85] {
            bar(hull, at(from, up), at(to, up), 0.08, DARK);
        }
        bar(hull, at(from, 0.0), at(from, 0.85), 0.08, DARK);
        bar(hull, at(to, 0.0), at(to, 0.85), 0.08, DARK);
    }
    for side in [-1.0, 1.0] {
        // Side windows, tanks, and its lamps.
        let window = Transform::from_xyz(side * 1.17, 2.8, 0.0)
            .with_rotation(Quat::from_rotation_z(-side * FRAC_PI_2));
        drum(
            hull,
            window,
            &[(0.34, 0.0), (0.34, 0.06), (0.26, 0.07), (0.0, 0.05)],
            16,
            |k| {
                if k == 2 { GLASS } else { DARK }
            },
        );
        let tank = Transform::from_xyz(side * 1.05, 1.86, 2.0)
            .with_rotation(Quat::from_rotation_x(-FRAC_PI_2));
        drum(
            hull,
            tank,
            &[(0.0, -0.8), (0.3, -0.65), (0.3, 0.65), (0.0, 0.8)],
            14,
            |_| FROST,
        );
        slab(
            hull,
            Transform::from_xyz(side * 0.8, 1.72, -2.82),
            Vec3::new(0.5, 0.36, 0.3),
            DARK,
        );
        slab(
            &mut work.cool,
            Transform::from_xyz(side * 0.8, 1.72, -2.98),
            Vec3::new(0.4, 0.26, 0.04),
            Color::WHITE,
        );
    }
    // A sheet of cells on its roof, its mast with its eyes, and its aerial.
    let sheet_at = Transform::from_xyz(0.0, 3.95, 0.9).with_rotation(Quat::from_rotation_x(0.12));
    slab(hull, sheet_at, Vec3::new(2.6, 0.07, 2.3), SOLAR);
    for (x, z) in [(-0.7, 0.2), (0.7, 0.2), (-0.7, 1.6), (0.7, 1.6)] {
        bar(
            hull,
            Vec3::new(x, 3.3, z),
            Vec3::new(x, 3.95, z),
            0.07,
            STEEL,
        );
    }
    let mast = Vec3::new(0.75, 3.3, -1.2);
    bar(hull, mast, mast + 1.3 * Vec3::Y, 0.1, STEEL);
    slab(
        hull,
        Transform::from_translation(mast + 1.4 * Vec3::Y),
        Vec3::new(0.7, 0.26, 0.3),
        DARK,
    );
    aerial(
        hull,
        Vec3::new(-0.7, 3.4, -0.5),
        0.5,
        Vec3::new(-0.4, 0.9, 0.3),
    );
    slab(
        &mut work.red,
        Transform::from_translation(mast + 1.62 * Vec3::Y),
        Vec3::splat(0.14),
        Color::WHITE,
    );
    work
}

/// A sheet of solar cells on its mast, 10 m along Z, leaning to +X.
pub fn sheet_of_cells() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    drum(
        hull,
        Transform::IDENTITY,
        &[
            (0.9, -2.0),
            (0.8, 0.3),
            (0.26, 0.35),
            (0.2, 3.9),
            (0.34, 4.0),
            (0.34, 4.4),
            (0.0, 4.5),
        ],
        16,
        |k| if k < 2 { CONCRETE } else { STEEL },
    );
    slab(
        hull,
        Transform::from_xyz(-0.4, 1.5, 0.0),
        Vec3::new(0.45, 0.9, 0.7),
        FOIL,
    );
    let leaning = Transform::from_xyz(0.0, 4.35, 0.0).with_rotation(Quat::from_rotation_z(-0.46));
    let on = |x: f32, y: f32, z: f32| leaning.transform_point(Vec3::new(x, y, z));
    bar(hull, on(0.0, -0.05, -5.3), on(0.0, -0.05, 5.3), 0.2, STEEL);
    for side in [-1.0, 1.0] {
        let middle = leaning * Transform::from_xyz(0.0, 0.14, side * 2.88);
        slab(hull, middle, Vec3::new(3.36, 0.07, 5.04), SOLAR);
        let under = leaning * Transform::from_xyz(0.0, 0.08, side * 2.88);
        slab(hull, under, Vec3::new(3.46, 0.07, 5.14), STEEL);
        for z in [0.9, 2.9, 4.9] {
            bar(
                hull,
                on(-1.6, 0.0, side * z),
                on(1.6, 0.0, side * z),
                0.09,
                STEEL,
            );
        }
    }
    work
}

/// A lander on its four legs, 7 m high, what is left of a landing: its
/// lower half in foil, the cabin on it, its ladder at -Z.
pub fn lander() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    let here = Transform::IDENTITY;
    drum(
        hull,
        here,
        &[
            (0.0, 1.7),
            (2.35, 1.7),
            (2.6, 2.0),
            (2.6, 3.4),
            (2.3, 3.7),
            (0.0, 3.7),
        ],
        8,
        |_| FOIL,
    );
    drum(
        hull,
        here,
        &[(0.95, 0.75), (0.45, 1.8), (0.4, 1.8), (0.9, 0.75)],
        24,
        |_| IRON,
    );
    for leg in 0..4 {
        let turn = TAU * (leg as f32 + 0.5) / 4.0 + PI / 4.0;
        let foot = round(turn, 4.5, 0.12);
        bar(hull, round(turn, 2.45, 3.3), foot, 0.2, FOIL);
        for side in [-0.34, 0.34] {
            bar(
                hull,
                round(turn + side, 2.5, 2.0),
                round(turn, 3.75, 1.35),
                0.12,
                STEEL,
            );
        }
        drum(
            hull,
            Transform::from_translation(foot),
            &[
                (0.45, -0.3),
                (0.62, -0.05),
                (0.62, 0.02),
                (0.15, 0.08),
                (0.0, 0.2),
            ],
            18,
            |_| STEEL,
        );
        if leg == 2 {
            for rung in 0..8 {
                let t = 0.12 + 0.72 * rung as f32 / 7.0;
                let at = foot.lerp(round(turn, 2.45, 3.3), t) + 0.18 * round(turn, 1.0, 0.0);
                let across = 0.3 * round(turn + FRAC_PI_2, 1.0, 0.0);
                bar(hull, at - across, at + across, 0.06, STEEL);
            }
        }
    }
    // The cabin: a drum lying, a face with two windows, tanks at its sides.
    let lying = Transform::from_xyz(0.0, 5.1, 1.3).with_rotation(Quat::from_rotation_x(-FRAC_PI_2));
    drum(
        hull,
        lying,
        &[
            (0.0, 0.0),
            (1.2, 0.0),
            (1.5, 0.3),
            (1.5, 2.3),
            (1.1, 2.9),
            (0.0, 2.9),
        ],
        12,
        |k| if k == 2 { GREY } else { DARK },
    );
    for side in [-1.0, 1.0] {
        ball(
            hull,
            Vec3::new(side * 1.95, 4.7, 0.2),
            Vec3::new(0.75, 0.85, 0.75),
            16,
            FOIL,
        );
        let x = side * 0.58;
        let corner = |a: f32, up: f32| (Vec3::new(x + side * a, 5.2 + up, -1.63), Vec2::ZERO);
        hull.triangle(
            [corner(-0.34, 0.3), corner(0.34, 0.36), corner(0.1, -0.4)],
            Vec3::NEG_Z,
            GLASS,
        );
        let jets = Vec3::new(side * 1.75, 5.5, 1.2);
        for way in [Vec3::X * side, Vec3::Y, Vec3::Z] {
            let nozzle = Transform::from_translation(jets + 0.12 * way)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, way));
            drum(
                hull,
                nozzle,
                &[(0.05, 0.0), (0.16, 0.3), (0.12, 0.3)],
                10,
                |_| IRON,
            );
        }
    }
    drum(
        hull,
        Transform::from_xyz(0.0, 6.4, 0.0),
        &[(0.75, 0.0), (0.6, 0.45), (0.45, 0.5), (0.0, 0.5)],
        18,
        |_| GREY,
    );
    aerial(
        hull,
        Vec3::new(0.9, 6.3, 0.6),
        0.5,
        Vec3::new(0.6, 0.7, -0.2),
    );
    bar(
        hull,
        Vec3::new(-0.8, 6.3, 0.5),
        Vec3::new(-0.8, 8.3, 0.5),
        0.05,
        STEEL,
    );
    work
}

/// How many shapes of boulder there are.
pub const BOULDERS: u32 = 5;

/// A boulder about 4 m across, cut and worn, stones that came off it round
/// its foot.
pub fn boulder(shape: u32) -> Work {
    let mut work = Work::default();
    let r = |k: u32| random01(shape * 37 + k + 9_001);
    let mut rock = |middle: Vec3, size: Vec3, sides: usize, seed: u32| {
        let r = |k: u32| random01(seed * 41 + k + 12_001);
        // Planes that cut a ball, and lumps on what is left.
        let cuts: Vec<(Vec3, f32)> = (0..13)
            .map(|k| {
                let way = Vec3::new(r(3 * k) - 0.5, r(3 * k + 1) - 0.42, r(3 * k + 2) - 0.5);
                (way.normalize_or(Vec3::Y), 0.7 + 0.24 * r(k + 60))
            })
            .collect();
        let far = |way: Vec3| {
            let cut = |(plane, at): &(Vec3, f32)| at / way.dot(*plane).max(0.05);
            let cut = cuts.iter().map(cut).fold(1.0_f32, f32::min);
            let lumps: f32 = (0..4)
                .map(|k| {
                    let of = 3.0 + 2.6 * k as f32;
                    let at = way * of + 9.0 * r(k + 90);
                    (at.x.sin() * at.y.cos() + at.z.sin() * at.x.cos()) / of
                })
                .sum();
            cut * (1.0 + 0.11 * lumps)
        };
        sheet(
            &mut work.hull,
            (sides, sides / 2),
            Vec2::ONE,
            |u, v| {
                let up = PI * (v - 0.5);
                let way = round(TAU * u, up.cos(), up.sin());
                middle + way * far(way) * size
            },
            |_, _| BASALT,
        );
    };
    rock(
        Vec3::Y * 0.75,
        Vec3::new(1.9 + 0.7 * r(0), 1.6 + 0.9 * r(1), 1.9 + 0.7 * r(2)),
        22,
        shape * 9,
    );
    for stone in 0..4 {
        let size = 0.22 + 0.4 * r(stone + 10);
        rock(
            round(
                TAU * r(stone + 20),
                2.3 + 1.0 * r(stone + 30),
                0.3 + 0.2 * size,
            ),
            Vec3::new(1.2, 0.85, 1.0) * size,
            10,
            shape * 9 + stone + 1,
        );
    }
    work
}

/// The station over the road: two modules lying across it, joined in a node
/// with its cupola, on a trestle at either side, its wings of cells beyond
/// them.
pub fn station() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    let span = ARCH_SPAN;
    let high = ARCH_HEIGHT + 2.6;
    for side in [-1.0, 1.0] {
        // Its foot, and the trestle on it: four legs, braced.
        let foot = side * (span + 2.2);
        boxed(
            hull,
            Vec3::new(foot - 2.4, -18.0, -3.2),
            Vec3::new(foot + 2.4, 0.9, 3.2),
            CONCRETE,
        );
        let top = side * (span - 0.4);
        let leg = |x: f32, z: f32, up: f32| {
            Vec3::new(
                (foot + x).lerp(top + 0.45 * x, up),
                0.9 + (high - 1.6) * up,
                z * (1.0 - 0.25 * up),
            )
        };
        for (x, z) in [(-1.6, -2.4), (1.6, -2.4), (1.6, 2.4), (-1.6, 2.4)] {
            bar(hull, leg(x, z, 0.0), leg(x, z, 1.0), 0.42, WHITE);
            slab(
                hull,
                Transform::from_translation(leg(x, z, 0.0)),
                Vec3::new(1.0, 0.7, 1.0),
                FOIL,
            );
        }
        for bay in 0..3 {
            let [low, up] = [bay, bay + 1].map(|k| k as f32 / 3.0);
            for z in [-2.4, 2.4] {
                bar(hull, leg(-1.6, z, up), leg(1.6, z, up), 0.2, STEEL);
                bar(hull, leg(-1.6, z, low), leg(1.6, z, up), 0.14, STEEL);
            }
            for x in [-1.6, 1.6] {
                bar(hull, leg(x, -2.4, up), leg(x, 2.4, up), 0.2, STEEL);
                bar(hull, leg(x, -2.4, low), leg(x, 2.4, up), 0.14, STEEL);
            }
        }
        // A line of light up its legs by the road.
        for z in [-2.4_f32, 2.4] {
            let off = Vec3::new(0.0, 0.0, z.signum() * 0.27);
            let inner = -1.6 * side;
            bar(
                &mut work.cool,
                leg(inner, z, 0.12) + off,
                leg(inner, z, 0.86) + off,
                0.12,
                Color::WHITE,
            );
        }
        // Its module, from the node out to the trestle's top and past it.
        let lying = Transform::from_xyz(side * 2.7, high, 0.0)
            .with_rotation(Quat::from_rotation_z(-side * FRAC_PI_2));
        let long = span - 2.0;
        drum(
            hull,
            lying,
            &[
                (1.5, 0.0),
                (1.5, 0.7),
                (2.25, 1.3),
                (2.45, 1.3),
                (2.45, 1.7),
                (2.25, 1.7),
                (2.25, 0.62 * long),
                (2.4, 0.62 * long),
                (2.4, 0.62 * long + 0.35),
                (2.25, 0.62 * long + 0.35),
                (2.25, long - 0.3),
                (1.5, long + 0.5),
                (0.0, long + 0.5),
            ],
            36,
            |k| match k {
                0 | 10 => FOIL,
                2..=4 | 6..=8 => STEEL,
                _ => WHITE,
            },
        );
        // Handrails and boxes along it, and its round windows.
        for turn in [0.6_f32, 2.2, 3.9, 5.5] {
            let on = |along: f32, out: f32| lying.transform_point(round(turn, out, along));
            bar(hull, on(2.4, 2.45), on(0.58 * long, 2.45), 0.07, FOIL);
            slab(
                hull,
                Transform::from_translation(on(0.75 * long, 2.3))
                    .with_rotation(lying.rotation * Quat::from_rotation_y(-turn)),
                Vec3::new(0.35, 1.9, 0.9),
                GREY,
            );
        }
        for (along, face) in [
            (3.2, -1.0),
            (5.6, -1.0),
            (8.0, -1.0),
            (3.2, 1.0),
            (5.6, 1.0),
            (8.0, 1.0),
        ] {
            let at = Transform::from_xyz(side * (2.7 + along), high + 0.45, face * 2.18)
                .with_rotation(Quat::from_rotation_x(face * FRAC_PI_2));
            drum(
                hull,
                at,
                &[(0.62, -0.2), (0.62, 0.14), (0.46, 0.14)],
                20,
                |_| STEEL,
            );
            drum(&mut work.warm, at, &[(0.46, 0.1), (0.0, 0.1)], 20, |_| {
                Color::WHITE
            });
        }
        // Its wings: a mast, and sheets of cells either side of it.
        let from = Vec3::new(side * (span + 1.0), high + 0.4, 0.0);
        let to = Vec3::new(side * (span + 15.5), high + 2.0, 0.0);
        lattice_along(hull, from, to);
        let lean = Quat::from_rotation_z((to.y - from.y) / (to.x - from.x));
        for part in 0..3 {
            let middle = from.lerp(to, 0.2 + 0.31 * part as f32);
            for z in [-2.55, 2.55] {
                let at = Transform::from_translation(middle + Vec3::Z * z)
                    .with_rotation(lean * Quat::from_rotation_x(0.24));
                slab(hull, at, Vec3::new(4.2, 0.08, 3.78), SOLAR);
                slab(
                    hull,
                    at.with_translation(at.translation - 0.06 * Vec3::Y),
                    Vec3::new(4.3, 0.08, 3.9),
                    STEEL,
                );
            }
        }
    }
    // The node, and its cupola under it, looking down on the road.
    drum(
        hull,
        Transform::from_xyz(0.0, high, 0.0),
        &[
            (0.0, -2.5),
            (1.9, -2.5),
            (2.75, -1.7),
            (2.75, 1.7),
            (1.9, 2.5),
            (1.2, 2.5),
            (1.2, 3.1),
            (0.0, 3.1),
        ],
        8,
        |k| match k {
            2 => WHITE,
            5 | 6 => STEEL,
            _ => GREY,
        },
    );
    for face in [-1.0, 1.0] {
        // Its bay window at either face, in its frame.
        let corner =
            |x: f32, y: f32, out: f32| (Vec3::new(x, high + y, face * (2.55 + out)), Vec2::ZERO);
        for x in [-0.62, 0.62] {
            work.warm.quad(
                [
                    corner(x - 0.5, -0.9, 0.05),
                    corner(x + 0.5, -0.9, 0.05),
                    corner(x + 0.5, 0.9, 0.05),
                    corner(x - 0.5, 0.9, 0.05),
                ],
                Vec3::Z * face,
                Color::WHITE,
            );
        }
        for x in [-1.2, 0.0, 1.2] {
            slab(
                hull,
                Transform::from_xyz(x, high, face * 2.62),
                Vec3::new(0.2, 2.2, 0.24),
                DARK,
            );
        }
        for y in [-1.05, 1.05] {
            slab(
                hull,
                Transform::from_xyz(0.0, high + y, face * 2.62),
                Vec3::new(2.6, 0.24, 0.24),
                DARK,
            );
        }
        // A line of light along its belly.
        let y = high - 2.36;
        for side in [-1.0, 1.0] {
            bar(
                &mut work.cool,
                Vec3::new(side * 4.4, y, face * 0.5),
                Vec3::new(side * (span - 1.8), y, face * 0.5),
                0.14,
                Color::WHITE,
            );
        }
    }
    for (x, tall) in [(-1.3, 6.0), (1.4, 4.6)] {
        let foot = Vec3::new(x, high + 2.4, 0.0);
        bar(hull, foot, foot + tall * Vec3::Y, 0.13, STEEL);
        slab(
            &mut work.red,
            Transform::from_translation(foot + (tall + 0.1) * Vec3::Y),
            Vec3::splat(0.34),
            Color::WHITE,
        );
    }
    aerial(
        hull,
        Vec3::new(6.2, high + 2.2, 0.0),
        1.1,
        Vec3::new(0.3, 0.9, 0.5),
    );
    aerial(
        hull,
        Vec3::new(-7.4, high + 2.2, 0.3),
        0.8,
        Vec3::new(-0.5, 0.8, -0.4),
    );
    work
}

/// A mast of lattice lying from `from` to `to`.
fn lattice_along(hull: &mut MeshBuilder, from: Vec3, to: Vec3) {
    let on = |t: f32, k: usize| {
        let off = [(0.35, 0.0), (-0.25, -0.35), (-0.25, 0.35)][k % 3];
        from.lerp(to, t) + Vec3::new(0.0, off.0, off.1)
    };
    for k in 0..3 {
        bar(hull, on(0.0, k), on(1.0, k), 0.1, FOIL);
        for bay in 0..9 {
            let [a, b] = [bay, bay + 1].map(|bay| bay as f32 / 9.0);
            bar(hull, on(a, k), on(b, k + 1), 0.06, FOIL);
        }
    }
}

/// What spans the road on the Earth in its place: a bridge of steel between
/// two towers, the pipes to the pads across it and floodlights under it.
pub fn bridge() -> Work {
    let mut work = Work::default();
    let hull = &mut work.hull;
    let span = ARCH_SPAN + 1.4;
    let (low, high) = (ARCH_HEIGHT, ARCH_HEIGHT + 3.0);
    for side in [-1.0, 1.0] {
        let foot = Vec3::new(side * span, 0.0, 0.0);
        boxed(
            hull,
            foot + Vec3::new(-1.9, -18.0, -2.4),
            foot + Vec3::new(1.9, 0.6, 2.4),
            CONCRETE,
        );
        let half = Vec2::new(1.1, 1.7);
        lattice(
            hull,
            foot + 0.6 * Vec3::Y,
            (half, half, high + 1.4),
            5,
            0.3,
            WHITE,
        );
        // A lift in it, and a cabin at its top.
        boxed(
            hull,
            foot + Vec3::new(-0.7, 0.6, -0.9),
            foot + Vec3::new(0.7, high + 1.2, 0.9),
            GREY,
        );
        slab(
            hull,
            Transform::from_translation(foot + Vec3::Y * (high + 2.6)),
            Vec3::new(3.4, 2.2, 4.4),
            WHITE,
        );
        slab(
            hull,
            Transform::from_translation(foot + Vec3::Y * (high + 3.8)),
            Vec3::new(3.9, 0.22, 4.9),
            STEEL,
        );
        for face in [-1.0, 1.0] {
            slab(
                &mut work.warm,
                Transform::from_translation(foot + Vec3::new(0.0, high + 2.8, face * 2.21)),
                Vec3::new(2.5, 0.9, 0.05),
                Color::WHITE,
            );
        }
        slab(
            &mut work.red,
            Transform::from_translation(foot + Vec3::Y * (high + 4.3)),
            Vec3::splat(0.4),
            Color::WHITE,
        );
    }
    // The trusses, a floor between them, and what lies on it.
    let reach = span - 1.0;
    let bays = 12;
    let at = |k: usize| -reach + 2.0 * reach * k as f32 / bays as f32;
    for z in [-1.7, 1.7] {
        for y in [low, high] {
            bar(
                hull,
                Vec3::new(-reach, y, z),
                Vec3::new(reach, y, z),
                0.3,
                RED_STEEL,
            );
        }
        for k in 0..bays {
            let (a, b) = (at(k), at(k + 1));
            let (from, to) = if k % 2 == 0 { (low, high) } else { (high, low) };
            bar(
                hull,
                Vec3::new(a, from, z),
                Vec3::new(b, to, z),
                0.16,
                RED_STEEL,
            );
            bar(
                hull,
                Vec3::new(b, low, z),
                Vec3::new(b, high, z),
                0.14,
                RED_STEEL,
            );
        }
    }
    slab(
        hull,
        Transform::from_xyz(0.0, low + 0.2, 0.0),
        Vec3::new(2.0 * reach, 0.14, 3.2),
        STEEL,
    );
    for k in 0..=bays {
        for y in [low, high] {
            bar(
                hull,
                Vec3::new(at(k), y, -1.7),
                Vec3::new(at(k), y, 1.7),
                0.14,
                RED_STEEL,
            );
        }
    }
    for (z, wide, color) in [(-0.95, 0.44, FROST), (0.0, 0.3, GREY), (0.8, 0.36, ORANGE)] {
        let pipe = Transform::from_xyz(-reach, low + 0.35 + wide, z)
            .with_rotation(Quat::from_rotation_z(-FRAC_PI_2));
        drum(hull, pipe, &[(wide, 0.0), (wide, 2.0 * reach)], 14, |_| {
            color
        });
        for k in 1..4 {
            let collar = Transform::from_xyz(-reach + 0.5 * reach * k as f32, low + 0.35 + wide, z)
                .with_rotation(Quat::from_rotation_z(-FRAC_PI_2));
            let out = wide + 0.1;
            drum(
                hull,
                collar,
                &[(wide, -0.2), (out, -0.2), (out, 0.2), (wide, 0.2)],
                14,
                |_| STEEL,
            );
        }
    }
    for x in [-7.5, -2.5, 2.5, 7.5] {
        for face in [-1.0, 1.0] {
            let lamp = Transform::from_xyz(x, low - 0.3, face * 1.9)
                .with_rotation(Quat::from_rotation_x(face * 0.5));
            slab(hull, lamp, Vec3::new(1.3, 0.3, 0.6), IRON);
            let under = lamp.transform_point(Vec3::NEG_Y * 0.17);
            slab(
                &mut work.warm,
                lamp.with_translation(under),
                Vec3::new(1.1, 0.05, 0.42),
                Color::WHITE,
            );
        }
    }
    work
}
