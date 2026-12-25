//! Rounded shapes built in code, for the themes that make some of what stands
//! round their circuits themselves.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use motorust_engine::world::quads::MeshBuilder;

/// A point of a surface: its colour, and what its material is told there, in
/// place of a position on a texture (nothing, of a plain colour).
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub color: Color,
    pub told: Vec2,
}

impl Paint {
    pub fn new(color: Color, told: Vec2) -> Self {
        Self { color, told }
    }

    /// The same, `share` of it another colour.
    pub fn mixed(self, color: Color, share: f32) -> Self {
        Self {
            color: self.color.mix(&color, share.clamp(0.0, 1.0)),
            ..self
        }
    }

    /// The same, so many times as bright.
    pub fn shaded(self, light: f32) -> Self {
        let color = self.color.to_linear() * light;
        Self {
            color: color.with_alpha(1.0).into(),
            ..self
        }
    }
}

impl From<Color> for Paint {
    fn from(color: Color) -> Self {
        Self::new(color, Vec2::ZERO)
    }
}

/// A surface in `across` by `up` pieces: where it is, and how painted, at each
/// `(u, v)` from (0, 0) to (1, 1). It faces the way it does when `u` goes
/// round from +X to +Z and `v` goes up.
pub fn surface(
    mesh: &mut MeshBuilder,
    (across, up): (usize, usize),
    at: impl Fn(f32, f32) -> Vec3,
    paint: impl Fn(f32, f32) -> Paint,
) {
    const NEAR: f32 = 2e-3;
    mesh.sheet((across, up), |column, row| {
        let (u, v) = (column as f32 / across as f32, row as f32 / up as f32);
        // (Its slopes a little inside its ends, for the poles to have one.)
        let (a, b) = (u, v.clamp(2.0 * NEAR, 1.0 - 2.0 * NEAR));
        let slope_u = at(a + NEAR, b) - at(a - NEAR, b);
        let slope_v = at(a, b + NEAR) - at(a, b - NEAR);
        let facing = slope_v.cross(slope_u).normalize_or(Vec3::Y);
        let Paint { color, told } = paint(u, v);
        (at(u, v), facing, told, color)
    });
}

/// `n` + 1 points along a smooth line through `points`.
pub fn curve(points: &[Vec3], n: usize) -> Vec<Vec3> {
    let last = points.len() - 1;
    (0..=n)
        .map(|k| {
            let along = k as f32 / n as f32 * last as f32;
            let piece = (along as usize).min(last - 1);
            let t = along - piece as f32;
            let of = |k: isize| points[(piece as isize + k).clamp(0, last as isize) as usize];
            let (a, b, c, d) = (of(-1), of(0), of(1), of(2));
            b + 0.5
                * t
                * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        })
        .collect()
}

/// A smooth outline through `profile` (how far out, how high), at `t` of it
/// (0 to 1).
pub fn outline(profile: &[(f32, f32)], t: f32) -> Vec2 {
    let last = profile.len() - 1;
    let along = t.clamp(0.0, 1.0) * last as f32;
    let piece = (along as usize).min(last - 1);
    let t = along - piece as f32;
    let of = |k: isize| {
        let (out, high) = profile[(piece as isize + k).clamp(0, last as isize) as usize];
        Vec2::new(out, high)
    };
    let (a, b, c, d) = (of(-1), of(0), of(1), of(2));
    let point =
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
    point.max(Vec2::new(0.0, f32::MIN))
}

/// A rope along `line`, in so many `sides`, as thick (its radius, m) and as
/// painted as is told at each point along it (0 to 1).
pub fn rope(
    mesh: &mut MeshBuilder,
    line: &[Vec3],
    sides: usize,
    thick: impl Fn(f32) -> f32,
    paint: impl Fn(f32) -> Paint,
) {
    let last = line.len() - 1;
    // Which way is across it, turned as little as can be from point to point.
    let mut across: Vec<(Vec3, Vec3)> = Vec::with_capacity(line.len());
    for k in 0..=last {
        let way = (line[(k + 1).min(last)] - line[k.saturating_sub(1)]).normalize_or(Vec3::Y);
        let before = across.last().map(|(before, _)| *before);
        let side = before
            .map(|before: Vec3| before.reject_from(way))
            .filter(|side| side.length_squared() > 1e-6)
            .unwrap_or_else(|| way.any_orthonormal_vector())
            .normalize();
        across.push((side, way.cross(side)));
    }
    mesh.sheet((sides, last), |column, row| {
        let along = row as f32 / last as f32;
        let round = TAU * column as f32 / sides as f32;
        let (side, up) = across[row];
        let facing = side * round.cos() + up * round.sin();
        let Paint { color, told } = paint(along);
        (line[row] + facing * thick(along), facing, told, color)
    });
}

/// A tube through `points`, from `thick` to `thin` metres of radius.
pub fn tube(
    mesh: &mut MeshBuilder,
    points: &[Vec3],
    thick: f32,
    thin: f32,
    paint: impl Into<Paint>,
) {
    let paint = paint.into();
    rope(mesh, points, 7, |along| thick.lerp(thin, along), |_| paint);
}

/// What is turned round an upright line from `foot`: its `profile`, from the
/// bottom up, as (how far out, how high) in metres, in so many `sides`, each
/// stretch of it painted as it is told.
pub fn turned<P: Into<Paint>>(
    mesh: &mut MeshBuilder,
    foot: Vec3,
    profile: &[(f32, f32)],
    sides: usize,
    paint: impl Fn(usize) -> P,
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
        let Paint { color, told } = paint(k - 1).into();
        mesh.sheet((sides, 1), |side, row| {
            let out = Vec2::from_angle(TAU * side as f32 / sides as f32);
            let out = Vec3::new(out.x, 0.0, out.y);
            let (far, high) = profile[k - 1 + row];
            let slope = facing(k - 1 + row);
            (
                foot + out * far + Vec3::Y * high,
                (out * slope.x + Vec3::Y * slope.y).normalize_or(Vec3::Y),
                told,
                color,
            )
        });
    }
}

/// A ball round `middle`, as big as `size` each way (m).
pub fn ball(
    mesh: &mut MeshBuilder,
    middle: Vec3,
    size: Vec3,
    sides: usize,
    paint: impl Into<Paint>,
) {
    let Paint { color, told } = paint.into();
    let rings = sides / 2;
    mesh.sheet((sides, rings), |side, ring| {
        let (up, round) = (
            PI * ring as f32 / rings as f32,
            TAU * side as f32 / sides as f32,
        );
        let out = Vec3::new(up.sin() * round.cos(), -up.cos(), up.sin() * round.sin());
        (middle + out * size, (out / size).normalize(), told, color)
    });
}

/// A block `size` metres each way, its middle and which way it is turned
/// where `at` says.
pub fn block(mesh: &mut MeshBuilder, at: Transform, size: Vec3, paint: impl Into<Paint>) {
    let Paint { color, told } = paint.into();
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for way in [1.0, -1.0] {
            let out = axis * way;
            let (a, b) = (axis.zxy(), axis.yzx());
            let corner =
                |s: f32, t: f32| (at.transform_point((out + a * s + b * t) * size / 2.0), told);
            mesh.quad(
                [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                at.rotation * out,
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn points_of(mesh: MeshBuilder) -> Vec<Vec3> {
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
        assert!((points_of(mesh).iter()).all(|point| (point.distance(middle) - 3.0).abs() < 1e-3));
        let mut mesh = MeshBuilder::default();
        let profile = [(2.0, 0.0), (3.0, 4.0), (0.0, 6.0)];
        turned(&mut mesh, middle, &profile, 10, |_| Color::WHITE);
        let points = points_of(mesh);
        let far = |point: &Vec3| (point.xz() - middle.xz()).length();
        let widest = points.iter().map(far).fold(0.0, f32::max);
        assert!((widest - 3.0).abs() < 1e-3);
        assert!((points.iter()).all(|point| (-1e-3..=6.001).contains(&(point.y - middle.y))));
    }

    #[test]
    fn a_surface_faces_out_of_what_it_goes_round() {
        let mut mesh = MeshBuilder::default();
        surface(
            &mut mesh,
            (12, 6),
            |u, v| {
                let (round, up) = (TAU * u, PI * v);
                Vec3::new(up.sin() * round.cos(), -up.cos(), up.sin() * round.sin())
            },
            |_, _| Color::WHITE.into(),
        );
        let mesh = mesh.build();
        let read = |name| match mesh.attribute(name) {
            Some(VertexAttributeValues::Float32x3(list)) => list.clone(),
            _ => panic!("a mesh has positions and normals"),
        };
        let (points, normals) = (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL));
        for (point, normal) in points.into_iter().zip(normals) {
            assert!(Vec3::from(point).dot(Vec3::from(normal)) > 0.95);
        }
    }

    #[test]
    fn a_curve_goes_through_its_points_and_a_block_is_as_big_as_it_is_told() {
        let points = [
            Vec3::ZERO,
            Vec3::new(1.0, 2.0, 0.0),
            Vec3::new(3.0, 0.0, 1.0),
        ];
        let line = curve(&points, 8);
        for (at, on) in [(0, 0), (4, 1), (8, 2)] {
            assert!(line[at].distance(points[on]) < 1e-5);
        }
        let mut mesh = MeshBuilder::default();
        let size = Vec3::new(1.0, 2.0, 5.0);
        block(&mut mesh, Transform::default(), size, Color::WHITE);
        assert!((points_of(mesh).iter()).all(|p| p.abs().distance(size / 2.0) < 1e-5));
    }

    #[test]
    fn a_tube_keeps_to_its_line() {
        let mut mesh = MeshBuilder::default();
        let line: Vec<Vec3> = (0..9)
            .map(|k| Vec3::new(k as f32, (k as f32 * 0.7).sin(), 0.0))
            .collect();
        tube(&mut mesh, &line, 0.5, 0.2, Color::WHITE);
        for point in points_of(mesh) {
            let near = line.iter().map(|on| on.distance(point));
            assert!(near.fold(f32::MAX, f32::min) < 0.51);
        }
    }
}
