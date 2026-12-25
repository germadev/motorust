//! Rounded shapes built in code, for the themes that make some of what stands
//! round their circuits themselves.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use motorust_engine::world::quads::MeshBuilder;

/// A tube through `points`, from `thick` to `thin` metres of radius.
pub fn tube(mesh: &mut MeshBuilder, points: &[Vec3], thick: f32, thin: f32, color: Color) {
    const ROUND: usize = 7;
    let last = points.len() - 1;
    let ring = |k: usize| {
        let way = (points[(k + 1).min(last)] - points[k.saturating_sub(1)]).normalize_or_zero();
        let across = way.any_orthonormal_vector();
        let up = way.cross(across);
        let radius = thick.lerp(thin, k as f32 / last as f32);
        (0..=ROUND).map(move |n| {
            let round = TAU * n as f32 / ROUND as f32;
            let facing = across * round.cos() + up * round.sin();
            (points[k] + radius * facing, facing, Vec2::ZERO)
        })
    };
    for k in 0..last {
        let near: Vec<_> = ring(k).collect();
        // (From one ring to the next, the corners closest together.)
        let far: Vec<_> = ring(k + 1).collect();
        let turn = (0..ROUND)
            .min_by(|&a, &b| {
                let apart = |turn: usize| (far[turn].1 - near[0].1).length();
                apart(a).total_cmp(&apart(b))
            })
            .unwrap_or(0);
        let same = far[(turn + 1) % ROUND].1.dot(near[1].1)
            >= far[(turn + ROUND - 1) % ROUND].1.dot(near[1].1);
        let of = |n: usize| match same {
            true => far[(turn + n) % ROUND],
            false => far[(turn + ROUND * 2 - n) % ROUND],
        };
        for n in 0..ROUND {
            mesh.smooth_quad([near[n], near[n + 1], of(n + 1), of(n)], color);
        }
    }
}

/// What is turned round an upright line from `foot`: its `profile`, from the
/// bottom up, as (how far out, how high) in metres, in so many `sides`, each
/// stretch of it of its own colour.
pub fn turned(
    mesh: &mut MeshBuilder,
    foot: Vec3,
    profile: &[(f32, f32)],
    sides: usize,
    color: impl Fn(usize) -> Color,
) {
    // (Its slope at each point, for it to look round.)
    let facing = |k: usize| {
        let (a, b) = (
            profile[k.saturating_sub(1)],
            profile[(k + 1).min(profile.len() - 1)],
        );
        Vec2::new(b.1 - a.1, a.0 - b.0).normalize_or(Vec2::X)
    };
    for k in 1..profile.len() {
        for side in 0..sides {
            let corner = |k: usize, side: usize| {
                let out = Vec2::from_angle(TAU * side as f32 / sides as f32);
                let out = Vec3::new(out.x, 0.0, out.y);
                let slope = facing(k);
                (
                    foot + out * profile[k].0 + Vec3::Y * profile[k].1,
                    (out * slope.x + Vec3::Y * slope.y).normalize_or(Vec3::Y),
                    Vec2::ZERO,
                )
            };
            mesh.smooth_quad(
                [
                    corner(k - 1, side),
                    corner(k - 1, side + 1),
                    corner(k, side + 1),
                    corner(k, side),
                ],
                color(k - 1),
            );
        }
    }
}

/// A ball round `middle`, as big as `size` each way (m).
pub fn ball(mesh: &mut MeshBuilder, middle: Vec3, size: Vec3, sides: usize, color: Color) {
    let rings = sides / 2;
    let corner = |ring: usize, side: usize| {
        let (up, round) = (
            PI * ring as f32 / rings as f32,
            TAU * side as f32 / sides as f32,
        );
        let out = Vec3::new(up.sin() * round.cos(), -up.cos(), up.sin() * round.sin());
        (middle + out * size, (out / size).normalize(), Vec2::ZERO)
    };
    for ring in 0..rings {
        for side in 0..sides {
            mesh.smooth_quad(
                [
                    corner(ring, side),
                    corner(ring, side + 1),
                    corner(ring + 1, side + 1),
                    corner(ring + 1, side),
                ],
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn points(mesh: MeshBuilder) -> Vec<Vec3> {
        let mesh = mesh.build();
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("a mesh has positions");
        };
        points.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn a_ball_is_round_and_what_is_turned_as_wide_as_it_is_told() {
        let mut mesh = MeshBuilder::default();
        let middle = Vec3::new(4.0, 5.0, -2.0);
        ball(&mut mesh, middle, Vec3::splat(3.0), 12, Color::WHITE);
        assert!((points(mesh).iter()).all(|point| (point.distance(middle) - 3.0).abs() < 1e-3));
        let mut mesh = MeshBuilder::default();
        let profile = [(2.0, 0.0), (3.0, 4.0), (0.0, 6.0)];
        turned(&mut mesh, middle, &profile, 10, |_| Color::WHITE);
        let points = points(mesh);
        let far = |point: &Vec3| (point.xz() - middle.xz()).length();
        let widest = points.iter().map(far).fold(0.0, f32::max);
        assert!((widest - 3.0).abs() < 1e-3);
        assert!((points.iter()).all(|point| (-1e-3..=6.001).contains(&(point.y - middle.y))));
    }

    #[test]
    fn a_tube_keeps_to_its_line() {
        let mut mesh = MeshBuilder::default();
        let line: Vec<Vec3> = (0..9)
            .map(|k| Vec3::new(k as f32, (k as f32 * 0.7).sin(), 0.0))
            .collect();
        tube(&mut mesh, &line, 0.5, 0.2, Color::WHITE);
        for point in points(mesh) {
            let near = line.iter().map(|on| on.distance(point));
            assert!(near.fold(f32::MAX, f32::min) < 0.51);
        }
    }
}
