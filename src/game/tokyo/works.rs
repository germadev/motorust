//! What Tokio de Noche's road goes over and under: its lamps and signs; the
//! great crossing's stripes, and the streets that cross it; and the lanterns
//! hung over the narrow ones.

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::Span;
use motorust_engine::world::terrain::Terrain;

use super::Across;
use super::blocks::lantern;
use super::kit::*;

/// Lamps over the road along `span`, on both sides by turns, `every` metres
/// one from the next.
pub fn lamps(city: &mut City, pools: &mut Pools, track: &Track, span: Span, every: f32) {
    let long = span.length(track.lap_length());
    for k in 0..(long / every) as u32 {
        let index = track.index_at(span.from + k as f32 * every);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let road = track.surface_point(index, 0.0).y;
        let at = |out: f32, up: f32| {
            let point = track.offset_point(index, side * out);
            Vec3::new(point.x, road + up, point.y)
        };
        let out = track.wall() + 0.9;
        let mesh = city.at(at(out, 0.0).xz());
        bar(mesh, at(out, -1.2), at(out, 8.6), 0.2, STEEL);
        bar(mesh, at(out, 8.6), at(out - 2.6, 9.2), 0.16, STEEL);
        mesh.beam(at(out - 2.2, 9.05), at(out - 4.0, 9.35), 0.5, 0.16, STEEL);
        mesh.beam(at(out - 2.3, 8.94), at(out - 3.9, 9.22), 0.4, 0.1, LAMP);
        let along = span.from + k as f32 * every;
        on_road(
            pools,
            track,
            (along, side * (out - 4.8)),
            Vec2::new(12.5, 7.0),
            WARM * 0.07,
        );
    }
}

/// What the light of its lamps is like, on the ground.
const WARM: Vec3 = Vec3::new(1.0, 0.8, 0.6);

/// Throws light on the road, `across` metres from its middle `along` it, and
/// as far as its walls.
pub fn on_road(
    pools: &mut Pools,
    track: &Track,
    (along, across): (f32, f32),
    size: Vec2,
    color: Vec3,
) {
    let wall = track.wall() - 0.3;
    pools.throw(size, color, |on| {
        let index = track.index_at((along + on.x).rem_euclid(track.lap_length()));
        track.surface_point(index, (across + on.y).clamp(-wall, wall))
    });
}

/// A sign over the motorway, on its own gantry, saying where it goes.
pub fn road_sign(city: &mut City, track: &Track, along: f32, said: [u32; 2]) {
    let index = track.index_at(along);
    let road = track.surface_point(index, 0.0).y;
    let at = |out: f32, up: f32| {
        let point = track.offset_point(index, out);
        Vec3::new(point.x, road + up, point.y)
    };
    let out = track.wall() + 0.9;
    let mesh = city.at(at(0.0, 0.0).xz());
    for side in [-1.0, 1.0] {
        bar(mesh, at(side * out, -1.2), at(side * out, 9.6), 0.4, STEEL);
    }
    for up in [8.7, 9.6] {
        bar(mesh, at(-out, up), at(out, up), 0.28, STEEL);
    }
    // They face those who come.
    let across = (at(1.0, 0.0) - at(0.0, 0.0)).normalize_or(Vec3::X);
    let back = across.cross(Vec3::Y);
    for (k, out) in [4.4, -4.4].into_iter().enumerate() {
        let come = at(out, 8.6) - ahead(track, index) * 0.35;
        let facing = -ahead(track, index);
        let turned = Transform::from_translation(come).looking_to(-facing, Vec3::Y);
        let size = Vec2::new(8.0, 2.0);
        slab(mesh, turned, size.extend(0.2), DARK);
        let front = turned * Transform::from_xyz(0.0, 0.0, 0.13);
        sign(mesh, front, size, Said::Lying(said[k]), (0.1, 0.8, 0.42));
        debug_assert!(back.dot(facing).abs() > 0.9);
    }
}

/// The way the lap goes at `index`, level.
pub fn ahead(track: &Track, index: usize) -> Vec3 {
    let n = track.sample_count();
    let [a, b] = [index + n - 1, index + 1].map(|k| track.offset_point(k % n, 0.0));
    let way = (b - a).normalize_or(Vec2::Y);
    Vec3::new(way.x, 0.0, way.y)
}

/// How far over the road what is painted on it lies (m).
const LAID: f32 = 0.07;

/// A great crossing at `along`: stripes across the road before and after it,
/// and from corner to corner of it.
pub fn crossing(city: &mut City, track: &Track, along: f32) {
    let half = track.half_width();
    let at = |on: Vec2| {
        // (Metres along the lap from it, and across.)
        let index = track.index_at(along + on.x);
        let off = along + on.x - track.lap_along_at(index);
        let lap = track.lap_length();
        let off = (off + lap / 2.0).rem_euclid(lap) - lap / 2.0;
        track.surface_point(index, on.y) + ahead(track, index) * off + Vec3::Y * LAID
    };
    let mesh = city.at(at(Vec2::ZERO).xz());
    let mut stripe = |a: Vec2, b: Vec2, wide: f32| {
        let side = (b - a).perp().normalize_or(Vec2::X) * wide / 2.0;
        // In short lengths, to lie on the road's crown.
        let parts = (a.distance(b) / 1.5).ceil();
        for part in 0..parts as u32 {
            let [p, q] = [part, part + 1].map(|k| a.lerp(b, k as f32 / parts));
            let corners = [p - side, p + side, q + side, q - side].map(|on| (at(on), on));
            mesh.quad(corners, Vec3::Y, STRIPE);
        }
    };
    let count = (half / 1.0) as i32;
    for k in -count..=count {
        let across = k as f32 * 1.0;
        for near in [-15.0, 11.0] {
            stripe(Vec2::new(near, across), Vec2::new(near + 4.0, across), 0.5);
        }
    }
    // Those from corner to corner, cut short where they meet.
    for k in -9..=9 {
        let t = k as f32 / 9.0;
        for way in [-1.0, 1.0] {
            if way < 0.0 && t.abs() < 0.28 {
                continue;
            }
            let middle = Vec2::new(t * 8.5, way * t * (half - 1.0));
            let long = Vec2::new(8.5, way * (half - 1.0)).normalize().perp();
            stripe(middle - long * 1.5, middle + long * 1.5, 0.42);
        }
    }
}

const STRIPE: Color = of(0.72, 0.72, 0.69, PAINTED);

/// What is on a street across the road, on either side of it: the crossing
/// before it, its lamps, and what waits there for the race to go by.
pub fn side_street(
    city: &mut City,
    pools: &mut Pools,
    track: &Track,
    terrain: &Terrain,
    across: &Across,
    seed: u32,
    great: bool,
) {
    let on = |along: f32, left: f32, up: f32| {
        let at = across.place(along, left);
        Vec3::new(at.x, terrain.height(at) + up, at.y)
    };
    let wall = track.wall();
    for side in [-1.0, 1.0] {
        let dry = |out: f32| {
            let at = across.place(0.0, side * out);
            terrain.height(at) > terrain.water_level(at) + 0.8
                && track.distance_to_centerline(at) > wall + 2.0
        };
        let near = wall + 2.6;
        let mesh = city.at(on(0.0, side * near, 0.0).xz());
        let wide = Across::HALF - 2.6;
        let count = wide as i32;
        for k in -count..=count {
            let x = k as f32;
            let ends = [near, near + if great { 5.0 } else { 3.4 }];
            let corners = [
                (x - 0.25, ends[0]),
                (x + 0.25, ends[0]),
                (x + 0.25, ends[1]),
                (x - 0.25, ends[1]),
            ]
            .map(|(x, out)| (on(x, side * out, 0.05), Vec2::new(x, out)));
            mesh.quad(corners, Vec3::Y, STRIPE);
        }
        // Those that wait, and further off those that have gone.
        let toward = across.left.extend(0.0).xzy() * -side;
        for k in 0..11 {
            let random = |n: u32| random01(seed * 131 + k * 7 + n + (side > 0.0) as u32 * 900);
            let lane = if k % 2 == 0 { -2.1 } else { 2.1 };
            let row = (k / 2) as f32;
            let out = near + 8.5 + 6.6 * row + 1.2 * random(0);
            if !dry(out) || random(1) < 0.12 {
                continue;
            }
            // (Kept to the left, as they drive there.)
            let comes = (lane > 0.0) == (toward.xz().perp().dot(across.ahead) < 0.0);
            let way = if comes { toward } else { -toward };
            let at =
                Transform::from_translation(on(lane, side * out, 0.0)).looking_to(way, Vec3::Y);
            let mesh = city.at(at.translation.xz());
            car(mesh, at, random(2));
            let light = if comes {
                Vec3::new(0.16, 0.14, 0.1)
            } else {
                Vec3::new(0.12, 0.012, 0.008)
            };
            let before = out + if comes { -4.6 } else { -3.4 };
            pools.throw(Vec2::new(1.8, 2.6), light, |p| {
                on(lane + p.x, side * (before + p.y), 0.0)
            });
        }
        // Its lamps, by turns.
        for k in 0..6 {
            let out = wall + 14.0 + 21.0 * k as f32;
            if !dry(out) {
                continue;
            }
            let x = (Across::HALF - 1.4) * if k % 2 == 0 { 1.0 } else { -1.0 };
            let (foot, head) = (on(x, side * out, 0.0), on(x, side * out, 6.4));
            let arm = on(0.6 * x, side * out, 6.7);
            let mesh = city.at(foot.xz());
            bar(mesh, foot, head, 0.16, STEEL);
            bar(mesh, head, arm, 0.12, STEEL);
            boxed(
                mesh,
                arm - Vec3::new(0.35, 0.1, 0.35),
                arm + Vec3::new(0.35, 0.06, 0.35),
                LAMP,
            );
            let size = Vec2::new(8.0, 9.0);
            pools.throw(size, Vec3::new(0.13, 0.11, 0.08), |p| {
                on(p.x, side * (out + p.y), 0.0)
            });
        }
    }
}

/// A car, its foot at `at`, the way it goes its -Z: a taxi, or another's.
fn car(mesh: &mut MeshBuilder, at: Transform, random: f32) {
    let taxi = random < 0.55;
    let paint = match (random * 40.0) as u32 {
        k if k < 9 => of(0.62, 0.42, 0.03, LIT_UP),
        k if k < 16 => of(0.05, 0.07, 0.16, LIT_UP),
        k if k < 22 => of(0.08, 0.3, 0.16, LIT_UP),
        k if k % 3 == 0 => of(0.5, 0.5, 0.52, LIT_UP),
        k if k % 3 == 1 => of(0.06, 0.06, 0.07, LIT_UP),
        _ => of(0.4, 0.05, 0.04, LIT_UP),
    };
    let mut put = |x: f32, y: f32, z: f32, size: Vec3, color: Color| {
        slab(mesh, at * Transform::from_xyz(x, y, z), size, color);
    };
    put(0.0, 0.62, 0.0, Vec3::new(1.72, 0.62, 4.5), paint);
    put(0.0, 0.26, 0.0, Vec3::new(1.6, 0.16, 4.1), DARK);
    put(0.0, 1.13, 0.25, Vec3::new(1.5, 0.5, 2.3), DARK);
    put(0.0, 1.42, 0.3, Vec3::new(1.42, 0.1, 1.9), paint);
    for side in [-1.0, 1.0] {
        for z in [-1.4, 1.4] {
            put(0.76 * side, 0.32, z, Vec3::new(0.24, 0.64, 0.64), DARK);
        }
        let size = Vec3::new(0.34, 0.18, 0.06);
        put(0.62 * side, 0.68, -2.26, size, of(1.0, 0.94, 0.8, LIGHT));
        put(0.62 * side, 0.74, 2.26, size, of(1.0, 0.05, 0.03, LIGHT));
    }
    if taxi {
        let lamp = of(1.0, 0.86, 0.5, LIGHT);
        put(0.0, 1.56, 0.1, Vec3::new(0.5, 0.18, 0.2), lamp);
    }
}

/// Lanterns hung over the road along `span`, on a string from side to side
/// every `every` metres.
pub fn lanterns(city: &mut City, pools: &mut Pools, track: &Track, span: Span, every: f32) {
    let long = span.length(track.lap_length());
    for k in 0..(long / every) as u32 {
        let index = track.index_at(span.from + (k as f32 + 0.5) * every);
        let road = track.surface_point(index, 0.0).y - track.lift(index).max(0.0);
        let out = track.wall() + 1.0;
        let at = |t: f32, up: f32| {
            let point = track.offset_point(index, t * out);
            Vec3::new(point.x, road + up, point.y)
        };
        let mesh = city.at(at(0.0, 0.0).xz());
        for side in [-1.0, 1.0] {
            bar(mesh, at(side, -1.5), at(side, 9.2), 0.18, DARK);
        }
        let sag = |t: f32| 9.0 - 1.1 * (1.0 - t * t);
        for part in 0..8 {
            let (a, b) = (part as f32 / 4.0 - 1.0, part as f32 / 4.0 - 0.75);
            bar(mesh, at(a, sag(a)), at(b, sag(b)), 0.05, DARK);
        }
        for hung in 0..7 {
            let t = (hung as f32 - 3.0) / 3.6;
            let color = if (hung + k) % 3 == 0 { PAPER } else { LANTERN };
            lantern(mesh, at(t, sag(t) - 0.55), 0.38, color, 8);
        }
        let along = span.from + (k as f32 + 0.5) * every;
        let red = Vec3::new(1.0, 0.52, 0.32) * 0.06;
        on_road(pools, track, (along, 0.0), Vec2::new(8.5, 11.0), red);
    }
}

/// Machines that sell drinks, beside the road along `span`, in twos and
/// threes against what is behind them.
pub fn machines(city: &mut City, track: &Track, terrain: &Terrain, span: Span, out: f32) {
    use motorust_engine::geometry::random01;
    let long = span.length(track.lap_length());
    for k in 0..(long / 26.0) as u32 {
        let random = |n: u32| random01(k * 37 + n + span.from as u32);
        let side = if random(0) < 0.5 { 1.0 } else { -1.0 };
        for each in 0..1 + (random(1) * 2.99) as u32 {
            let along = span.from + k as f32 * 26.0 + 9.0 * random(2) + 1.25 * each as f32;
            let index = track.index_at(along);
            let point = track.offset_point(index, side * out);
            if track.nearest(point).distance < out - 1.0 {
                continue;
            }
            let to_road = track.offset_point(index, 0.0) - point;
            let at = Transform::from_xyz(point.x, terrain.height(point), point.y)
                .with_rotation(Quat::from_rotation_y(to_road.x.atan2(to_road.y)));
            let mut mesh = MeshBuilder::default();
            let (r, g, b) = [(0.7, 0.07, 0.05), (0.8, 0.8, 0.82), (0.05, 0.2, 0.6)]
                [(3.0 * random(5 + each)) as usize % 3];
            let body = Transform::from_xyz(0.0, 0.92, 0.0);
            slab(
                &mut mesh,
                body,
                Vec3::new(1.1, 1.84, 0.75),
                of(r, g, b, PAINTED),
            );
            let window = Transform::from_xyz(0.0, 1.25, 0.39);
            slab(
                &mut mesh,
                window,
                Vec3::new(0.95, 0.95, 0.03),
                of(0.7, 0.85, 1.0, LIGHT),
            );
            for row in 0..3 {
                for can in 0..6 {
                    let (r, g, b) = NEON[(can + 2 * row + each as usize) % NEON.len()];
                    let on = Vec3::new(-0.38 + 0.152 * can as f32, 0.97 + 0.28 * row as f32, 0.42);
                    let color = of(0.4 * r, 0.4 * g, 0.4 * b, PAINTED);
                    boxed(
                        &mut mesh,
                        on - Vec3::new(0.05, 0.08, 0.02),
                        on + Vec3::new(0.05, 0.08, 0.02),
                        color,
                    );
                }
            }
            city.stand(mesh, at);
        }
    }
}
