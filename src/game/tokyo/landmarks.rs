//! What Tokio de Noche is known by from afar: its lattice tower, red and
//! white and lit from below; the old quarter's pagoda and its red gate over
//! the road; the great wheel by the bay; and the docks' cranes.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use motorust_engine::world::quads::MeshBuilder;

use super::blocks::{lantern, slope};
use super::kit::*;

/// How high the lattice tower is, to the top of its mast (m), and how far
/// from its middle its feet are.
pub const TOWER: f32 = 168.0;
const FEET: f32 = 30.0;

/// Lit from under it, red by red and white by white.
const LIT_RED: Color = of(0.95, 0.13, 0.02, LIT_UP);
const LIT_WHITE: Color = of(0.95, 0.8, 0.6, LIT_UP);

/// How far out its legs are, `up` of it.
fn leg(up: f32) -> f32 {
    let t = (1.0 - up / 132.0).max(0.0);
    1.6 + (FEET - 1.6) * t.powf(2.1)
}

pub fn tower() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    // By stages, each shorter than the one under it, two of red to one of
    // white.
    let mut stages = vec![0.0_f32];
    while stages[stages.len() - 1] < 131.0 {
        let up = stages[stages.len() - 1];
        stages.push((up + (leg(up) * 0.62).clamp(4.2, 15.0)).min(132.0));
    }
    let corner = |k: usize, up: f32| {
        let out = leg(up);
        let (x, z) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][k % 4];
        Vec3::new(x * out, up, z * out)
    };
    for (stage, ends) in stages.windows(2).enumerate() {
        let (a, b) = (ends[0], ends[1]);
        let color = if stage % 3 == 2 { LIT_WHITE } else { LIT_RED };
        let thick = 0.35 + 1.1 * (1.0 - a / 132.0);
        for k in 0..4 {
            bar(&mut mesh, corner(k, a), corner(k, b), thick, color);
            // (Open under its great arch.)
            if stage > 0 {
                bar(
                    &mut mesh,
                    corner(k, a),
                    corner(k + 1, a),
                    0.5 * thick,
                    color,
                );
                bar(
                    &mut mesh,
                    corner(k, a),
                    corner(k + 1, b),
                    0.38 * thick,
                    color,
                );
                bar(
                    &mut mesh,
                    corner(k + 1, a),
                    corner(k, b),
                    0.38 * thick,
                    color,
                );
            }
        }
    }
    for k in 0..4 {
        // The arch from foot to foot.
        let (a, b) = (corner(k, 1.0), corner(k + 1, 1.0));
        let on = |t: f32| a.lerp(b, t) + Vec3::Y * 13.0 * (1.0 - (2.0 * t - 1.0).powi(2));
        for part in 0..10 {
            let t = part as f32 / 10.0;
            bar(&mut mesh, on(t), on(t + 0.1), 0.8, LIT_RED);
        }
        boxed(
            &mut mesh,
            corner(k, -2.0) - Vec3::new(2.5, 1.0, 2.5),
            corner(k, 0.6) + Vec3::new(2.5, 0.6, 2.5),
            CONCRETE,
        );
    }
    // Its two decks, people looking out of them, and its mast.
    for (up, half, high) in [(58.0, 9.6, 6.4), (102.0, 4.8, 4.2)] {
        let floor = Transform::from_xyz(0.0, up, 0.0);
        slab(
            &mut mesh,
            floor,
            Vec3::new(2.0 * half, high, 2.0 * half),
            of(0.6, 0.6, 0.6, OFFICE),
        );
        for edge in [-0.5, 0.5] {
            let rim = Transform::from_xyz(0.0, up + edge * high, 0.0);
            let size = Vec3::new(2.0 * half + 0.8, 0.7, 2.0 * half + 0.8);
            slab(&mut mesh, rim, size, LIT_WHITE);
        }
    }
    for k in 0..6 {
        let (a, b) = (131.0 + 6.0 * k as f32, 137.0 + 6.0 * k as f32);
        let color = if k % 2 == 0 { LIT_WHITE } else { LIT_RED };
        bar(
            &mut mesh,
            Vec3::Y * a,
            Vec3::Y * b,
            1.8 - 0.25 * k as f32,
            color,
        );
    }
    let top = Vec3::Y * TOWER;
    boxed(&mut mesh, top - 0.8, top + 0.8, BEACON);
    mesh
}

/// A roof of the pagoda's: four slopes, turned up at their corners, over
/// `half` metres of walls.
fn turned_up(mesh: &mut MeshBuilder, half: f32, up: f32, out: f32, high: f32) {
    for k in 0..4 {
        let turn = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2 * k as f32));
        let on = |x: f32, y: f32, z: f32| turn.transform_point(Vec3::new(x, y, z));
        let eaves = half + out;
        // In four parts, for its edge to curve up.
        let edge = |t: f32| on(eaves * t, up + 0.55 * t.abs().powi(3), eaves);
        let ridge = |t: f32| on(0.55 * half * t, up + high, 0.55 * half);
        for part in 0..4 {
            let (a, b) = (part as f32 / 2.0 - 1.0, part as f32 / 2.0 - 0.5);
            slope(mesh, [edge(a), edge(b), ridge(b), ridge(a)]);
        }
        // Its rafters' ends, lit from below, and a small bell of light at
        // its corner.
        let glow = on(0.0, up - 0.28, half + 0.25);
        let turned = turn.with_translation(glow);
        slab(mesh, turned, Vec3::new(1.8 * half, 0.16, 0.16), PAPER);
        let corner = on(eaves, up + 0.2, eaves);
        lantern(mesh, corner, 0.22, PAPER, 5);
    }
}

pub fn pagoda() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    boxed(
        &mut mesh,
        Vec3::new(-8.0, -3.0, -8.0),
        Vec3::new(8.0, 1.0, 8.0),
        CONCRETE,
    );
    let mut up = 1.0;
    for floor in 0..5 {
        let half = 4.6 - 0.45 * floor as f32;
        let high = if floor == 0 { 4.2 } else { 3.2 };
        let walls = Transform::from_xyz(0.0, up + high / 2.0, 0.0);
        let size = Vec3::new(2.0 * half, high, 2.0 * half);
        slab(&mut mesh, walls, size, of(0.42, 0.09, 0.05, WOOD));
        if floor > 0 {
            for k in 0..4 {
                // The rail of its balcony.
                let turn = Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2 * k as f32));
                let on = |x: f32, y: f32| turn.transform_point(Vec3::new(x, y, half + 0.7));
                let out = half + 0.7;
                bar(&mut mesh, on(-out, up + 0.9), on(out, up + 0.9), 0.14, RED);
                bar(&mut mesh, on(-out, up + 0.1), on(out, up + 0.1), 0.3, RED);
            }
        }
        up += high;
        turned_up(&mut mesh, half, up, 2.7, 1.5);
        up += 1.1;
    }
    // Its spire, with its rings.
    let gold = of(0.72, 0.5, 0.2, PAINTED);
    bar(&mut mesh, Vec3::Y * up, Vec3::Y * (up + 9.5), 0.25, gold);
    for ring in 0..7 {
        let at = Transform::from_xyz(0.0, up + 1.6 + 0.85 * ring as f32, 0.0);
        let wide = 0.95 - 0.07 * ring as f32;
        drum(
            &mut mesh,
            at,
            &[(0.1, 0.0), (wide, 0.0), (wide, 0.2), (0.1, 0.2)],
            8,
            |_| gold,
        );
    }
    mesh
}

/// How far apart a gate's posts are, from middle to middle, for a road
/// `wall` metres to its walls.
pub fn gate_posts(wall: f32) -> f32 {
    2.0 * (wall + 2.1)
}

/// A great red gate, across +X, over a road `wall` metres to its walls.
pub fn gate(wall: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let post = gate_posts(wall) / 2.0;
    let red = of(0.62, 0.09, 0.03, LIT_UP);
    let high = 11.6;
    for side in [-1.0, 1.0] {
        // They lean in a little.
        let (foot, top) = (
            Vec3::new(side * post, -2.0, 0.0),
            Vec3::new(side * (post - 0.5), high, 0.0),
        );
        for part in 0..6 {
            let at = |t: f32| foot.lerp(top, t);
            let t = part as f32 / 6.0;
            bar(&mut mesh, at(t), at(t + 1.0 / 6.0), 1.35, red);
        }
        let base = Transform::from_xyz(side * post, 0.0, 0.0);
        slab(&mut mesh, base, Vec3::new(1.9, 1.8, 1.9), DARK);
        let glow = Vec3::new(side * (post + 1.4), 0.2, 0.0);
        boxed(&mut mesh, glow - 0.25, glow + 0.25, LAMP);
        lantern(
            &mut mesh,
            Vec3::new(side * (post - 2.6), 7.6, 0.0),
            0.75,
            LANTERN,
            10,
        );
    }
    let tie = Vec3::new(post + 1.9, 9.1, 0.0);
    mesh.beam(tie.with_x(-tie.x), tie, 0.7, 1.0, red);
    // Its lintel curves up to its ends, under a dark one.
    let on = |t: f32, up: f32| {
        Vec3::new(
            t * (post + 3.0),
            high + 0.4 + 1.1 * t.abs().powf(2.4) + up,
            0.0,
        )
    };
    for part in 0..10 {
        let (a, b) = (part as f32 / 5.0 - 1.0, part as f32 / 5.0 - 0.8);
        mesh.beam(on(a, 0.0), on(b, 0.0), 1.1, 1.0, red);
        mesh.beam(on(a, 0.72), on(b, 0.72), 1.7, 0.5, TILES);
    }
    let plate = Transform::from_xyz(0.0, 10.3, 0.0);
    slab(&mut mesh, plate, Vec3::new(1.5, 1.9, 0.8), DARK);
    for way in [-1.0, 1.0] {
        let glow = plate * Transform::from_xyz(0.0, 0.0, way * 0.42);
        slab(&mut mesh, glow, Vec3::new(1.1, 1.5, 0.06), PAPER);
    }
    mesh
}

/// How far the great wheel's rim is from its middle, and how high that is
/// (m).
pub const WHEEL: f32 = 42.0;
pub const HUB: f32 = 48.0;
/// How many cabins it has.
pub const CABINS: u32 = 24;

/// What holds the wheel, its axle along Z.
pub fn wheel_stand() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let hub = Vec3::Y * HUB;
    for side in [-1.0, 1.0] {
        let end = hub + Vec3::Z * side * 6.0;
        for x in [-19.0, 19.0] {
            let foot = Vec3::new(x, -2.0, side * 13.0);
            bar(&mut mesh, foot, end, 1.7, WHITE);
        }
    }
    bar(
        &mut mesh,
        hub - Vec3::Z * 6.5,
        hub + Vec3::Z * 6.5,
        2.2,
        WHITE,
    );
    boxed(
        &mut mesh,
        Vec3::new(-24.0, -3.0, -16.0),
        Vec3::new(24.0, 1.2, 16.0),
        CONCRETE,
    );
    boxed(
        &mut mesh,
        Vec3::new(-14.0, 1.2, -4.0),
        Vec3::new(14.0, 4.4, 4.0),
        of(0.9, 0.9, 1.0, SHOP),
    );
    mesh
}

/// The wheel itself, about its hub: its two rims, its spokes, lit, and a
/// clock's glow in its middle.
pub fn wheel() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let on = |k: u32, count: u32, out: f32, z: f32| {
        let way = Vec2::from_angle(TAU * k as f32 / count as f32) * out;
        way.extend(z)
    };
    const PARTS: u32 = 48;
    for k in 0..PARTS {
        for z in [-1.6, 1.6] {
            bar(
                &mut mesh,
                on(k, PARTS, WHEEL, z),
                on(k + 1, PARTS, WHEEL, z),
                0.45,
                WHITE,
            );
        }
        let (r, g, b) = NEON[(k / 6) as usize % NEON.len()];
        let color = of(r, g, b, LIGHT);
        bar(
            &mut mesh,
            on(k, PARTS, WHEEL - 1.2, 0.0),
            on(k + 1, PARTS, WHEEL - 1.2, 0.0),
            0.4,
            color,
        );
    }
    for k in 0..CABINS {
        let (r, g, b) = NEON[(k / 3) as usize % NEON.len()];
        let color = of(0.7 * r, 0.7 * g, 0.7 * b, LIGHT);
        let from = on(k, CABINS, 3.0, 0.0);
        let to = on(k, CABINS, WHEEL - 1.0, 0.0);
        bar(&mut mesh, from, to, 0.22, color);
        for z in [-1.6, 1.6] {
            bar(
                &mut mesh,
                on(k, CABINS, 2.0, 2.0 * z),
                on(k, CABINS, WHEEL, z),
                0.16,
                WHITE,
            );
        }
    }
    let face = [(0.0, 0.0), (5.0, 0.0), (5.0, 0.5), (0.0, 0.5)];
    for way in [-1.0, 1.0] {
        let turn = Quat::from_rotation_x(way * FRAC_PI_2);
        let at = Transform::from_xyz(0.0, 0.0, way * 3.4).with_rotation(turn);
        drum(&mut mesh, at, &face, 24, |_| of(0.35, 0.6, 1.0, LIGHT));
    }
    mesh
}

/// A cabin of the wheel's, hung from its rim.
pub fn cabin() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let shape = [
        (0.0, -3.3),
        (1.1, -3.1),
        (1.5, -2.2),
        (1.4, -1.0),
        (0.7, -0.4),
        (0.0, -0.3),
    ];
    drum(&mut mesh, Transform::default(), &shape, 8, |k| {
        if k == 2 {
            of(0.75, 0.85, 1.0, LIGHT)
        } else {
            WHITE
        }
    });
    bar(&mut mesh, Vec3::Y * -0.4, Vec3::ZERO, 0.2, STEEL);
    mesh
}

/// A crane of the docks', its boom out over the water, along +Z.
pub fn crane() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let paint = of(0.62, 0.16, 0.08, PAINTED);
    for x in [-9.0, 9.0] {
        for z in [-11.0, 7.0] {
            let foot = Vec3::new(x, -3.0, z);
            bar(&mut mesh, foot, foot.with_y(38.0), 1.3, paint);
        }
        bar(
            &mut mesh,
            Vec3::new(x, 14.0, -11.0),
            Vec3::new(x, 14.0, 7.0),
            1.2,
            paint,
        );
        bar(
            &mut mesh,
            Vec3::new(x, 14.0, -11.0),
            Vec3::new(x, 38.0, 7.0),
            0.7,
            paint,
        );
        let mast = Vec3::new(x * 0.4, 62.0, 4.0);
        bar(&mut mesh, Vec3::new(x, 38.0, 7.0), mast, 1.0, paint);
        bar(&mut mesh, mast, Vec3::new(x * 0.4, 39.0, 46.0), 0.35, STEEL);
        bar(
            &mut mesh,
            mast,
            Vec3::new(x * 0.4, 39.0, -26.0),
            0.35,
            STEEL,
        );
    }
    for x in [-3.0, 3.0] {
        let (back, front) = (Vec3::new(x, 38.5, -28.0), Vec3::new(x, 38.5, 50.0));
        mesh.beam(back, front, 1.0, 2.0, WHITE);
    }
    for z in [-11.0, 7.0] {
        let end = Vec3::new(9.0, 38.0, z);
        bar(&mut mesh, end.with_x(-9.0), end, 1.3, paint);
    }
    let cab = Vec3::new(0.0, 35.5, 16.0);
    boxed(&mut mesh, cab - 1.6, cab + 1.6, of(0.9, 0.95, 1.0, SHOP));
    for z in [-28.0, 10.0, 30.0, 50.0] {
        let light = Vec3::new(0.0, 37.2, z);
        boxed(&mut mesh, light - 0.4, light + 0.4, LAMP);
    }
    for light in [Vec3::new(0.0, 63.0, 4.0), Vec3::new(0.0, 40.3, 50.0)] {
        boxed(&mut mesh, light - 0.6, light + 0.6, BEACON);
    }
    mesh
}
