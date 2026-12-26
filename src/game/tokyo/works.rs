//! What Tokio de Noche's road goes on and through: the bay's bridge, its
//! towers and cables all lit; the tunnel, with its strips of light; the
//! motorway's lamps and signs; the great crossing's stripes; and the lanterns
//! hung over the old quarter's streets.

use bevy::prelude::*;

use motorust_engine::track::Track;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::Span;
use motorust_engine::world::terrain::{SEA_LEVEL, Terrain};

use super::blocks::lantern;
use super::kit::*;

/// A bridge hung from its towers by cables straight to its deck, for one
/// that bends as it goes: over what stretch of the lap it is lit, where its
/// towers stand (m along the lap), how far to either side of each its cables
/// go, and how high they are over the road (m).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stayed {
    pub span: Span,
    pub towers: (f32, f32),
    pub reach: f32,
    pub high: f32,
}

/// How far past the road's walls its cables come down, and how far apart
/// they are (m); how far from a tower's foot the first is.
const CABLE_OUT: f32 = 2.4;
const CABLES: f32 = 11.0;
const FIRST_CABLE: f32 = 20.0;
/// From how much of a tower's height on its two legs are one.
const JOINED: f32 = 0.6;

impl Stayed {
    /// Its cables on each side of a tower: how far along the road from it
    /// each comes down, and how high up the tower it starts, over the road
    /// (m).
    pub fn cables(&self) -> Vec<(f32, f32)> {
        let count = ((self.reach - FIRST_CABLE) / CABLES).round() as u32;
        (0..=count)
            .map(|k| {
                let t = k as f32 / count as f32;
                let up = (JOINED + 0.05).lerp(0.97, t) * self.high;
                (FIRST_CABLE.lerp(self.reach, t), up)
            })
            .collect()
    }

    pub fn build(&self, city: &mut City, track: &Track, terrain: &Terrain) {
        let long = self.span.length(track.lap_length());
        let out = track.wall() + CABLE_OUT;
        let at = |into: f32, lateral: f32, up: f32| {
            let index = track.index_at(self.span.from + into);
            let point = track.offset_point(index, lateral);
            let road = track.surface_point(index, 0.0).y;
            Vec3::new(point.x, road + up, point.y)
        };
        // The truss under the edges of its deck, lit along it.
        let count = (long / 13.0).round() as u32;
        let into = |k: u32| long * k as f32 / count as f32;
        for side in [-1.0, 1.0] {
            for k in 0..count {
                let (a, b) = (into(k), into(k + 1));
                let mesh = city.at(at(a, 0.0, 0.0).xz());
                let (top, low) = (-0.9, -4.4);
                let middle = (a + b) / 2.0;
                for (p, q, thick) in [
                    ((a, top), (b, top), 0.7),
                    ((a, low), (b, low), 0.7),
                    ((a, low), (middle, top), 0.4),
                    ((middle, top), (b, low), 0.4),
                ] {
                    let ends = [p, q].map(|(into, up)| at(into, side * out, up));
                    bar(mesh, ends[0], ends[1], thick, WHITE);
                }
                let glow = [a, b].map(|into| at(into, side * (out + 0.42), top));
                bar(mesh, glow[0], glow[1], 0.16, DECK_LIGHT);
                if k % 2 == 0 {
                    // What carries it across, under the road.
                    let ends = [-1.0, 1.0].map(|side| at(a, side * out, low));
                    bar(mesh, ends[0], ends[1], 0.6, WHITE);
                }
            }
        }
        for along in [self.towers.0, self.towers.1] {
            let index = track.index_at(along);
            let road = track.surface_point(index, 0.0);
            let foot = terrain.height(road.xz()).min(SEA_LEVEL) - 4.0 - road.y;
            let into = along - self.span.from;
            let ahead = (at(into + 2.0, 0.0, 0.0) - at(into - 2.0, 0.0, 0.0))
                .with_y(0.0)
                .normalize_or(Vec3::Z);
            for side in [-1.0, 1.0] {
                for (far, up) in self.cables() {
                    for way in [-1.0, 1.0] {
                        let ends = [at(into, 0.0, up), at(into + way * far, side * out, -0.6)];
                        let mesh = city.at(ends[0].lerp(ends[1], 0.5).xz());
                        bar(mesh, ends[0], ends[1], 0.2, CABLE);
                        let low = ends[1] + Vec3::Y * 0.7;
                        boxed(mesh, low - 0.22, low + 0.22, COOL);
                    }
                }
            }
            let mesh = city.at(road.xz());
            // Its legs, from outside the road in to one another over it, and
            // on up as one: in stages, lit from the deck, bluer up to its top.
            const STAGES: u32 = 10;
            let leg = |t: f32| {
                let lateral = (out + 2.6) * (1.0 - t / JOINED).max(0.0);
                (lateral, t * self.high)
            };
            for stage in 0..STAGES {
                let (a, b) = (stage as f32, stage as f32 + 1.0);
                let [a, b] = [a, b].map(|k| k / STAGES as f32);
                let t = (a + b) / 2.0;
                let glow = of(0.2, 0.3 + 0.14 * t, 0.5 + 0.4 * t, LIGHT);
                let one = a > JOINED - 0.05;
                for side in [-1.0, 1.0] {
                    if one && side > 0.0 {
                        continue;
                    }
                    let [low, high] = [a, b].map(|t| {
                        let (lateral, up) = leg(t);
                        at(into, side * lateral, up - 2.0)
                    });
                    let along = (high - low).normalize();
                    let turned = Transform::from_translation((low + high) / 2.0).with_rotation(
                        Quat::from_mat3(&Mat3::from_cols(
                            along.cross(-ahead).normalize(),
                            along,
                            -ahead,
                        )),
                    );
                    let tall = low.distance(high) + 0.4;
                    let wide = if one { 4.2 } else { 2.7 };
                    let deep = 4.6 - 1.4 * t;
                    slab(mesh, turned, Vec3::new(wide, tall, deep), TOWER_LIT);
                    // The strips of light up its faces.
                    let strip = Vec3::new(0.5, tall - 0.8, deep + 0.14);
                    slab(mesh, turned, strip, glow);
                }
            }
            for side in [-1.0, 1.0] {
                let (lateral, _) = leg(0.0);
                let pier = at(into, side * lateral, (foot - 1.0) / 2.0);
                let turned = Transform::from_translation(pier).looking_to(ahead, Vec3::Y);
                slab(mesh, turned, Vec3::new(5.0, -1.0 - foot, 8.0), CONCRETE);
            }
            let ends = [-1.0, 1.0].map(|side| at(into, side * leg(0.0).0, -3.6));
            mesh.beam(ends[0], ends[1], 3.0, 2.8, TOWER_LIT);
            let light = at(into, 0.0, self.high - 1.0);
            boxed(mesh, light - 0.8, light + 0.8, BEACON);
        }
    }
}

/// Its towers, lit from the deck, and its cables, by the lights along it.
const TOWER_LIT: Color = of(0.42, 0.44, 0.5, LIT_UP);
const CABLE: Color = of(0.2, 0.25, 0.34, LIGHT);
/// The lights at its cables' feet, and those along its deck.
const COOL: Color = of(0.6, 0.8, 1.0, LIGHT);
const DECK_LIGHT: Color = of(0.22, 0.5, 1.0, LIGHT);

/// How high the tunnel is inside, and how far past the road's walls its own
/// stand (m).
pub const INSIDE: f32 = 7.4;
const PAST: f32 = 0.6;

/// The tunnel over `span`: a long bend of lights.
pub fn tunnel(city: &mut City, pools: &mut Pools, track: &Track, span: Span) {
    let step = track.step_length();
    let from = track.index_at(span.from);
    let count = (span.length(track.lap_length()) / step) as usize;
    let wall = track.wall() + PAST;
    let on = |k: usize, out: f32, up: f32| {
        let index = (from + k) % track.sample_count();
        let point = track.offset_point(index, out);
        let road = track.surface_point(index, 0.0).y;
        Vec3::new(point.x, road + up, point.y)
    };
    let across = |k: usize| {
        (on(k, 1.0, 0.0) - on(k, 0.0, 0.0))
            .with_y(0.0)
            .normalize_or(Vec3::X)
    };
    // Its section, from inside: pale panels to the height of a bus, dark
    // over them, and its outside.
    let panel = of(0.5, 0.46, 0.4, LIT_UP);
    let dark = of(0.12, 0.11, 0.13, LIT_UP);
    let outside = INSIDE + 1.6;
    let strips = |side: f32| {
        [
            ((side * wall, -1.0), (side * wall, 4.2), -side, 0.0, panel),
            ((side * wall, 4.2), (side * wall, INSIDE), -side, 0.0, dark),
            ((side * wall, INSIDE), (0.0, INSIDE), 0.0, -1.0, dark),
            (
                (side * (wall + 1.2), -3.0),
                (side * (wall + 1.2), outside),
                side,
                0.0,
                CONCRETE,
            ),
            (
                (side * (wall + 1.2), outside),
                (0.0, outside),
                0.0,
                1.0,
                ROOF,
            ),
            // Its lights: two lines along its roof, and one at the foot of
            // each wall.
            (
                (side * 5.2, INSIDE - 0.1),
                (side * 4.5, INSIDE - 0.1),
                0.0,
                -1.0,
                TUNNEL_LIGHT,
            ),
            (
                (side * (wall - 0.05), 4.1),
                (side * (wall - 0.05), 4.3),
                -side,
                0.0,
                WALL_LIGHT,
            ),
        ]
    };
    // By lengths of it, for only those near to be drawn.
    const PIECE: usize = 24;
    for start in (0..count).step_by(PIECE) {
        let long = PIECE.min(count - start);
        let mesh = city.at(on(start, 0.0, 0.0).xz());
        for side in [-1.0, 1.0] {
            for (a, b, aside, up, color) in strips(side) {
                let (a, b) = (Vec2::from(a), Vec2::from(b));
                mesh.sheet((long, 1), |k, end| {
                    let place = a.lerp(b, end as f32);
                    let k = start + k;
                    let told = Vec2::new(k as f32 * step, end as f32 * a.distance(b));
                    let facing = across(k) * aside + Vec3::Y * up;
                    (on(k, place.x, place.y), facing, told, color)
                });
            }
        }
    }
    // A ring of light every forty metres, now of one colour and now of
    // another, and its two mouths.
    let every = (40.0 / step) as usize;
    for (ring, k) in (every / 2..count).step_by(every).enumerate() {
        let color = [RING_BLUE, RING_ROSE, RING_AMBER][ring % 3];
        let mesh = city.at(on(k, 0.0, 0.0).xz());
        let points = [
            (-wall + 0.12, 0.0),
            (-wall + 0.12, INSIDE - 0.15),
            (wall - 0.12, INSIDE - 0.15),
            (wall - 0.12, 0.0),
        ];
        for ends in points.windows(2) {
            let [a, b] = [ends[0], ends[1]].map(|(out, up)| on(k, out, up));
            bar(mesh, a, b, 0.3, color);
        }
        let light = color.to_linear().to_vec3();
        let along = span.from + k as f32 * step;
        on_road(
            pools,
            track,
            (along, 0.0),
            Vec2::new(9.0, 13.0),
            light * 0.03,
        );
    }
    for (k, out) in [(0, -1.0), (count, 1.0)] {
        let ahead = across(k).cross(Vec3::Y) * -out;
        let ahead = if k == 0 { ahead } else { -ahead };
        let forward = (on((k + 2).min(count), 0.0, 0.0) - on(k.saturating_sub(2), 0.0, 0.0)) * out;
        let facing = if ahead.dot(forward) > 0.0 {
            ahead
        } else {
            -ahead
        };
        let mesh = city.at(on(k, 0.0, 0.0).xz());
        let mut face = |low: (f32, f32), high: (f32, f32), color: Color, off: f32| {
            let corner = |x: f32, y: f32| (on(k, x, y) + facing * off, Vec2::new(x, y));
            let corners = [
                corner(low.0, low.1),
                corner(high.0, low.1),
                corner(high.0, high.1),
                corner(low.0, high.1),
            ];
            mesh.quad(corners, facing, color);
        };
        let far = wall + 1.2;
        face((-far, -3.0), (-wall, outside + 0.8), CONCRETE, 0.2);
        face((wall, -3.0), (far, outside + 0.8), CONCRETE, 0.2);
        face((-wall, INSIDE), (wall, outside + 0.8), CONCRETE, 0.2);
        face(
            (-wall, INSIDE + 0.1),
            (wall, INSIDE + 0.35),
            TUNNEL_LIGHT,
            0.25,
        );
    }
}

const TUNNEL_LIGHT: Color = of(1.0, 0.78, 0.5, LIGHT);
const WALL_LIGHT: Color = of(0.35, 0.6, 1.0, LIGHT);
const RING_BLUE: Color = of(0.2, 0.5, 1.0, LIGHT);
const RING_ROSE: Color = of(1.0, 0.25, 0.6, LIGHT);
const RING_AMBER: Color = of(1.0, 0.55, 0.15, LIGHT);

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
