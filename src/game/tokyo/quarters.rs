//! What makes each part of Tokio de Noche's lap its own: the tower its
//! motorway goes through, and the great screens beside it; the walls of
//! containers at the docks; the covered street of shops and the lit cherry
//! trees of the old quarter, with its poles and their wires; and the other
//! motorway, on its columns over the street back to the avenue.

use std::f32::consts::TAU;

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::track::Track;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Side, Span};
use motorust_engine::world::terrain::Terrain;

use super::kit::*;
use super::works;
use crate::game::forest::{Growth, Leaves};
use crate::game::shapes::curve;

/// Where a place `into` metres into `span` is, so far to the left of the
/// road's middle and over it.
struct Along<'a> {
    track: &'a Track,
    from: f32,
}

impl Along<'_> {
    fn at(&self, into: f32, lateral: f32, up: f32) -> Vec3 {
        let index = self.track.index_at(self.from + into);
        let point = self.track.offset_point(index, lateral);
        let road = self.track.surface_point(index, 0.0).y;
        Vec3::new(point.x, road + up, point.y)
    }

    /// Which way the road goes there, level.
    fn ahead(&self, into: f32) -> Vec3 {
        works::ahead(self.track, self.track.index_at(self.from + into))
    }

    /// What stands there, its -Z the way the road goes.
    fn stood(&self, into: f32, lateral: f32, up: f32) -> Transform {
        Transform::from_translation(self.at(into, lateral, up))
            .looking_to(self.ahead(into), Vec3::Y)
    }
}

/// How the tower the motorway goes through is: how far past the road's walls
/// each side of it goes, how far it goes along the road, half of it, how high
/// over the road its floors begin again, and how high it is over the road.
const PIERCED_OUT: f32 = 10.0;
const PIERCED_LONG: f32 = 14.0;
const PIERCED_OVER: f32 = 9.0;
const PIERCED_HIGH: f32 = 58.0;

/// How far from the road's middle nothing else may stand by it (m).
pub fn pierced_room(track: &Track) -> f32 {
    (track.wall() + PIERCED_OUT).hypot(PIERCED_LONG) + 3.0
}

/// A tower of offices with the motorway through its middle, at `along`.
pub fn pierced(city: &mut City, pools: &mut Pools, track: &Track, terrain: &Terrain, along: f32) {
    let road = Along { track, from: along };
    let on = road.stood(0.0, 0.0, 0.0);
    let wall = track.wall() + 0.8;
    let out = track.wall() + PIERCED_OUT;
    let ground = (terrain.height(on.translation.xz()) - on.translation.y).min(-3.0) - 3.0;
    let mesh = city.at(on.translation.xz());
    let glass = of(0.12, 0.13, 0.16, OFFICE);
    let put = |mesh: &mut MeshBuilder, low: Vec3, high: Vec3, color: Color| {
        let mut part = MeshBuilder::default();
        super::blocks::walls(&mut part, low, high, color, ROOF);
        mesh.join(part, on);
    };
    let long = PIERCED_LONG;
    // Its two sides, from the ground to the top, and what is under the road
    // and over it.
    for side in [-1.0f32, 1.0] {
        let (a, b) = (side * wall, side * out);
        let low = Vec3::new(a.min(b), ground, -long);
        let high = Vec3::new(a.max(b), PIERCED_HIGH, long);
        put(mesh, low, high, glass);
        // Dressed up the edge of the way through, in light.
        for end in [-1.0, 1.0] {
            let foot = Vec3::new(side * (wall + 0.1), 0.0, end * (long + 0.15));
            let top = foot.with_y(PIERCED_OVER);
            let [foot, top] = [foot, top].map(|p| on.transform_point(p));
            bar(mesh, foot, top, 0.35, EDGE_LIGHT);
        }
        // Fins up its corners.
        for (x, z) in [(b, -long), (b, long), (a, -long), (a, long)] {
            let from = if x == a { PIERCED_OVER } else { ground };
            let ends = [from, PIERCED_HIGH + 1.2].map(|y| on.transform_point(Vec3::new(x, y, z)));
            bar(mesh, ends[0], ends[1], 0.9, FIN);
        }
        // The panels of the way through, and the strips of light on them.
        let panel = Vec3::new(side * (wall - 0.06), 3.4, 0.0);
        let size = Vec3::new(0.12, 6.8, 2.0 * long);
        slab(
            mesh,
            on * Transform::from_translation(panel),
            size,
            of(0.4, 0.4, 0.42, LIT_UP),
        );
        for up in [2.0, 5.2] {
            let strip = Vec3::new(side * (wall - 0.16), up, 0.0);
            let size = Vec3::new(0.1, 0.16, 2.0 * long);
            slab(mesh, on * Transform::from_translation(strip), size, LAMP);
        }
    }
    put(
        mesh,
        Vec3::new(-wall, ground, -long),
        Vec3::new(wall, -2.6, long),
        CONCRETE,
    );
    put(
        mesh,
        Vec3::new(-wall, PIERCED_OVER, -long),
        Vec3::new(wall, PIERCED_HIGH, long),
        glass,
    );
    // The ceiling over the road, its lights in rows, and a beam of light over
    // each of its ways in.
    let ceiling = on * Transform::from_xyz(0.0, PIERCED_OVER - 0.1, 0.0);
    slab(
        mesh,
        ceiling,
        Vec3::new(2.0 * wall, 0.2, 2.0 * long),
        of(0.2, 0.2, 0.22, LIT_UP),
    );
    for row in [-5.4, 0.0, 5.4] {
        for k in 0..5 {
            let z = (k as f32 - 2.0) * 5.4;
            let lamp = on * Transform::from_xyz(row, PIERCED_OVER - 0.24, z);
            slab(mesh, lamp, Vec3::new(1.1, 0.1, 3.4), LAMP);
        }
    }
    for end in [-1.0, 1.0] {
        let ends = [-1.0, 1.0].map(|side| {
            on.transform_point(Vec3::new(
                side * (wall + 0.1),
                PIERCED_OVER + 0.2,
                end * (long + 0.15),
            ))
        });
        bar(mesh, ends[0], ends[1], 0.45, EDGE_LIGHT);
        // Its name over the way in, floors high.
        let face = on
            * Transform::from_xyz(0.0, PIERCED_OVER + 5.0, end * (long + 0.4)).with_rotation(
                Quat::from_rotation_y(if end < 0.0 { TAU / 2.0 } else { 0.0 }),
            );
        sign_box(
            mesh,
            face,
            Vec2::new(18.0, 4.5),
            Said::Lying(3),
            NEON[if end < 0.0 { 1 } else { 0 }],
        );
        let screen = face * Transform::from_xyz(0.0, 14.5, 0.0);
        screened(mesh, screen, Vec2::new(17.0, 21.0), along as u32 + 7);
    }
    // Its crown: a rim of light, boxes and a mast.
    let top = on * Transform::from_xyz(0.0, PIERCED_HIGH + 1.4, 0.0);
    slab(mesh, top, Vec3::new(16.0, 2.8, 14.0), CONCRETE);
    for (x, z, size) in [
        (0.0, 1.0, Vec3::new(2.0 * out + 0.3, 0.5, 0.3)),
        (0.0, -1.0, Vec3::new(2.0 * out + 0.3, 0.5, 0.3)),
        (1.0, 0.0, Vec3::new(0.3, 0.5, 2.0 * long + 0.3)),
        (-1.0, 0.0, Vec3::new(0.3, 0.5, 2.0 * long + 0.3)),
    ] {
        let rim = on * Transform::from_xyz(x * out, PIERCED_HIGH - 0.8, z * long);
        slab(mesh, rim, size, EDGE_LIGHT);
    }
    let mast = top.translation;
    bar(mesh, mast, mast + Vec3::Y * 15.0, 0.4, STEEL);
    let light = mast + Vec3::Y * 15.0;
    boxed(mesh, light - 0.45, light + 0.45, BEACON);
    let shine = Vec3::new(1.0, 0.9, 0.75) * 0.1;
    works::on_road(pools, track, (along, 0.0), Vec2::new(long, 9.0), shine);
}

const EDGE_LIGHT: Color = of(0.35, 0.75, 1.0, LIGHT);
const FIN: Color = of(0.26, 0.27, 0.3, PAINTED);

/// A screen of moving pictures in a frame of its own, in the middle of `at`,
/// seen from its +Z.
pub fn screened(mesh: &mut MeshBuilder, at: Transform, size: Vec2, seed: u32) {
    slab(
        mesh,
        at,
        (size + 0.7).extend(0.5),
        of(0.1, 0.1, 0.12, PAINTED),
    );
    let face = |x: f32, y: f32| {
        let place = at.transform_point(Vec3::new(x * size.x, y * size.y, 0.29));
        // (Which pictures it shows is told by where on them it begins.)
        let from = Vec2::new((seed % 61) as f32 * 64.0, 0.0);
        (place, from + Vec2::new(x + 0.5, y + 0.5) * size)
    };
    let corners = [
        face(-0.5, -0.5),
        face(0.5, -0.5),
        face(0.5, 0.5),
        face(-0.5, 0.5),
    ];
    mesh.quad(corners, at.rotation * Vec3::Z, of(1.0, 1.0, 1.0, SCREEN));
}

/// A great screen on a post beside the road at `along`, turned to who comes.
pub fn billboard(city: &mut City, track: &Track, terrain: &Terrain, along: f32, side: Side) {
    let road = Along { track, from: along };
    let lateral = side.sign() * (track.wall() + 9.5);
    let foot = road.at(0.0, lateral, 0.0);
    let ground = terrain.height(foot.xz()) - 2.0;
    let turn = Quat::from_rotation_y(0.42 * side.sign());
    let mut at = road.stood(0.0, lateral, 7.4);
    at.rotation *= turn;
    let mesh = city.at(foot.xz());
    screened(mesh, at, Vec2::new(15.0, 8.4), along as u32);
    let deep = at.rotation * Vec3::Z * 1.0;
    for x in [-4.6, 4.6] {
        let head = at.transform_point(Vec3::new(x, 4.0, 0.0)) - deep;
        bar(mesh, head.with_y(ground), head, 0.7, STEEL);
        let low = at.transform_point(Vec3::new(x, -3.6, 0.0));
        bar(mesh, low, head.with_y(low.y - 2.0), 0.24, STEEL);
    }
    // Where who looks after it walks, under it, and its lamps.
    let walk = at * Transform::from_xyz(0.0, -4.9, 0.5);
    slab(mesh, walk, Vec3::new(15.4, 0.14, 1.3), STEEL);
    for k in 0..5 {
        let lamp = at * Transform::from_xyz((k as f32 - 2.0) * 3.4, 4.75, 0.9);
        slab(mesh, lamp, Vec3::new(0.7, 0.16, 0.3), LAMP);
    }
}

/// What containers are painted: as in any port, most of them once were
/// brighter.
const PAINTS: [(f32, f32, f32); 8] = [
    (0.42, 0.13, 0.09),
    (0.1, 0.2, 0.36),
    (0.13, 0.3, 0.24),
    (0.5, 0.27, 0.1),
    (0.45, 0.45, 0.43),
    (0.29, 0.14, 0.11),
    (0.13, 0.27, 0.36),
    (0.5, 0.42, 0.18),
];
/// A container's size (m): long, high and wide.
const BOX: Vec3 = Vec3::new(12.2, 2.6, 2.44);

/// Walls of containers either side of the road along `span`, two rows deep
/// and up to five high, with ways through between them.
pub fn containers(
    city: &mut City,
    track: &Track,
    terrain: &Terrain,
    span: Span,
    free: impl Fn(Vec2, f32) -> bool,
) {
    let road = Along {
        track,
        from: span.from,
    };
    let long = span.length(track.lap_length());
    let count = (long / (BOX.x + 0.7)) as u32;
    for k in 0..count {
        for side in [-1.0f32, 1.0] {
            let key = k * 34 + if side > 0.0 { 5000 } else { 0 };
            // (A way through every so often, for a lorry.)
            if (k + if side > 0.0 { 3 } else { 0 }) % 7 == 6 {
                continue;
            }
            for row in 0..2 {
                let random = |n: u32| random01(key + row * 977 + n * 101);
                let into = (k as f32 + 0.5) * (BOX.x + 0.7);
                let lateral = side * (track.wall() + 3.6 + row as f32 * (BOX.z + 0.35));
                let on = road.at(into, lateral, 0.0).xz();
                if !free(on, 7.0) {
                    continue;
                }
                let ground = terrain.height(on);
                let high = 2 + (random(0) * 2.4) as u32 + row;
                for up in 0..high {
                    let random = |n: u32| random01(key + row * 977 + up * 53 + n * 101 + 7);
                    let mut at = road.stood(into, lateral, 0.0);
                    at.translation.y = ground + 0.1 + BOX.y * (up as f32 + 0.5);
                    at.translation += at.rotation * Vec3::Z * 0.3 * (random(3) - 0.5);
                    // Its long side along the road.
                    at.rotation *= Quat::from_rotation_y(TAU / 4.0);
                    container(city.at(on), at, (random(1) * 7.99) as usize);
                }
            }
        }
    }
}

fn container(mesh: &mut MeshBuilder, at: Transform, paint: usize) {
    let (r, g, b) = PAINTS[paint % 8];
    let half = BOX / 2.0;
    let mut part = MeshBuilder::default();
    let ribbed = of(r, g, b, RIBBED);
    super::blocks::walls(
        &mut part,
        Vec3::new(-half.x, -half.y, -half.z),
        half,
        ribbed,
        ribbed,
    );
    // Its frame, its doors' bars at one end, and a pale mark on its side.
    let frame = of(0.7 * r, 0.7 * g, 0.7 * b, PAINTED);
    for (y, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let middle = Transform::from_xyz(0.0, y * (half.y - 0.08), z * half.z);
        slab(&mut part, middle, Vec3::new(BOX.x, 0.17, 0.08), frame);
        let post = Transform::from_xyz(y * (half.x - 0.09), 0.0, z * half.z);
        slab(&mut part, post, Vec3::new(0.18, BOX.y - 0.1, 0.08), frame);
    }
    for z in [-0.75, -0.3, 0.3, 0.75] {
        let bar = Transform::from_xyz(half.x + 0.05, 0.0, z);
        slab(&mut part, bar, Vec3::new(0.07, BOX.y - 0.2, 0.07), STEEL);
    }
    for side in [-1.0, 1.0] {
        let mark = Transform::from_xyz(-3.4 * side, 0.5, side * (half.z + 0.045));
        let size = Vec3::new(2.2 + 0.3 * paint as f32, 0.5, 0.02);
        slab(&mut part, mark, size, of(0.62, 0.62, 0.58, PAINTED));
    }
    mesh.join(part, at);
}

/// How high the covered street's roof starts, at its sides, and how high it
/// is in the middle (m).
const EAVES: f32 = 6.6;
const CROWN: f32 = 9.8;
const RIBS: f32 = 9.0;

/// A street of shops under a vault of lit panes, over the road along `span`.
pub fn arcade(city: &mut City, pools: &mut Pools, track: &Track, terrain: &Terrain, span: Span) {
    let road = Along {
        track,
        from: span.from,
    };
    let long = span.length(track.lap_length());
    let out = track.wall() + 1.0;
    let count = (long / RIBS).round() as u32;
    let each = long / count as f32;
    // The vault's section, from one side to the other.
    const PARTS: usize = 8;
    let arch = |t: f32| {
        let x = 2.0 * t - 1.0;
        (x * out, EAVES + (CROWN - EAVES) * (1.0 - x * x).sqrt())
    };
    for k in 0..=count {
        let into = k as f32 * each;
        let key = k * 71 + 900;
        let random = |n: u32| random01(key + 13 * n);
        let mesh = city.at(road.at(into, 0.0, 0.0).xz());
        for part in 0..PARTS {
            let [a, b] = [part, part + 1].map(|p| {
                let (x, y) = arch(p as f32 / PARTS as f32);
                road.at(into, x, y)
            });
            bar(mesh, a, b, 0.3, of(0.62, 0.64, 0.6, PAINTED));
        }
        for side in [-1.0, 1.0] {
            let foot = road.at(into, side * out, 0.0);
            let foot = foot.with_y(foot.y.min(terrain.height(foot.xz())) - 0.8);
            let head = road.at(into, side * out, EAVES);
            bar(mesh, foot, head, 0.42, of(0.5, 0.52, 0.48, PAINTED));
            // A ring of lamps round each post.
            let ring = road.stood(into, side * out, 4.6);
            slab(mesh, ring, Vec3::new(0.62, 0.3, 0.62), PAPER);
        }
        // Between ribs: a banner from one, a row of signs from the next.
        if k < count {
            let half = into + 0.5 * each;
            if k % 2 == 0 {
                let color =
                    [(0.62, 0.1, 0.09), (0.12, 0.2, 0.46), (0.5, 0.36, 0.1)][k as usize % 3];
                for x in [-5.6f32, 5.6] {
                    let cloth = road.stood(half, x, 7.5);
                    let (r, g, b) = color;
                    slab(mesh, cloth, Vec3::new(1.3, 2.1, 0.05), of(r, g, b, LIT_UP));
                    let rod = road.stood(half, x, 8.6);
                    slab(mesh, rod, Vec3::new(1.5, 0.07, 0.07), STEEL);
                }
            } else {
                for x in [-5.2f32, 5.2] {
                    let said = Said::Lying((random(1) * 13.99) as u32);
                    let at = road.stood(half, x, 7.15);
                    let neon = NEON[(random(2) * 7.99) as usize];
                    sign_box(mesh, at, Vec2::new(4.4, 1.1), said, neon);
                    for off in [-1.6, 1.6] {
                        let low = at.transform_point(Vec3::new(off, 0.5, 0.0));
                        bar(mesh, low, low + Vec3::Y * 1.0, 0.06, STEEL);
                    }
                }
            }
            for side in [-1.0f32, 1.0] {
                let said = Said::Lying((random(3 + (side > 0.0) as u32) * 13.99) as u32);
                let mut at = road.stood(half, side * (out + 0.1), EAVES - 0.95);
                at.rotation *= Quat::from_rotation_y(side * TAU / 4.0);
                let neon = NEON[(random(5 + (side > 0.0) as u32) * 7.99) as usize];
                sign_box(mesh, at, Vec2::new(5.4, 1.35), said, neon);
            }
        }
        let shine = Vec3::new(1.0, 0.86, 0.66) * 0.055;
        let size = Vec2::new(0.62 * each, out);
        works::on_road(pools, track, (span.from + into, 0.0), size, shine);
    }
    // Its panes, lit, from inside and out; and an edge along each side.
    let step = 3.0;
    let rows = (long / step) as usize;
    const PIECE: usize = 12;
    for start in (0..rows).step_by(PIECE) {
        let many = PIECE.min(rows - start);
        let mesh = city.at(road.at(start as f32 * step, 0.0, 0.0).xz());
        for (over, up) in [(0.14, -1.0), (0.32, 1.0)] {
            let color = if up < 0.0 {
                of(0.92, 0.9, 0.82, PANES)
            } else {
                of(0.4, 0.42, 0.46, PANES)
            };
            mesh.sheet((PARTS, many), |part, row| {
                let into = (start + row) as f32 * step;
                let t = part as f32 / PARTS as f32;
                let (x, y) = arch(t);
                let normal = (road.at(into, x, 0.0) - road.at(into, 0.0, 0.0)) * 0.06 + Vec3::Y;
                let told = Vec2::new(1.25 * out * 2.0 * t, into);
                let at = road.at(into, x, y + over);
                (at, normal.normalize() * up, told, color)
            });
        }
        for side in [-1.0, 1.0] {
            for row in start..start + many {
                let [a, b] =
                    [row, row + 1].map(|row| road.at(row as f32 * step, side * out, EAVES + 0.1));
                bar(mesh, a, b, 0.34, of(0.5, 0.52, 0.48, PAINTED));
            }
        }
    }
}

/// How far past the road's walls the cherries stand (m).
const FROM_WALL: f32 = 4.3;

/// Cherry trees in flower along `span`, both sides, lit from their feet.
pub fn blossoms(
    city: &mut City,
    pools: &mut Pools,
    track: &Track,
    terrain: &Terrain,
    span: Span,
    free: impl Fn(Vec2, f32) -> bool,
) {
    let road = Along {
        track,
        from: span.from,
    };
    let trees: Vec<MeshBuilder> = (0..4).map(cherry).collect();
    let long = span.length(track.lap_length());
    const EVERY: f32 = 9.0;
    let out = track.wall() + FROM_WALL;
    let shapes = trees.len() as u32;
    let mut trees = trees.into_iter().map(Some).collect::<Vec<_>>();
    for k in 0..(long / EVERY) as u32 {
        for side in [-1.0f32, 1.0] {
            let key = k * 19 + if side > 0.0 { 700 } else { 0 };
            let into = (k as f32 + 0.5 + 0.3 * (random01(key) - 0.5)) * EVERY;
            let foot = road.at(into, side * out, 0.0);
            if !free(foot.xz(), 0.6) {
                continue;
            }
            let at = foot.with_y(terrain.height(foot.xz()) - 0.1);
            let turn = Quat::from_rotation_y(TAU * random01(key + 1));
            let shape = key % shapes;
            // (Grown anew each time: a mesh is taken when it is put.)
            let tree = trees[shape as usize]
                .take()
                .unwrap_or_else(|| cherry(shape));
            let scale = 0.86 + 0.3 * random01(key + 2);
            let at = Transform::from_translation(at)
                .with_rotation(turn)
                .with_scale(Vec3::splat(scale));
            city.stand(tree, at);
            // Its lamp, on the ground before it.
            let lamp = road.at(into + 1.4, side * (out - 1.4), 0.0);
            let lamp = lamp.with_y(terrain.height(lamp.xz()) + 0.2);
            boxed(city.at(lamp.xz()), lamp - 0.2, lamp + 0.2, PAPER);
            let light = Vec3::new(1.0, 0.55, 0.62) * 0.05;
            pools.throw(Vec2::splat(4.6), light, |p| {
                road.at(into + p.y, side * (out - 2.2) + p.x, 0.0)
            });
        }
    }
}

fn cherry(seed: u32) -> MeshBuilder {
    let mut grow = Growth::default();
    let bark = of(0.34, 0.24, 0.2, LIT_UP);
    let random = |n: u32| random01(seed * 811 + n);
    let fork = Vec3::new(0.3 * random(0), 1.9, 0.3 * random(1));
    grow.wood(&[Vec3::Y * -0.8, 0.5 * fork, fork], 6, (0.27, 0.2), bark);
    for k in 0..6 {
        let turn = TAU * (k as f32 + 0.5 * random(10 + k)) / 6.0;
        let way = Vec3::new(turn.cos(), 0.0, turn.sin());
        let end =
            fork + way * (1.3 + 0.6 * random(20 + k)) + Vec3::Y * (1.5 + 1.5 * random(30 + k));
        let bough = curve(&[fork, fork.lerp(end, 0.5) + Vec3::Y * 0.25, end], 4);
        grow.wood(&bough, 4, (0.13, 0.04), bark);
        let shade = 0.82 + 0.25 * random(40 + k);
        let pink = |stuff: f32| of(0.96 * shade, 0.72 * shade, 0.8 * shade, stuff);
        let leaves = Leaves {
            mass: pink(BLOOM),
            sprays: pink(PETALS),
        };
        let size = Vec3::new(1.0, 0.72, 1.0) * (1.0 + 0.2 * random(50 + k));
        grow.leaves(end, 0.92 * size, leaves, 24, seed * 97 + k);
    }
    grow.mesh
}

/// The poles of the old quarter's street along `span`, by turns on either
/// side, and the wires between them.
pub fn poles(city: &mut City, track: &Track, terrain: &Terrain, span: Span) {
    let road = Along {
        track,
        from: span.from,
    };
    const EVERY: f32 = 31.0;
    let count = (span.length(track.lap_length()) / EVERY) as u32;
    let lateral = track.wall() + 1.7;
    let wood = of(0.36, 0.34, 0.31, LIT_UP);
    let head = |k: u32| road.stood(k as f32 * EVERY, lateral, 10.6);
    for k in 0..count {
        let at = head(k);
        let mesh = city.at(at.translation.xz());
        let foot = at
            .translation
            .with_y(terrain.height(at.translation.xz()) - 1.0);
        bar(mesh, foot, at.translation + Vec3::Y * 0.8, 0.32, wood);
        for up in [0.3, -0.7] {
            let arm = at * Transform::from_xyz(0.0, up, 0.0);
            slab(mesh, arm, Vec3::new(2.4, 0.13, 0.13), STEEL);
        }
        // What brings its current down to the houses', in a drum or two.
        for x in [-0.55, 0.55].into_iter().take(1 + (k % 2) as usize) {
            let can = at * Transform::from_xyz(x, -2.3, 0.0);
            let shape = [(0.0, 0.0), (0.34, 0.0), (0.34, 1.05), (0.0, 1.15)];
            drum(mesh, can, &shape, 8, |_| of(0.42, 0.44, 0.44, PAINTED));
        }
        if k + 1 == count {
            continue;
        }
        let next = head(k + 1);
        for (x, up) in [
            (-1.1, 0.42),
            (0.0, 0.42),
            (1.1, 0.42),
            (-0.8, -0.6),
            (0.8, -0.6),
        ] {
            let [a, b] = [at, next].map(|pole| pole.transform_point(Vec3::new(x, up, 0.0)));
            for part in 0..4 {
                let on = |t: f32| a.lerp(b, t) - Vec3::Y * 4.0 * 0.7 * t * (1.0 - t);
                let (p, q) = (on(part as f32 / 4.0), on((part + 1) as f32 / 4.0));
                bar(mesh, p, q, 0.07, DARK);
            }
        }
    }
}

/// How high the underside of the other motorway is over the road, and how
/// wide it is, half of it (m).
const UNDER: f32 = 9.2;
const DECK: f32 = 8.4;

/// Another motorway on its columns over the road along `span`: its beams,
/// its deck, and the lights under it.
pub fn skyway(city: &mut City, pools: &mut Pools, track: &Track, terrain: &Terrain, span: Span) {
    let road = Along {
        track,
        from: span.from,
    };
    let long = span.length(track.lap_length());
    const EVERY: f32 = 24.0;
    let count = (long / EVERY).round() as u32;
    let each = long / count as f32;
    let out = track.wall() + 1.6;
    let green = of(0.3, 0.4, 0.37, LIT_UP);
    for k in 0..=count {
        let into = k as f32 * each;
        let mesh = city.at(road.at(into, 0.0, 0.0).xz());
        for side in [-1.0, 1.0] {
            let head = road.at(into, side * out, UNDER);
            let foot = head.with_y(terrain.height(head.xz()).min(head.y - UNDER) - 1.0);
            mesh.beam(foot, head, 1.5, 1.5, of(0.42, 0.41, 0.4, LIT_UP));
            // Painted for it to be seen.
            for stripe in 0..4 {
                let at = road.stood(into, side * out, 0.6 + 0.55 * stripe as f32);
                let color = if stripe % 2 == 0 { WARN } else { DARK };
                slab(mesh, at, Vec3::new(1.56, 0.56, 1.56), color);
            }
        }
        let ends = [-1.0, 1.0].map(|side| road.at(into, side * (out + 0.7), UNDER + 0.7));
        mesh.beam(ends[0], ends[1], 1.7, 1.4, green);
        let glow = Vec3::new(0.85, 1.0, 0.9) * 0.05;
        let middle = span.from + into + 0.5 * each;
        let size = Vec2::new(0.6 * each, 9.0);
        works::on_road(pools, track, (middle, 0.0), size, glow);
    }
    let step = 4.0;
    for row in 0..(long / step) as usize {
        let (a, b) = (row as f32 * step, (row + 1) as f32 * step);
        let mesh = city.at(road.at(a, 0.0, 0.0).xz());
        // Its girders, its deck, and the walls along it.
        for x in [-6.4, -2.2, 2.2, 6.4] {
            let up = UNDER + 1.4 + 0.7;
            let ends = [a, b].map(|into| road.at(into, x, up));
            mesh.beam(ends[0], ends[1], 0.5, 1.4, green);
        }
        let ends = [a, b].map(|into| road.at(into, 0.0, UNDER + 3.0));
        mesh.beam(ends[0], ends[1], 2.0 * DECK, 0.4, CONCRETE);
        for side in [-1.0, 1.0] {
            let ends = [a, b].map(|into| road.at(into, side * DECK, UNDER + 4.0));
            mesh.beam(ends[0], ends[1], 0.25, 2.4, of(0.5, 0.52, 0.53, PAINTED));
            // Its lamps, in a line under each edge.
            if row % 2 == 0 {
                let ends = [a, b].map(|into| road.at(into, side * 4.3, UNDER + 1.5));
                mesh.beam(ends[0], ends[1], 0.32, 0.14, TUBE);
            }
        }
    }
}

const WARN: Color = of(0.75, 0.55, 0.08, PAINTED);
const TUBE: Color = of(0.85, 1.0, 0.92, LIGHT);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cherry_keeps_its_crown_off_the_road() {
        for seed in 0..4 {
            let mesh = cherry(seed).build();
            let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let far = (at.as_float3().unwrap().iter())
                .map(|at| Vec2::new(at[0], at[2]).length())
                .fold(0.0, f32::max);
            // (As big as they are grown.)
            assert!(1.16 * far < FROM_WALL, "{far}");
        }
    }
}
