//! The shop's room: its walls, with a painted land of hills and clouds
//! standing round the top of the shelves; the lamps hanging in their rows
//! (where `shop.wgsl` has them shine in what is polished); and, over them,
//! in the dark, the joists, the ducts and the pipes of its ceiling.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

use super::kit::{
    self, DARK, GRAPHITE, LAMP, LAMP_HALF, LAMPS_EVERY, LAMPS_UP, PAINT, STEEL, Shop,
};
use super::shelves::{WALL_SHELF_DEPTH, orb};
use super::{TowerKind, ToyStore, y};
use crate::game::shopfront::GLASS_TOP;
use crate::game::space::kit::{bar, boxed, drum};

/// How high the painted land's foot and its top are over the floor (m), and
/// how far in from the walls it stands.
const LAND: (f32, f32) = (45.5, 60.0);
const LAND_IN: f32 = WALL_SHELF_DEPTH - 2.0;

/// The room of `store`: what is to cast no shadow, for the light to come in
/// from over it.
pub fn room(shop: &mut Shop, store: &ToyStore) {
    walls(shop, store);
    land(shop, store);
    lamps(shop, store);
    overhead(shop, store);
}

/// The walls of the room, from corner to corner, each with the way in off it.
fn sides(store: &ToyStore, inset: f32) -> [(Vec2, Vec2, Vec2); 4] {
    let (min, max) = (store.room.0 + inset, store.room.1 - inset);
    [
        (min, Vec2::new(max.x, min.y), Vec2::Y),
        (Vec2::new(max.x, min.y), max, Vec2::NEG_X),
        (max, Vec2::new(min.x, max.y), Vec2::NEG_Y),
        (Vec2::new(min.x, max.y), min, Vec2::X),
    ]
}

/// A piece of wall from `a` to `b`, from `low` to `high` over the floor, of
/// `foot`'s colour at its foot and `top`'s at its top.
fn wall(
    shop: &mut Shop,
    (a, b, inward): (Vec2, Vec2, Vec2),
    (low, high): (f32, f32),
    (foot, top): (Color, Color),
) {
    // (In pieces, each put with what is by it.)
    let pieces = (a.distance(b) / 60.0).ceil().max(1.0) as usize;
    for k in 0..pieces {
        let [from, to] = [k, k + 1].map(|k| a.lerp(b, k as f32 / pieces as f32));
        let on = |at: Vec2, up: f32, color| (Vec3::new(at.x, y(up), at.y), Vec2::ZERO, color);
        shop.at((from + to) / 2.0).shaded_quad(
            [
                on(from, low, foot),
                on(to, low, foot),
                on(to, high, top),
                on(from, high, top),
            ],
            Vec3::new(inward.x, 0.0, inward.y),
        );
    }
}

fn walls(shop: &mut Shop, store: &ToyStore) {
    let paint = kit::of(0.62, 0.7, 0.78, PAINT);
    let dark = kit::of(0.08, 0.1, 0.16, DARK);
    let opening = (store.entrance.as_ref()).map(|entrance| (entrance.from, entrance.to));
    for (a, b, inward) in sides(store, 0.0) {
        let mut parts = vec![((a, b, inward), -0.1)];
        // The south one opens for the shop's front of glass, up to its top.
        if let Some((from, to)) = opening.filter(|_| inward == Vec2::NEG_Y) {
            let at = |x: f32| Vec2::new(x, a.y);
            parts = vec![
                ((a, at(to), inward), -0.1),
                ((at(to), at(from), inward), GLASS_TOP),
                ((at(from), b, inward), -0.1),
            ];
        }
        for (part, low) in parts {
            wall(shop, part, (low, LAND.0 + 1.0), (paint, paint));
        }
        wall(shop, (a, b, inward), (LAND.0, store.ceiling), (dark, dark));
    }
}

/// The painted land round the room, over the shelves: a sky, two rows of
/// hills before it, little houses on them, and clouds, each a little before
/// the other.
fn land(shop: &mut Shop, store: &ToyStore) {
    let (foot, top) = LAND;
    let pale = kit::of(0.72, 0.84, 0.88, PAINT);
    let blue = kit::of(0.16, 0.42, 0.74, PAINT);
    let trim = kit::of(0.9, 0.62, 0.12, PAINT);
    let under = kit::of(0.5, 0.53, 0.56, PAINT);
    for (number, side) in sides(store, LAND_IN).into_iter().enumerate() {
        let (a, b, inward) = side;
        wall(shop, side, (foot, top), (pale, blue));
        let along = (b - a).normalize_or_zero();
        let long = a.distance(b);
        let place = |s: f32, out: f32, up: f32| {
            let at = a + along * s + inward * out;
            Vec3::new(at.x, y(up), at.y)
        };
        let facing = Vec3::new(inward.x, 0.0, inward.y);
        // What is under it, back to the wall, and the rail along its foot
        // and its top.
        let pieces = (long / 60.0).ceil() as usize;
        for k in 0..pieces {
            let [from, to] = [k, k + 1].map(|k| long * k as f32 / pieces as f32);
            let mesh = shop.at((a + b) / 2.0);
            mesh.quad(
                [
                    (place(from, 0.0, foot), Vec2::ZERO),
                    (place(to, 0.0, foot), Vec2::ZERO),
                    (place(to, -LAND_IN, foot), Vec2::ZERO),
                    (place(from, -LAND_IN, foot), Vec2::ZERO),
                ],
                Vec3::NEG_Y,
                under,
            );
            for (up, thick) in [(foot + 0.3, 0.9), (top, 0.7)] {
                mesh.beam(place(from, 0.4, up), place(to, 0.4, up), thick, 1.4, trim);
            }
        }
        // The hills: how high each row is along the wall.
        let seed = number as f32 * 37.0;
        let hill = |row: usize, s: f32| {
            let s = s + seed;
            match row {
                0 => 52.4 + 1.9 * (s / 31.0).sin() + 1.1 * (s / 12.7 + 1.0).sin(),
                _ => 49.6 + 1.5 * (s / 22.0 + 2.0).sin() + 0.8 * (s / 8.9).sin(),
            }
        };
        const STEP: f32 = 4.0;
        for (row, out, low, high) in [
            (0, 0.5, (0.3, 0.52, 0.42), (0.46, 0.68, 0.5)),
            (1, 1.1, (0.16, 0.42, 0.18), (0.36, 0.62, 0.2)),
        ] {
            let [low, high]: [Color; 2] = [low, high].map(|(r, g, b)| kit::of(r, g, b, PAINT));
            let steps = (long / STEP) as usize;
            for k in 0..steps {
                let [from, to] = [k, k + 1].map(|k| long * k as f32 / steps as f32);
                let on = |s: f32, up: f32, color| (place(s, out, up), Vec2::ZERO, color);
                let mesh = shop.at((a + along * from).lerp(a + along * to, 0.5));
                mesh.shaded_quad(
                    [
                        on(from, foot, low),
                        on(to, foot, low),
                        on(to, hill(row, to), high),
                        on(from, hill(row, from), high),
                    ],
                    facing,
                );
                // (The board they are cut out of shows its edge.)
                let edge = |s: f32, out: f32| (place(s, out, hill(row, s)), Vec2::ZERO);
                mesh.quad(
                    [
                        edge(from, out),
                        edge(to, out),
                        edge(to, out - 0.5),
                        edge(from, out - 0.5),
                    ],
                    Vec3::Y,
                    high.mix(&Color::WHITE, 0.35).with_alpha(PAINT),
                );
            }
        }
        // The houses, between the rows, and the clouds and balloons.
        let count = (long / 26.0) as u32;
        for k in 0..count {
            let r = |j: u32| random01(number as u32 * 7001 + k * 131 + j);
            let s = (k as f32 + 0.2 + 0.6 * r(0)) * long / count as f32;
            let yaw = inward.x.atan2(inward.y);
            let turn = Quat::from_rotation_y(yaw);
            let mesh = shop.at(a + along * s);
            if r(1) < 0.6 {
                let base = hill(1, s) - 0.8;
                let paint = [
                    kit::of(0.88, 0.8, 0.66, PAINT),
                    kit::of(0.86, 0.6, 0.55, PAINT),
                    kit::of(0.9, 0.84, 0.4, PAINT),
                    kit::of(0.62, 0.74, 0.88, PAINT),
                ][(r(2) * 4.0) as usize % 4];
                let (wide, tall) = (2.0 + 1.4 * r(3), 1.9 + 1.6 * r(4));
                house(mesh, place(s, 0.85, base), turn, (wide, tall), paint);
            } else {
                // A tree, round.
                let base = hill(1, s);
                bar(
                    mesh,
                    place(s, 0.8, base - 0.6),
                    place(s, 0.8, base + 1.2),
                    0.3,
                    kit::of(0.36, 0.22, 0.12, PAINT),
                );
                let green = kit::of(0.12, 0.38, 0.2, PAINT);
                let size = Vec3::new(1.3, 1.5, 0.4);
                orb(mesh, place(s, 0.8, base + 2.2), size, turn, (5, 8), |_| {
                    green
                });
            }
            let white = kit::of(0.95, 0.95, 0.94, PAINT);
            let s = (k as f32 + r(5)) * long / count as f32;
            let up = 55.2 + 2.2 * r(6);
            if r(7) < 0.72 {
                for (x, high, size) in [(-1.9, -0.1, 1.2), (0.0, 0.5, 1.7), (2.0, 0.0, 1.3)] {
                    let size = size * (0.8 + 0.6 * r(8));
                    let middle = place(s + x * (0.8 + 0.6 * r(8)), 0.7, up + high);
                    let size = Vec3::new(size * 1.25, size * 0.8, 0.5);
                    orb(mesh, middle, size, turn, (5, 10), |_| white);
                }
            } else {
                // A hot-air balloon, striped, its basket under it.
                let [one, other] = [
                    [
                        kit::of(0.86, 0.16, 0.1, PAINT),
                        kit::of(0.95, 0.75, 0.15, PAINT),
                    ],
                    [kit::of(0.45, 0.2, 0.66, PAINT), white],
                ][(r(9) * 2.0) as usize % 2];
                let middle = place(s, 1.3, up + 0.3);
                orb(
                    mesh,
                    middle,
                    Vec3::new(1.7, 2.0, 1.0),
                    turn,
                    (6, 14),
                    |out| {
                        let stripe = ((out.x + 1.0) * 3.5) as i32 % 2 == 0;
                        if stripe { one } else { other }
                    },
                );
                let basket = middle - Vec3::Y * 2.8;
                boxed(
                    mesh,
                    basket - Vec3::splat(0.35),
                    basket + Vec3::splat(0.35),
                    kit::MAPLE,
                );
                for side in [-0.3, 0.3] {
                    let off = turn * Vec3::X * side;
                    bar(
                        mesh,
                        basket + off,
                        middle + 3.0 * off - Vec3::Y * 1.6,
                        0.06,
                        kit::MAPLE,
                    );
                }
            }
        }
    }
}

/// A little house of the painted land, its front the way `turn` turns +Z.
fn house(mesh: &mut MeshBuilder, foot: Vec3, turn: Quat, (wide, tall): (f32, f32), paint: Color) {
    let at =
        |x: f32, up: f32, out: f32| (foot + turn * Vec3::new(x * wide / 2.0, up, out), Vec2::ZERO);
    let facing = turn * Vec3::Z;
    let mut face = |x: (f32, f32), up: (f32, f32), out: f32, color: Color| {
        let corners = [
            at(x.0, up.0, out),
            at(x.1, up.0, out),
            at(x.1, up.1, out),
            at(x.0, up.1, out),
        ];
        mesh.quad(corners, facing, color);
    };
    let window = kit::of(1.0, 0.8, 0.4, kit::LIGHT);
    face((-1.0, 1.0), (-1.5, tall), 0.0, paint);
    face(
        (-0.18, 0.22),
        (0.4, 1.4),
        0.03,
        kit::of(0.35, 0.18, 0.1, PAINT),
    );
    for x in [-0.72, 0.42] {
        face((x, x + 0.32), (0.8, 1.5), 0.03, window.with_luminance(0.35));
    }
    let roof = kit::of(0.62, 0.17, 0.11, PAINT);
    let corners = [
        at(-1.25, tall, 0.1),
        at(1.25, tall, 0.1),
        at(0.0, tall + 0.7 * wide, 0.1),
    ];
    mesh.triangle(corners, facing, roof);
}

/// Where the lamps hang (x, z), in their rows, clear of the towers' tops.
pub fn lamps_at(store: &ToyStore) -> Vec<Vec2> {
    let (min, max) = store.room;
    let in_it = |at: Vec2| {
        let half = LAMP_HALF + 8.0;
        (at - half).cmpge(min).all() && (at + half).cmple(max).all()
    };
    let clear = |at: Vec2| {
        store.towers.iter().all(|tower| {
            let reach = match tower.kind {
                TowerKind::HelterSkelter => tower.radius,
                TowerKind::Column => 0.0,
            };
            let off = (tower.center - at).abs() - LAMP_HALF;
            off.max(Vec2::ZERO).length() > reach
        })
    };
    let [first, last] = [min, max].map(|corner| (corner / LAMPS_EVERY).round().as_ivec2());
    (first.x..=last.x)
        .flat_map(|i| (first.y..=last.y).map(move |j| Vec2::new(i as f32, j as f32) * LAMPS_EVERY))
        .filter(|&at| in_it(at) && clear(at))
        .collect()
}

fn lamps(shop: &mut Shop, store: &ToyStore) {
    for at in lamps_at(store) {
        let mesh = shop.at(at);
        let half = LAMP_HALF;
        let foot = Vec3::new(at.x, y(LAMPS_UP), at.y);
        let corner = |x: f32, z: f32| (foot + Vec3::new(x * half.x, 0.0, z * half.y), Vec2::ZERO);
        mesh.quad(
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
            Vec3::NEG_Y,
            LAMP,
        );
        // Its body over it, a rim round it, and what it hangs by.
        let body = Vec3::new(half.x + 0.25, 0.0, half.y + 0.25);
        boxed(
            mesh,
            foot - body + Vec3::Y * 0.03,
            foot + body + Vec3::Y * 0.7,
            GRAPHITE,
        );
        for side in [-0.7, 0.7] {
            let hook = foot + Vec3::new(0.0, 0.7, side * half.y);
            let top = Vec3::new(hook.x, y(store.ceiling), hook.z);
            bar(mesh, hook, top, 0.1, GRAPHITE);
        }
    }
}

/// What is over the lamps: the ceiling itself, dark, its joists, two ducts
/// down the room with their outlets, pipes, and bright round panels hung
/// between the lamps' rows.
fn overhead(shop: &mut Shop, store: &ToyStore) {
    let (min, max) = store.room;
    let top = y(store.ceiling);
    let night = kit::of(0.09, 0.115, 0.18, DARK);
    let joist = kit::of(0.18, 0.21, 0.29, DARK);
    const PART: f32 = 60.0;
    let parts = ((max - min) / PART).ceil().as_ivec2();
    let part = (max - min) / parts.as_vec2();
    for i in 0..parts.x {
        for j in 0..parts.y {
            let low = min + part * Vec2::new(i as f32, j as f32);
            let high = low + part;
            let mesh = shop.at((low + high) / 2.0);
            let on = |x: f32, z: f32| (Vec3::new(x, top, z), Vec2::ZERO);
            mesh.quad(
                [
                    on(low.x, low.y),
                    on(high.x, low.y),
                    on(high.x, high.y),
                    on(low.x, high.y),
                ],
                Vec3::NEG_Y,
                night,
            );
            // Two joists across each part, deep, on a lattice.
            for share in [0.25, 0.75] {
                let z = low.y + share * part.y;
                let at = |x: f32, up: f32| Vec3::new(x, top - up, z);
                for up in [0.4, 3.2] {
                    mesh.beam(at(low.x, up), at(high.x, up), 0.5, 0.5, joist);
                }
                const BAYS: usize = 4;
                for bay in 0..BAYS {
                    let x = |k: f32| low.x + part.x * k / BAYS as f32;
                    let bay = bay as f32;
                    bar(mesh, at(x(bay), 3.2), at(x(bay + 0.5), 0.4), 0.25, joist);
                    bar(
                        mesh,
                        at(x(bay + 0.5), 0.4),
                        at(x(bay + 1.0), 3.2),
                        0.25,
                        joist,
                    );
                }
            }
        }
    }
    let silver = kit::of(0.42, 0.45, 0.5, STEEL);
    let blue = kit::of(0.1, 0.28, 0.6, PAINT);
    let long = max.y - min.y - 20.0;
    for (x, radius, color) in [
        (-65.0, 2.2, silver),
        (143.0, 2.6, silver),
        (299.0, 1.8, blue),
    ] {
        let pieces = (long / 24.0).ceil() as usize;
        for k in 0..pieces {
            let z = min.y + 10.0 + long * k as f32 / pieces as f32;
            let at =
                Transform::from_xyz(x, top - 5.6, z).with_rotation(Quat::from_rotation_x(PI / 2.0));
            let mesh = shop.at(Vec2::new(x, z));
            let piece = long / pieces as f32;
            drum(
                mesh,
                at,
                &[
                    (radius, 0.0),
                    (radius, piece - 0.6),
                    (radius + 0.22, piece - 0.6),
                    (radius + 0.22, piece),
                    (radius, piece),
                ],
                12,
                |_| color,
            );
        }
    }
    // The round panels: in the middle of four lamps, here and there.
    let colors = [
        kit::of(0.92, 0.62, 0.1, PAINT),
        kit::of(0.86, 0.24, 0.18, PAINT),
        kit::of(0.14, 0.5, 0.78, PAINT),
        kit::of(0.2, 0.6, 0.34, PAINT),
        kit::of(0.9, 0.89, 0.86, PAINT),
    ];
    let hung = lamps_at(store);
    for (k, &lamp) in hung.iter().enumerate() {
        let r = |j: u32| random01(k as u32 * 977 + j);
        let at = lamp + LAMPS_EVERY / 2.0;
        if r(0) > 0.55 || !hung.contains(&(lamp + LAMPS_EVERY)) {
            continue;
        }
        let radius = 4.5 + 4.0 * r(1);
        let up = LAMPS_UP + 1.0 + 3.0 * r(2);
        disc(
            shop.at(at),
            Vec3::new(at.x, y(up), at.y),
            radius,
            colors[(r(3) * 5.0) as usize % 5],
            store.ceiling - up,
        );
    }
}

/// A round panel hanging flat at `middle`, a ring of light under its rim, by
/// four wires `drop` metres long.
fn disc(mesh: &mut MeshBuilder, middle: Vec3, radius: f32, color: Color, drop: f32) {
    const SIDES: usize = 20;
    let on = |k: usize, radius: f32, up: f32| {
        let way = Vec2::from_angle(TAU * k as f32 / SIDES as f32) * radius;
        (middle + Vec3::new(way.x, up, way.y), Vec2::ZERO)
    };
    let glow = kit::of(1.0, 0.93, 0.8, kit::LIGHT);
    for k in 0..SIDES {
        let ring = |mesh: &mut MeshBuilder, (a, up_a): (f32, f32), (b, up_b), facing, color| {
            mesh.quad(
                [
                    on(k, a, up_a),
                    on(k + 1, a, up_a),
                    on(k + 1, b, up_b),
                    on(k, b, up_b),
                ],
                facing,
                color,
            );
        };
        let half = (k as f32 + 0.5) / SIDES as f32 * TAU;
        let out = Vec3::new(half.cos(), 0.0, half.sin());
        // (Its underside catches the light of its own ring.)
        let under = kit::shaded(color, kit::LIGHT, 0.24);
        ring(mesh, (0.86 * radius, 0.0), (0.0, 0.0), Vec3::NEG_Y, under);
        ring(
            mesh,
            (0.86 * radius, 0.0),
            (0.93 * radius, 0.0),
            Vec3::NEG_Y,
            glow,
        );
        ring(
            mesh,
            (0.93 * radius, 0.0),
            (radius, 0.0),
            Vec3::NEG_Y,
            color,
        );
        ring(mesh, (radius, 0.0), (radius, 0.7), out, color);
    }
    for k in 0..4 {
        let (hook, _) = on(k * SIDES / 4, 0.7 * radius, 0.0);
        bar(mesh, hook, hook + Vec3::Y * drop, 0.08, GRAPHITE);
    }
}
