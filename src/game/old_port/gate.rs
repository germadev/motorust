//! The gates of the city: great houses of stone over the lap, which goes
//! through them under a vault.

use super::kit::*;
use super::landmarks::statue;
use super::walls::flag;
use bevy::prelude::*;
use motorust_engine::track::Track;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::terrain::Terrain;
use std::f32::consts::PI;

/// How far past the road's own walls the vault springs (m), how high over the
/// road, and how much higher it is at its middle.
const PAST: f32 = 1.0;
const SPRINGS: f32 = 5.2;
const RISE: f32 = 3.8;
/// How wide the towers at its sides are (m), half as deep as they are, and
/// half as deep as what is between them is.
const SIDE: f32 = 5.0;
const DEEP: f32 = 4.2;
const BETWEEN: f32 = 3.0;
/// How high over the road the middle is, and the towers (m).
const HIGH: f32 = 12.6;
const TOWERS: f32 = 16.0;
/// How far into the ground its towers go (m).
const FOOTING: f32 = 3.0;

/// A gate over the lap `along` it, its front to whoever comes to it.
pub fn gate(track: &Track, terrain: &Terrain, along: f32) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let index = track.index_at(along);
    let half = track.wall_at(index) + PAST;
    let [left, right] = [1.0, -1.0].map(|out| track.surface_point(index, out));
    let road = (left + right) / 2.0;
    // Its own axes: x to the right of who comes to it, z back at them.
    let across = (right - left).with_y(0.0).normalize_or(Vec3::X);
    let back = across.cross(Vec3::Y);
    let turn = Quat::from_mat3(&Mat3::from_cols(across, Vec3::Y, back));
    let here = Transform::from_translation(road).with_rotation(turn);
    let on = |x: f32, y: f32, z: f32| here.transform_point(Vec3::new(x, y, z));

    // The vault, and the walls over it on both sides.
    const PARTS: usize = 20;
    let arch = |k: usize, grown: f32| {
        let way = Vec2::from_angle(PI * k as f32 / PARTS as f32);
        let out = Vec2::new(half + grown, RISE + grown) * way;
        Vec2::new(out.x, SPRINGS + out.y)
    };
    for k in 0..PARTS {
        let [a, b] = [arch(k, 0.0), arch(k + 1, 0.0)];
        let middle = (a + b) / 2.0 - Vec2::Y * SPRINGS;
        let under = [(a, -BETWEEN), (b, -BETWEEN), (b, BETWEEN), (a, BETWEEN)]
            .map(|(on_, z)| on(on_.x, on_.y, z));
        flat(&mut mesh, under, turn * -middle.extend(0.0), WALL);
        for side in [-1.0_f32, 1.0] {
            let out = back * side;
            let over = [(a.x, a.y), (b.x, b.y), (b.x, HIGH), (a.x, HIGH)]
                .map(|(x, y)| on(x, y, side * BETWEEN));
            flat(&mut mesh, over, out, WALL);
            // A ring of long stones round it, one out, one in.
            let ring = 0.75 + 0.25 * (k % 2) as f32;
            let (c, d) = (arch(k, ring), arch(k + 1, ring));
            let face = side * (BETWEEN + 0.12);
            let ring = [a, b, d, c].map(|at| on(at.x, at.y, face));
            flat(&mut mesh, ring, out, FRAME);
        }
    }
    // Its middle: a course, the corbels under its parapet, a saint in a niche
    // between the arms of the city, and slits.
    let piece = |mesh: &mut MeshBuilder, at: Vec3, size: Vec3, color| {
        slab(mesh, here * Transform::from_translation(at), size, color);
    };
    let wide = 2.0 * half;
    piece(
        &mut mesh,
        Vec3::new(0.0, HIGH + 0.65, 0.0),
        Vec3::new(wide, 1.3, 2.0 * BETWEEN + 1.0),
        WALL,
    );
    piece(
        &mut mesh,
        Vec3::new(0.0, HIGH + 1.4, 0.0),
        Vec3::new(wide, 0.2, 2.0 * BETWEEN + 1.2),
        CAPPED,
    );
    for side in [-1.0_f32, 1.0] {
        let face = side * BETWEEN;
        let corbels = (wide / 0.95) as i32;
        for k in 0..corbels {
            let x = (k as f32 + 0.5 - corbels as f32 / 2.0) * 0.95;
            for (up, deep) in [(-0.3, 0.5), (-0.8, 0.28)] {
                let at = Vec3::new(x, HIGH + up, face + side * (deep / 2.0 - 0.05));
                piece(&mut mesh, at, Vec3::new(0.42, 0.55, deep + 0.1), FRAME);
            }
        }
        for x in [-0.55, 0.55] {
            let at = Vec3::new(x * half, 10.6, face + side * 0.1);
            piece(&mut mesh, at, Vec3::new(1.5, 1.7, 0.2), WHITE_STONE);
            let at = Vec3::new(x * half, 10.6, face + side * 0.22);
            piece(&mut mesh, at, Vec3::new(0.9, 1.1, 0.12), RED);
            let at = Vec3::new(x * half, 10.6, face + side * 0.3);
            piece(&mut mesh, at, Vec3::new(0.9, 0.24, 0.08), WHITE_STONE);
        }
        let at = Vec3::new(0.0, 10.8, face + side * 0.04);
        piece(&mut mesh, at, Vec3::new(1.5, 2.6, 0.1), SHADED);
        for x in [-0.9, 0.9] {
            let at = Vec3::new(x, 10.8, face + side * 0.15);
            piece(&mut mesh, at, Vec3::new(0.3, 2.6, 0.3), WHITE_STONE);
        }
        for (up, size) in [
            (9.4, Vec3::new(2.4, 0.3, 0.9)),
            (12.2, Vec3::new(2.4, 0.25, 0.7)),
        ] {
            let at = Vec3::new(0.0, up, face + side * 0.3);
            piece(&mut mesh, at, size, WHITE_STONE);
        }
        let mut saint = MeshBuilder::default();
        statue(&mut saint, Vec3::ZERO, 2.1);
        let faces = Quat::from_rotation_y(if side > 0.0 { 0.0 } else { PI });
        let stands = Transform::from_xyz(0.0, 9.55, face + side * 0.4).with_rotation(faces);
        mesh.join(saint, here * stands);
    }
    // The towers at its sides, down to the ground.
    for side in [-1.0_f32, 1.0] {
        let middle = side * (half + SIDE / 2.0);
        let ground = [(-0.5, -1.0), (0.5, -1.0), (0.5, 1.0), (-0.5, 1.0)]
            .map(|(x, z)| on(middle + x * SIDE, 0.0, z * DEEP))
            .map(|foot| terrain.height(foot.xz()))
            .into_iter()
            .fold(f32::MAX, f32::min);
        let low = (ground - road.y - FOOTING).min(-FOOTING);
        let tall = TOWERS - low;
        piece(
            &mut mesh,
            Vec3::new(middle, low + tall / 2.0, 0.0),
            Vec3::new(SIDE, tall, 2.0 * DEEP),
            WALL,
        );
        for (up, out, thick, color) in [
            (4.9, 0.3, 0.3, FRAME),
            (9.9, 0.24, 0.24, FRAME),
            (TOWERS - 1.35, 0.7, 0.35, FRAME),
            (TOWERS - 0.55, 0.9, 1.3, WALL),
            (TOWERS + 0.18, 1.1, 0.2, CAPPED),
        ] {
            piece(
                &mut mesh,
                Vec3::new(middle, up, 0.0),
                Vec3::new(SIDE + out, thick, 2.0 * DEEP + out),
                color,
            );
        }
        for face in [-1.0_f32, 1.0] {
            // Long stones at its corners, windows, and lanterns by the road.
            let out = face * DEEP;
            for x in [-0.5, 0.5] {
                for k in 0..((TOWERS - 1.6) / 0.62) as i32 {
                    let long = 0.55 + 0.35 * (k % 2) as f32;
                    let at =
                        Vec3::new(middle + x * (SIDE - long + 0.1), 0.4 + 0.62 * k as f32, out);
                    piece(&mut mesh, at, Vec3::new(long, 0.54, 0.14), FRAME);
                }
            }
            for (up, size) in [(7.3, Vec2::new(0.9, 1.7)), (12.0, Vec2::new(0.8, 1.4))] {
                let at = Vec3::new(middle, up, out);
                let frame = Vec3::new(size.x + 0.5, size.y + 0.5, 0.24);
                piece(&mut mesh, at, frame, FRAME);
                piece(&mut mesh, at, size.extend(0.3), SHADED);
                let hood = at + Vec3::Y * (size.y / 2.0 + 0.35);
                piece(&mut mesh, hood, Vec3::new(size.x + 0.9, 0.18, 0.6), FRAME);
            }
            let lamp = Vec3::new(middle - side * 1.5, 3.6, out + face * 0.55);
            piece(&mut mesh, lamp, Vec3::new(0.4, 0.62, 0.4), CANVAS);
            piece(
                &mut mesh,
                lamp + Vec3::new(0.0, 0.42, -face * 0.2),
                Vec3::new(0.46, 0.12, 0.9),
                IRON,
            );
        }
        flag(&mut mesh, on(middle, TOWERS + 0.2, 0.0), 5.5, 0.6, RED);
    }
    mesh
}
