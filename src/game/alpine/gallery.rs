//! The gallery over Puerto Alpino's road, that keeps its avalanches off it:
//! a wall against the mountain and a roof with the slope running on over it,
//! on columns, open between them to the valley.

use bevy::prelude::*;

use super::kit::*;
use motorust_engine::track::Track;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Side, Span};

/// A gallery along `span`, its columns on the `open` side.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gallery {
    pub span: Span,
    pub open: Side,
}

/// How far past the road's walls its own stand (m), how high its roof is
/// inside, by the mountain and over its columns, and how far the slope on it
/// goes back into the mountain.
const PAST: f32 = 0.7;
const INSIDE: (f32, f32) = (7.0, 6.4);
const SLOPE: f32 = 17.0;
/// How far apart its columns are (m).
const BAYS: f32 = 6.0;

impl Gallery {
    /// The points of the lap it is over.
    fn over(&self, track: &Track) -> Vec<usize> {
        let n = track.sample_count();
        let from = track.index_at(self.span.from);
        let long = self.span.length(track.lap_length()) / track.step_length();
        (0..=long.round() as usize)
            .map(|k| (from + k) % n)
            .collect()
    }

    pub fn built(&self, track: &Track) -> MeshBuilder {
        let mut mesh = MeshBuilder::default();
        let over = self.over(track);
        let step = track.step_length();
        let open = self.open.sign();
        let wall = track.wall() + PAST;
        // Across from the mountain (below 0) to the valley.
        let on = |k: usize, out: f32, up: f32| {
            track
                .surface_point(over[k], open * out)
                .with_y(track.surface_point(over[k], 0.0).y + up)
        };
        let across = |k: usize| (on(k, 1.0, 0.0) - on(k, 0.0, 0.0)).normalize_or(Vec3::X);
        let ahead = |k: usize| {
            let (a, b) = (k.saturating_sub(1), (k + 1).min(over.len() - 1));
            (on(b, 0.0, 0.0) - on(a, 0.0, 0.0)).normalize_or(Vec3::Z)
        };
        let edge = wall + 1.5;
        let (back, front) = INSIDE;
        let strips = [
            // The wall by the mountain; the roof from under; its edge over
            // the valley; the slope on it.
            ((-wall, -1.0), (-wall, back), Vec2::X, CONCRETE),
            ((-wall, back), (edge, front), Vec2::NEG_Y, CONCRETE),
            ((edge, front - 0.5), (edge, front + 1.1), Vec2::X, CONCRETE),
            (
                (edge - 0.5, front - 0.5),
                (edge, front - 0.5),
                Vec2::NEG_Y,
                CONCRETE,
            ),
            (
                (edge - 0.5, front),
                (edge - 0.5, front - 0.5),
                Vec2::NEG_X,
                CONCRETE,
            ),
            (
                (edge, front + 1.1),
                (edge - 0.6, front + 1.1),
                Vec2::Y,
                CONCRETE,
            ),
            (
                (edge - 0.6, front + 0.9),
                (-wall, back + 1.9),
                Vec2::Y,
                TURF,
            ),
            (
                (-wall, back + 1.9),
                (-wall - SLOPE, back + 5.0),
                Vec2::Y,
                TURF,
            ),
        ];
        for (a, b, facing, color) in strips {
            let (from, to) = (Vec2::from(a), Vec2::from(b));
            let parts = (from.distance(to) / 3.0).ceil() as usize;
            mesh.sheet((over.len() - 1, parts), |k, part| {
                let t = part as f32 / parts as f32;
                let place = from.lerp(to, t);
                let told = Vec2::new(k as f32 * step, t * from.distance(to));
                let normal = across(k) * facing.x + Vec3::Y * facing.y;
                (on(k, place.x, place.y), normal, told, color)
            });
        }
        // Its columns, and a beam over each from the wall.
        let bay = (BAYS / step).round().max(1.0) as usize;
        for k in (0..over.len()).step_by(bay) {
            let frame = |out: f32, up: f32| {
                Transform::from_translation(on(k, out, up)).looking_to(ahead(k), Vec3::Y)
            };
            slab(
                &mut mesh,
                frame(wall + 0.6, front / 2.0 - 1.0),
                Vec3::new(1.0, front + 2.0, 0.75),
                CONCRETE,
            );
            slab(
                &mut mesh,
                frame(wall + 0.6, front - 0.25),
                Vec3::new(1.5, 0.5, 1.2),
                CONCRETE,
            );
            let (a, b) = (on(k, -wall, back - 0.3), on(k, edge - 0.5, front - 0.3));
            let long = a.distance(b);
            let beam = Transform::from_translation((a + b) / 2.0)
                .looking_to(ahead(k), (b - a).cross(ahead(k)).normalize_or(Vec3::Y));
            slab(&mut mesh, beam, Vec3::new(long, 0.6, 0.45), CONCRETE);
        }
        // Its fronts: a frame round the road, and the slope's end behind it.
        for (k, out) in [(0, -1.0), (over.len() - 1, 1.0)] {
            let out = ahead(k) * out;
            let face = |mesh: &mut MeshBuilder, corners: [(f32, f32); 4], color: Color| {
                let corners = corners.map(|(x, y)| on(k, x, y) + out * 0.3);
                flat(mesh, corners, out, color);
            };
            let top = front + 1.1;
            face(
                &mut mesh,
                [
                    (-wall, back),
                    (edge, front),
                    (edge, top),
                    (-wall, back + 2.0),
                ],
                CONCRETE,
            );
            let far = -wall - SLOPE;
            face(
                &mut mesh,
                [
                    (-wall, -2.0),
                    (-wall, back + 2.0),
                    (far, back + 5.1),
                    (far, -2.0),
                ],
                STONE,
            );
            let frame = Transform::from_translation(on(k, -wall - 0.4, back / 2.0) + out * 0.35)
                .looking_to(out, Vec3::Y);
            slab(&mut mesh, frame, Vec3::new(0.9, back + 1.0, 0.7), CONCRETE);
        }
        mesh
    }

    /// The ground it takes, for no tree to stand on it or through it.
    pub fn takes(&self, track: &Track) -> Vec<(Vec2, f32)> {
        (self.over(track).iter().step_by(5))
            .flat_map(|&index| {
                [-22.0, 13.0, 24.0]
                    .map(|out| (track.offset_point(index, self.open.sign() * out), 9.0))
            })
            .collect()
    }
}
