//! What Selva del Jaguar's city is carved with: the levels of its pyramids,
//! each a slope, a framed panel upright over it and a cornice; doorways with
//! columns and some depth; combs of stone the sky is seen through; the
//! feathered serpents down its stairs, the masks of the god of rain, the
//! jaguar's face; and what has grown on it and fallen off it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use super::kit::*;
use super::plants;
use crate::game::shapes::{Paint, curve, rope};
use motorust_engine::geometry::{fbm, random01};
use motorust_engine::world::quads::MeshBuilder;

pub fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x, y, z)
}

/// The four sides of what is `half` metres out each way about `on`: each
/// looking out along its +Z, how far it goes to either side, and how far out
/// it is. The first is +Z, then +X, -Z and -X.
fn sides(on: Transform, half: Vec2) -> [(Transform, f32, f32); 4] {
    [0, 1, 2, 3].map(|k| {
        let turned = on * Transform::from_rotation(Quat::from_rotation_y(k as f32 * FRAC_PI_2));
        let (across, out) = if k % 2 == 0 {
            (half.x, half.y)
        } else {
            (half.y, half.x)
        };
        (turned, across, out)
    })
}

/// Something round, `size` metres out each way about `on`, worn by the rain.
pub fn knob(mesh: &mut MeshBuilder, on: Transform, size: Vec3, sides: usize, color: Color) {
    let seed = 7.3 * (on.translation.x + on.translation.y) + size.x;
    sheet(
        mesh,
        (sides, (sides / 2).max(3)),
        Vec2::new(TAU * size.x, PI * size.y),
        |u, v| {
            let (round, up) = (TAU * u, PI * v);
            let out = Vec3::new(up.sin() * round.cos(), -up.cos(), up.sin() * round.sin());
            let place = Vec2::new(out.x * 1.7 + out.y, out.z * 1.7 - out.y) + seed;
            on.transform_point(out * size * (0.95 + 0.1 * fbm(place, 2)))
        },
        |_, _| color,
    );
}

/// A length of something round through `points`, from `thick` to `thin`
/// metres out.
pub fn cord(mesh: &mut MeshBuilder, points: &[Vec3], thick: f32, thin: f32, color: Color) {
    // (Told where no joint of the masonry's is.)
    let paint = Paint::new(color, Vec2::new(0.4, 0.2));
    let line = curve(points, 3 * (points.len() - 1));
    rope(mesh, &line, 7, |t| thick.lerp(thin, t), |_| paint);
}

/// A flat ring, `out` metres round `on`'s +Z, so wide and so deep.
fn ring(mesh: &mut MeshBuilder, on: Transform, out: f32, wide: f32, deep: f32, color: Color) {
    let laid = on * Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2));
    let (near, far) = (out - wide, out);
    let profile = [(far, -deep), (far, deep), (near, deep), (near, -deep)];
    drum(mesh, laid, &profile, 12, |_| color);
}

/// Which of a level's sides are carved: the first +Z, then +X, -Z and -X.
pub type Carved = [bool; 4];

/// A level of a pyramid standing on `on`, `half` metres out each way at its
/// foot and `rise` high: a slope, a panel upright over it with a row of
/// carvings, each its own, and a cornice in two steps. Its corners are set
/// in by `notch` metres, on its sides to -X and to +X.
pub fn level(
    mesh: &mut MeshBuilder,
    on: Transform,
    half: Vec2,
    rise: f32,
    notch: [f32; 2],
    (color, carved, seed): (Color, Carved, u32),
) {
    // Its section: how far in and how high, piece by piece.
    let pieces = [
        (0.0, 0.32, 0.0, 0.40, color),
        (0.14, 0.14, 0.40, 0.47, WHITE_STONE),
        (0.46, 0.46, 0.47, 0.82, color),
        (0.24, 0.24, 0.82, 0.90, STONE),
        (0.05, 0.10, 0.90, 1.0, WHITE_STONE),
    ];
    for (foot, top, low, high, color) in pieces {
        let up = on * at(0.0, low * rise, 0.0);
        let tall = (high - low) * rise;
        let deep = notch[0].max(notch[1]);
        let whole = half - Vec2::new(0.0, deep);
        battered(mesh, up, whole - foot, whole - top, tall, color);
        if deep > 0.0 {
            let aside = up * at((notch[0] - notch[1]) / 2.0, 0.0, 0.0);
            let whole = half - Vec2::new((notch[0] + notch[1]) / 2.0, 0.0);
            battered(mesh, aside, whole - foot, whole - top, tall, color);
        }
    }
    // The carvings, on the panel.
    let (low, high) = (0.49 * rise, 0.80 * rise);
    let tall = high - low;
    let deep = notch[0].max(notch[1]);
    for (side, (face, across, out)) in sides(on, half).into_iter().enumerate() {
        if !carved[side] {
            continue;
        }
        let across = across - deep - 0.7;
        let count = (2.0 * across / (2.9 * tall)).floor().max(1.0);
        for k in 0..count as u32 {
            let x = across * ((2.0 * k as f32 + 1.0) / count - 1.0);
            let here = face * at(x, (low + high) / 2.0, out - 0.46);
            // Here and there one has fallen out.
            let sign = random01(seed + 31 * k + 7 * side as u32);
            if sign > 0.9 {
                continue;
            }
            if (k + seed) % 3 == 0 {
                ring(mesh, here, 0.46 * tall, 0.16 * tall, 0.13, STONE);
                let boss = Vec3::new(0.2, 0.2, 0.22) * tall;
                knob(mesh, here, boss, 7, RED_RELIEF);
            } else {
                let size = Vec3::new(1.7 * tall, 0.9 * tall, 0.18);
                slab(mesh, here, size, RED_RELIEF);
                // Its frame.
                for way in [-1.0, 1.0] {
                    let post = here * at(way * (0.85 * tall + 0.06), 0.0, 0.03);
                    slab(mesh, post, Vec3::new(0.14, tall, 0.26), WHITE_STONE);
                }
            }
        }
    }
}

/// Steps up from `foot` to `top` (the middle of the lowest's front edge and
/// of the highest's), `wide` metres across, a serpent of stone down either
/// side of them, its head at their foot, and carved stones up their middle.
pub fn stairs(mesh: &mut MeshBuilder, foot: Vec3, top: Vec3, wide: f32, steps: usize) {
    let on = (top - foot).with_y(0.0);
    let deep = on.length() / steps as f32;
    let turned = Quat::from_rotation_y(on.x.atan2(on.z));
    let rise = (top.y - foot.y) / steps as f32;
    let step = |k: f32| foot + on * (k / steps as f32) + Vec3::Y * rise * (k - 0.5);
    for k in 0..steps {
        // (Down into the one before it, no further: the rest is hidden.)
        let size = Vec3::new(wide, 2.0 * rise, deep * 1.02);
        let here = Transform::from_translation(step(k as f32 + 0.5) + Vec3::Y * rise * 0.5)
            .with_rotation(turned);
        let here = here * at(0.0, -rise * 0.5, 0.0);
        // Worn, each a little its own way.
        let worn = 0.05 * (random01(k as u32 * 13 + steps as u32) - 0.5);
        slab(mesh, here * at(0.0, 0.0, worn), size, WHITE_STONE);
        // Up the middle, a carved block every few steps.
        if k % 7 == 5 && wide > 3.5 {
            let block = here * at(0.0, rise * 0.9, -0.1);
            slab(
                mesh,
                block,
                Vec3::new(0.24 * wide, rise * 2.4, 1.2 * deep),
                RED_RELIEF,
            );
        }
    }
    let ahead = on.normalize_or(Vec3::Z);
    let thick = (0.13 * wide).clamp(0.55, 1.0);
    for side in [-1.0, 1.0] {
        let out = turned * Vec3::X * side * (wide / 2.0 + 0.5 * thick);
        let up = Vec3::Y * (rise + 0.35);
        let (a, b) = (foot + out, top + out);
        mesh.beam(a + up - ahead * 0.4, b + up, thick, thick + 0.1, STONE);
        // Its body along the top of that, in links as its scales go.
        let links = ((b - a).length() / 1.5).round() as usize;
        let lies = |t: f32| a.lerp(b, t) + up + Vec3::Y * (0.5 * thick + 0.05);
        for k in 0..links {
            let (from, to) = (
                lies(k as f32 / links as f32),
                lies((k as f32 + 0.86) / links as f32),
            );
            mesh.beam(from, to, 0.62 * thick, 0.3, RELIEF);
        }
        let head = Transform::from_translation(a - ahead * 0.7 + Vec3::Y * (0.55 * thick + 0.2))
            .with_rotation(turned * Quat::from_rotation_y(PI))
            .with_scale(Vec3::splat(1.05 * thick));
        mesh.join(serpent(), head);
    }
}

/// The feathered serpent's head, looking to +Z, its jaws open: about two
/// metres long and one across.
fn serpent() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let v = Vec3::new;
    slab(&mut mesh, at(0.0, -0.75, 0.1), v(1.2, 0.9, 1.7), STONE);
    knob(&mut mesh, at(0.0, 0.35, 0.0), v(0.58, 0.5, 0.75), 12, WORN);
    // The snout, turned up at its end, and the jaw.
    cord(
        &mut mesh,
        &[
            v(0.0, 0.42, 0.3),
            v(0.0, 0.42, 0.9),
            v(0.0, 0.62, 1.35),
            v(0.0, 0.88, 1.36),
        ],
        0.42,
        0.16,
        WORN,
    );
    cord(
        &mut mesh,
        &[v(0.0, -0.1, 0.1), v(0.0, -0.22, 0.7), v(0.0, -0.12, 1.3)],
        0.4,
        0.2,
        WORN,
    );
    knob(&mut mesh, at(0.0, 0.1, 0.55), v(0.34, 0.2, 0.5), 8, SHADE);
    // Its tongue, in two at its end.
    for way in [-1.0, 1.0] {
        cord(
            &mut mesh,
            &[
                v(0.0, 0.04, 0.7),
                v(0.0, 0.0, 1.35),
                v(way * 0.16, -0.12, 1.75),
            ],
            0.1,
            0.05,
            FADED_RED,
        );
        knob(
            &mut mesh,
            at(way * 0.42, 0.62, 0.32),
            v(0.2, 0.2, 0.22),
            9,
            WHITE_STONE,
        );
        knob(
            &mut mesh,
            at(way * 0.53, 0.63, 0.38),
            v(0.11, 0.12, 0.12),
            7,
            OBSIDIAN,
        );
        cord(
            &mut mesh,
            &[
                v(way * 0.3, 0.86, 0.1),
                v(way * 0.48, 0.88, 0.4),
                v(way * 0.4, 0.72, 0.65),
            ],
            0.09,
            0.05,
            WORN,
        );
        for (z, long) in [(1.12, 0.36), (0.86, 0.22)] {
            cord(
                &mut mesh,
                &[v(way * 0.25, 0.26, z), v(way * 0.27, 0.26 - long, z - 0.08)],
                0.075,
                0.02,
                BONE,
            );
        }
    }
    // Its feathers, a ruff of them behind the head.
    for k in 0..9 {
        let turn = PI * (k as f32 / 8.0 * 1.3 - 0.15);
        let way = v(turn.cos(), turn.sin(), 0.0);
        let color = if k % 2 == 0 { WORN } else { FADED_RED };
        cord(
            &mut mesh,
            &[
                way * 0.4 + v(0.0, 0.3, -0.35),
                way * 0.85 + v(0.0, 0.3, -0.5),
                way * 1.08 + v(0.0, 0.3, -0.85),
            ],
            0.17,
            0.07,
            color,
        );
    }
    mesh
}

/// The mask of the god of rain, two metres across, looking to +Z: his long
/// curled nose, round eyes, ear plugs and teeth.
pub fn rain() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let v = Vec3::new;
    slab(&mut mesh, at(0.0, 0.0, 0.0), v(2.3, 1.5, 0.3), RED_RELIEF);
    slab(
        &mut mesh,
        at(0.0, 0.68, 0.14),
        v(1.7, 0.2, 0.3),
        WHITE_STONE,
    );
    slab(&mut mesh, at(0.0, -0.42, 0.14), v(1.2, 0.3, 0.24), SHADE);
    cord(
        &mut mesh,
        &[
            v(0.0, 0.3, 0.15),
            v(0.0, 0.25, 0.55),
            v(0.0, -0.1, 0.8),
            v(0.0, -0.25, 0.62),
        ],
        0.17,
        0.1,
        WHITE_STONE,
    );
    for side in [-1.0, 1.0] {
        ring(
            &mut mesh,
            at(side * 0.5, 0.22, 0.18),
            0.3,
            0.1,
            0.1,
            WHITE_STONE,
        );
        knob(
            &mut mesh,
            at(side * 0.5, 0.22, 0.14),
            v(0.17, 0.17, 0.17),
            7,
            STONE,
        );
        ring(
            &mut mesh,
            at(side * 1.0, 0.0, 0.18),
            0.24,
            0.12,
            0.12,
            STONE,
        );
        for k in 0..2 {
            slab(
                &mut mesh,
                at(side * (0.16 + 0.27 * k as f32), -0.36, 0.26),
                v(0.17, 0.3, 0.12),
                WHITE_STONE,
            );
        }
    }
    mesh
}

/// The jaguar's face, seven metres tall on its wall of stone, looking to +Z:
/// its mouth open on its fangs, its eyes of jade, spots of obsidian on its
/// brow, and a king's headdress of feathers over it.
pub fn jaguar() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let v = Vec3::new;
    let wall = at(0.0, -3.0, -1.7);
    level(
        &mut mesh,
        wall,
        Vec2::new(4.5, 0.95),
        3.6,
        [0.0; 2],
        (STONE, [false; 4], 3),
    );
    battered(
        &mut mesh,
        at(0.0, 0.6, -1.75),
        Vec2::new(4.3, 0.7),
        Vec2::new(4.1, 0.6),
        5.8,
        STONE,
    );
    battered(
        &mut mesh,
        at(0.0, 6.4, -1.75),
        Vec2::new(4.4, 0.85),
        Vec2::new(4.5, 0.9),
        0.35,
        WHITE_STONE,
    );
    battered(
        &mut mesh,
        at(0.0, 6.75, -1.75),
        Vec2::new(4.6, 1.0),
        Vec2::new(4.6, 1.0),
        0.3,
        STONE,
    );
    // His feathers, long ones and short ones by turns, out from behind.
    for k in 0..15 {
        let turn = PI * (k as f32 + 0.5) / 15.0;
        let way = v(turn.cos(), 1.05 * turn.sin(), 0.0);
        let long = if k % 2 == 0 { 4.5 } else { 3.9 };
        let from = v(0.0, 3.9, -0.95);
        let color = [FADED_BLUE, FADED_RED, WORN][k % 3];
        cord(
            &mut mesh,
            &[
                from + way * 2.1,
                from + way * 0.82 * long + Vec3::Z * 0.25,
                from + way * long - Vec3::Z * 0.1,
            ],
            0.34,
            0.16,
            color,
        );
    }
    // The skull, the brow, the cheeks.
    let skull = (v(0.0, 3.75, -0.55), v(2.45, 2.35, 1.5));
    knob(
        &mut mesh,
        Transform::from_translation(skull.0),
        skull.1,
        20,
        OCHRE,
    );
    cord(
        &mut mesh,
        &[v(0.0, 5.0, 0.85), v(0.0, 4.35, 1.2), v(0.0, 3.6, 1.6)],
        0.52,
        0.46,
        OCHRE,
    );
    // Its muzzle, its nose, the dark of its mouth and its jaw.
    knob(
        &mut mesh,
        at(0.0, 2.05, 0.35),
        v(1.5, 0.95, 1.05),
        14,
        SHADE,
    );
    knob(&mut mesh, at(0.0, 3.3, 1.72), v(0.62, 0.36, 0.34), 10, SOOT);
    knob(&mut mesh, at(0.0, 1.1, 0.5), v(1.45, 0.5, 1.15), 14, OCHRE);
    knob(
        &mut mesh,
        at(0.0, 1.55, 0.85),
        v(0.62, 0.2, 0.85),
        10,
        FADED_RED,
    );
    for side in [-1.0, 1.0] {
        knob(
            &mut mesh,
            at(side * 0.68, 2.85, 1.15),
            v(0.95, 0.68, 0.85),
            14,
            WORN,
        );
        knob(
            &mut mesh,
            at(side * 1.75, 2.6, 0.25),
            v(0.85, 1.1, 0.8),
            12,
            OCHRE,
        );
        // The eye deep in its socket, a heavy lid over it and one under it.
        let eye = at(side * 1.15, 3.98, 0.62);
        knob(&mut mesh, eye, v(0.72, 0.46, 0.42), 12, SOOT);
        knob(
            &mut mesh,
            eye * at(0.0, -0.02, 0.2),
            v(0.4, 0.3, 0.3),
            12,
            JADE,
        );
        knob(
            &mut mesh,
            eye * at(0.0, -0.02, 0.38),
            v(0.08, 0.2, 0.15),
            7,
            OBSIDIAN,
        );
        for (inner, middle, outer, thick) in [(4.05, 4.42, 4.3, 0.34), (3.62, 3.55, 3.85, 0.18)] {
            cord(
                &mut mesh,
                &[
                    v(side * 0.5, inner, 1.2),
                    v(side * 1.15, middle, 1.12),
                    v(side * 2.0, outer, 0.45),
                ],
                thick,
                0.6 * thick,
                OCHRE,
            );
        }
        // Its ear.
        knob(
            &mut mesh,
            at(side * 1.85, 5.75, -0.5),
            v(0.72, 0.85, 0.42),
            12,
            OCHRE,
        );
        knob(
            &mut mesh,
            at(side * 1.85, 5.7, -0.24),
            v(0.42, 0.52, 0.28),
            9,
            SHADE,
        );
        // Fangs, above and below, and the teeth between them.
        cord(
            &mut mesh,
            &[
                v(side * 0.82, 2.55, 1.5),
                v(side * 0.86, 2.0, 1.62),
                v(side * 0.78, 1.35, 1.5),
            ],
            0.21,
            0.04,
            BONE,
        );
        cord(
            &mut mesh,
            &[
                v(side * 1.08, 1.35, 1.1),
                v(side * 1.12, 1.85, 1.2),
                v(side * 1.06, 2.25, 1.1),
            ],
            0.16,
            0.04,
            BONE,
        );
        for tooth in 0..2 {
            let x = side * (0.17 + 0.3 * tooth as f32);
            knob(&mut mesh, at(x, 2.28, 1.68), v(0.13, 0.24, 0.12), 6, BONE);
            knob(&mut mesh, at(x, 1.55, 1.52), v(0.12, 0.19, 0.11), 6, BONE);
        }
        // Whiskers, cut in its cheeks.
        for k in 0..3 {
            let y = 2.95 - 0.28 * k as f32;
            cord(
                &mut mesh,
                &[
                    v(side * 1.1, y, 1.85),
                    v(side * 1.75, y + 0.05, 1.35),
                    v(side * 2.35, y + 0.22 - 0.1 * k as f32, 0.75),
                ],
                0.07,
                0.04,
                WHITE_STONE,
            );
        }
        // Its ear plugs, great wheels of stone with jade in them.
        let plug = at(side * 3.15, 2.9, -0.55);
        ring(&mut mesh, plug, 0.85, 0.3, 0.28, WHITE_STONE);
        knob(&mut mesh, plug, v(0.4, 0.4, 0.34), 9, JADE);
        cord(
            &mut mesh,
            &[
                v(side * 3.15, 2.1, -0.4),
                v(side * 3.2, 1.3, -0.3),
                v(side * 3.1, 0.7, -0.3),
            ],
            0.28,
            0.2,
            RELIEF,
        );
        // The spots on its brow and its cheeks, lying on the skull.
        for (x, y, big) in [
            (0.55, 5.35, 0.27),
            (1.25, 5.15, 0.24),
            (0.85, 5.75, 0.2),
            (1.95, 4.75, 0.2),
            (2.15, 3.6, 0.22),
            (2.0, 3.05, 0.18),
        ] {
            let from = v(side * x, y, 0.0) - skull.0;
            let flat = Vec2::new(from.x / skull.1.x, from.y / skull.1.y).length_squared();
            let z = skull.0.z + skull.1.z * (1.0 - flat.min(0.96)).sqrt();
            let here = v(side * x, y, z);
            let out = ((here - skull.0) / (skull.1 * skull.1)).normalize();
            let lies = Transform::from_translation(here)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, out));
            knob(&mut mesh, lies, v(big, 0.8 * big, 0.06), 7, SOOT);
        }
    }
    mesh
}

/// A shrine, `size` metres each way, its doorways to +Z, `doors` of them
/// with columns between: walls some metres deep, masks of the god of rain
/// along its frieze, and its comb of stone over it.
pub fn shrine(mesh: &mut MeshBuilder, on: Transform, size: Vec3, doors: usize) {
    let half = size.xz() / 2.0;
    battered(mesh, on, half + 0.6, half + 0.5, 0.25, STONE);
    battered(
        mesh,
        on * at(0.0, 0.25, 0.0),
        half + 0.35,
        half + 0.3,
        0.25,
        WHITE_STONE,
    );
    hall(
        mesh,
        on * at(0.0, 0.5, 0.0),
        size,
        doors,
        (STUCCO, RED_RELIEF),
    );
    let comb_on = on * at(0.0, 0.5 + size.y, -half.y * 0.2);
    comb(mesh, comb_on, half.x * 0.84, size.y * 1.05);
}

/// A house of stone standing on `on`: its walls, its doorways to +Z with
/// columns in them, a frieze between two mouldings with masks along it, and
/// a flat roof.
pub fn hall(
    mesh: &mut MeshBuilder,
    on: Transform,
    size: Vec3,
    doors: usize,
    (wall, frieze): (Color, Color),
) {
    let half = size.xz() / 2.0;
    let (tall, porch) = (size.y * 0.58, (0.28 * size.z).clamp(1.0, 1.9));
    // The body, set back behind its porch, dark as rooms are.
    let back = on * at(0.0, 0.0, -porch / 2.0);
    battered(
        mesh,
        back,
        half - Vec2::new(0.0, porch / 2.0),
        half - Vec2::new(0.0, porch / 2.0),
        tall,
        wall,
    );
    let dark = on * at(0.0, tall / 2.0, half.y - porch + 0.02);
    slab(mesh, dark, Vec3::new(size.x - 1.2, tall, 0.06), SHADE);
    // Its piers, and in each wide doorway two columns.
    let pitch = size.x / doors as f32;
    let pier = (pitch * 0.42).min(1.5);
    for k in 0..=doors {
        let x = (k as f32 * pitch - half.x).clamp(pier / 2.0 - half.x, half.x - pier / 2.0);
        let here = on * at(x, tall / 2.0, half.y - porch / 2.0);
        slab(mesh, here, Vec3::new(pier, tall, porch), wall);
        // A king on each, in low relief, on a plinth.
        let front = on * at(x, 0.0, half.y);
        slab(
            mesh,
            front * at(0.0, 0.24, 0.0),
            Vec3::new(pier + 0.14, 0.48, 0.2),
            WHITE_STONE,
        );
        slab(
            mesh,
            front * at(0.0, 0.55 * tall, 0.0),
            Vec3::new(0.6 * pier, 0.6 * tall, 0.12),
            RELIEF,
        );
    }
    for k in 0..doors {
        let x = (k as f32 + 0.5) * pitch - half.x;
        let open = pitch - pier;
        if open > 1.5 {
            for way in [-1.0, 1.0] {
                let foot = on * at(x + way * open / 6.0, 0.0, half.y - 0.45);
                let profile = [
                    (0.3, 0.0),
                    (0.3, 0.22),
                    (0.2, 0.26),
                    (0.19, tall - 0.4),
                    (0.32, tall - 0.3),
                    (0.32, tall),
                ];
                drum(mesh, foot, &profile, 9, |k| {
                    if k == 2 { CREAM } else { WHITE_STONE }
                });
            }
        }
        // The lintel, of sapodilla wood.
        let over = on * at(x, tall - 0.14, half.y - 0.3);
        slab(mesh, over, Vec3::new(open + 0.3, 0.28, 0.66), WOOD);
    }
    // The frieze, between its mouldings.
    let high = size.y - tall;
    for (y, thick, out) in [
        (tall, 0.13, 0.32),
        (tall + 0.13 * high, 0.1, 0.18),
        (tall + 0.84 * high, 0.1, 0.3),
        (tall + 0.93 * high, 0.14, 0.48),
    ] {
        let foot = half + out;
        battered(
            mesh,
            on * at(0.0, y, 0.0),
            foot,
            foot + 0.06,
            thick * high.max(1.4),
            WHITE_STONE,
        );
    }
    battered(
        mesh,
        on * at(0.0, tall, 0.0),
        half + 0.1,
        half - 0.05,
        high,
        frieze,
    );
    for (side, (face, across, out)) in sides(on, half).into_iter().enumerate() {
        let scale = 0.42 * high;
        let count = ((2.0 * across) / (3.4 * scale)).floor().max(1.0) as usize;
        for k in 0..count {
            let x = across * ((2.0 * k as f32 + 1.0) / count as f32 - 1.0);
            let here = face * at(x, tall + 0.5 * high, out + 0.08);
            // The masks to its front; elsewhere, little columns in a row.
            if side == 0 && (k % 2 == 0 || count < 3) {
                mesh.join(rain(), here.with_scale(Vec3::splat(scale)));
            } else {
                for n in 0..4 {
                    let x = (n as f32 - 1.5) * 0.66 * scale;
                    let foot = here * at(x, -0.32 * high, 0.0);
                    drum(
                        mesh,
                        foot,
                        &[(0.22 * scale, 0.0), (0.22 * scale, 0.62 * high)],
                        6,
                        |_| STONE,
                    );
                }
            }
        }
    }
}

/// A comb of stone, `half` metres to either side and `tall`: a lattice in
/// three storeys, each in from the one under it, that the sky is seen
/// through, a god seated in the middle of it.
pub fn comb(mesh: &mut MeshBuilder, on: Transform, half: f32, tall: f32) {
    const STOREYS: usize = 3;
    let rise = tall / STOREYS as f32;
    slab(
        mesh,
        on * at(0.0, 0.2, 0.0),
        Vec3::new(2.0 * half + 0.4, 0.4, 1.6),
        STONE,
    );
    for storey in 0..STOREYS {
        let wide = half * (1.0 - 0.17 * storey as f32);
        let low = 0.4 + storey as f32 * rise;
        let posts = (5 - storey).max(3) + (half > 6.0) as usize * 3;
        let thick = 0.42 * wide / posts as f32;
        for k in 0..=posts {
            let x = wide * (2.0 * k as f32 / posts as f32 - 1.0);
            let x = x.clamp(thick - wide, wide - thick);
            let post = on * at(x, low, 0.0);
            let foot = Vec2::new(thick, 0.42 - 0.06 * storey as f32);
            battered(
                mesh,
                post,
                foot,
                foot * Vec2::new(0.92, 0.95),
                0.78 * rise,
                RELIEF,
            );
        }
        let beam = on * at(0.0, low + 0.84 * rise, 0.0);
        slab(
            mesh,
            beam,
            Vec3::new(2.0 * wide + 0.2, 0.2 * rise, 0.95 - 0.1 * storey as f32),
            STONE,
        );
        slab(
            mesh,
            beam * at(0.0, 0.11 * rise, 0.0),
            Vec3::new(2.0 * wide + 0.5, 0.07 * rise, 1.1 - 0.1 * storey as f32),
            WHITE_STONE,
        );
        // Teeth on what each leaves uncovered of the one under it.
        for way in [-1.0, 1.0] {
            let tooth = on * at(way * (wide - 0.3), low + 0.95 * rise, 0.0);
            battered(
                mesh,
                tooth,
                Vec2::new(0.24, 0.3),
                Vec2::new(0.1, 0.16),
                0.32 * rise,
                STONE,
            );
        }
    }
    let god = on * at(0.0, 0.4, 0.5).with_scale(Vec3::splat(0.21 * tall));
    mesh.join(king(), god);
}

/// A king in his headdress, seated, three metres tall and in half relief,
/// looking to +Z.
pub fn king() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let v = Vec3::new;
    // His legs crossed, his body, his arms on his knees.
    cord(
        &mut mesh,
        &[v(-0.85, 0.3, 0.0), v(0.0, 0.18, 0.28), v(0.85, 0.3, 0.0)],
        0.24,
        0.24,
        WORN,
    );
    knob(&mut mesh, at(0.0, 0.95, 0.0), v(0.52, 0.72, 0.3), 10, WORN);
    knob(&mut mesh, at(0.0, 1.95, 0.08), v(0.33, 0.4, 0.3), 10, WORN);
    cord(
        &mut mesh,
        &[v(0.0, 2.12, 0.34), v(0.0, 1.95, 0.44), v(0.0, 1.86, 0.36)],
        0.06,
        0.08,
        WORN,
    );
    slab(&mut mesh, at(0.0, 1.76, 0.33), v(0.24, 0.06, 0.08), SHADE);
    for side in [-1.0, 1.0] {
        cord(
            &mut mesh,
            &[
                v(side * 0.5, 1.45, 0.0),
                v(side * 0.8, 0.95, 0.14),
                v(side * 0.45, 0.5, 0.35),
            ],
            0.17,
            0.12,
            WORN,
        );
        slab(
            &mut mesh,
            at(side * 0.14, 2.02, 0.35),
            v(0.12, 0.06, 0.06),
            SOOT,
        );
        knob(
            &mut mesh,
            at(side * 0.42, 1.9, 0.08),
            v(0.15, 0.17, 0.12),
            7,
            FADED_BLUE,
        );
    }
    // His collar of jade, and his headdress.
    cord(
        &mut mesh,
        &[v(-0.42, 1.52, 0.12), v(0.0, 1.3, 0.32), v(0.42, 1.52, 0.12)],
        0.11,
        0.11,
        FADED_BLUE,
    );
    slab(&mut mesh, at(0.0, 2.42, 0.1), v(0.86, 0.3, 0.4), WORN);
    for k in 0..7 {
        let turn = PI * (k as f32 + 1.0) / 8.0;
        let way = v(turn.cos(), turn.sin(), 0.0);
        let color = [WORN, FADED_RED, FADED_BLUE][k % 3];
        cord(
            &mut mesh,
            &[
                v(0.0, 2.35, 0.0) + way * 0.35,
                v(0.0, 2.35, -0.05) + way * 0.75,
                v(0.0, 2.35, -0.15) + way * 1.05,
            ],
            0.12,
            0.05,
            color,
        );
    }
    mesh
}

/// What grows on the edges of a level `half` metres out each way about `on`:
/// one in so many metres, some of it hanging down over the side.
pub fn overgrown(mesh: &mut MeshBuilder, on: Transform, half: Vec2, every: f32, seed: u32) {
    for (side, (face, across, out)) in sides(on, half).into_iter().enumerate() {
        for k in 0..(2.0 * across / every) as u32 {
            let random = |n: u32| random01(seed + 101 * side as u32 + 17 * k + n);
            if random(0) < 0.35 {
                continue;
            }
            let x = -across + (k as f32 + random(1)) * every;
            let here = face.transform_point(Vec3::new(x, 0.0, out - 0.35 - 0.5 * random(2)));
            let size = 0.45 + 0.75 * random(3);
            plants::tuft(mesh, here, size, seed + 50 * k + side as u32);
            if random(4) < 0.4 {
                let edge = face.transform_point(Vec3::new(x, 0.05, out + 0.12));
                plants::creeper(mesh, edge, 1.2 + 2.6 * random(5), seed + 60 * k);
            }
        }
    }
}

/// Blocks fallen about the foot of what is `half` metres out each way.
pub fn fallen(mesh: &mut MeshBuilder, on: Transform, half: Vec2, count: u32, seed: u32) {
    for k in 0..count {
        let random = |n: u32| random01(seed + 23 * k + n);
        let (face, across, out) = sides(on, half)[(random(0) * 3.99) as usize];
        let size = Vec3::new(
            0.5 + 0.8 * random(1),
            0.35 + 0.35 * random(2),
            0.45 + 0.4 * random(3),
        );
        let place = Vec3::new(
            across * (2.0 * random(4) - 1.0),
            0.1 * size.y,
            out + 0.5 + 1.5 * random(5),
        );
        let lies = Quat::from_euler(
            EulerRot::YXZ,
            TAU * random(6),
            0.5 * (random(7) - 0.5),
            0.6 * (random(8) - 0.5),
        );
        let color = [STONE, DARK_STONE, WHITE_STONE, RELIEF][k as usize % 4];
        slab(
            mesh,
            face * Transform::from_translation(place).with_rotation(lies),
            size,
            color,
        );
    }
}
