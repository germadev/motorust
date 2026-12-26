//! Puerto Alpino's railway: its bed, on banks and on viaducts of stone where
//! the land falls away under it, into the mountain through its portals at
//! either end; its trains, red, one after another; and the cabins that ride a
//! cable up the mountain.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::kit::*;
use crate::game::shapes::curve;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::terrain::Terrain;

/// A railway, from inside one mountain to inside another.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Railway {
    /// Where it goes, a smooth line through these points (x, height, z).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub points: &'static [Vec3],
    /// How long after one train the next one comes (s), and how long after
    /// the start of the race the first (s).
    pub every: f32,
    #[serde(default)]
    pub after: f32,
}

/// How far apart the points of its line are (m).
const STEP: f32 = 1.0;
/// Half its bed's width (m), and how far apart its rails are.
const HALF: f32 = 2.1;
const GAUGE: f32 = 1.1;
/// Its viaducts: how far from one pier to the next, how wide an arch is, and
/// how much there is over it (m); over land this far below it, or more.
const PIERS: f32 = 14.0;
const ARCH: f32 = 10.8;
const OVER_ARCH: f32 = 1.5;
const HIGH: f32 = 4.5;
/// How much rock there is over it where nothing of it shows any more (m).
const BURIED: f32 = 5.4;

/// Its line: where it is every metre.
pub struct Line {
    pub at: Vec<Vec3>,
}

impl Line {
    pub fn of(railway: &Railway) -> Self {
        Self::through(&curve(railway.points, 40 * railway.points.len()))
    }

    /// The same way as `points`, every [`STEP`] metres.
    pub fn through(points: &[Vec3]) -> Self {
        let mut at = vec![points[0]];
        let mut gone = 0.0;
        for ends in points.windows(2) {
            let long = ends[0].distance(ends[1]);
            while gone + long >= at.len() as f32 * STEP {
                let share = (at.len() as f32 * STEP - gone) / long;
                at.push(ends[0].lerp(ends[1], share));
            }
            gone += long;
        }
        Self { at }
    }

    pub fn long(&self) -> f32 {
        (self.at.len() - 1) as f32 * STEP
    }

    pub fn place(&self, along: f32) -> Vec3 {
        let k = (along / STEP).clamp(0.0, (self.at.len() - 1) as f32);
        let before = (k as usize).min(self.at.len() - 2);
        self.at[before].lerp(self.at[before + 1], k - before as f32)
    }

    /// Which way is to its left there.
    fn left(&self, k: usize) -> Vec3 {
        let last = self.at.len() - 1;
        let way = self.at[(k + 1).min(last)] - self.at[k.saturating_sub(1)];
        Vec3::Y.cross(way).normalize_or(Vec3::X)
    }

    /// Where it comes out into the open and where it goes in again, each as
    /// where the rock covers all of it and where the last of it ends.
    pub fn mouths(&self, terrain: &Terrain) -> [(usize, usize); 2] {
        let over = |k: usize| terrain.height(self.at[k].xz()) - self.at[k].y;
        let last = self.at.len() - 1;
        let middle = last / 2;
        let covered = (0..middle).rev().find(|&k| over(k) > BURIED).unwrap_or(0);
        let open = (covered..middle)
            .find(|&k| over(k) < 0.2)
            .unwrap_or(covered);
        let covered_again = (middle..=last).find(|&k| over(k) > BURIED).unwrap_or(last);
        let open_again = (middle..=covered_again)
            .rev()
            .find(|&k| over(k) < 0.2)
            .unwrap_or(covered_again);
        [(covered, open), (covered_again, open_again)]
    }
}

/// Its bed, its rails, what holds them up, its masts and its portals.
pub fn built(line: &Line, terrain: &Terrain) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let [(from, open), (to, open_again)] = line.mouths(terrain);
    let on = |k: usize, out: f32, up: f32| line.at[k] + line.left(k) * out + Vec3::Y * up;
    let rows = to - from;
    // What goes along it: from out to out, and how high there; which way it
    // faces, and what of.
    let strips = [
        // The stone it lies on, and its edges.
        ((-1.5, 0.16), (1.5, 0.16), Vec2::Y, BALLAST),
        ((1.5, 0.16), (HALF - 0.35, 0.0), Vec2::Y, BALLAST),
        ((-HALF + 0.35, 0.0), (-1.5, 0.16), Vec2::Y, BALLAST),
        (
            (HALF - 0.35, 0.45),
            (HALF + 0.12, 0.45),
            Vec2::Y,
            PALE_STONE,
        ),
        (
            (-HALF - 0.12, 0.45),
            (-HALF + 0.35, 0.45),
            Vec2::Y,
            PALE_STONE,
        ),
        (
            (HALF - 0.35, 0.0),
            (HALF - 0.35, 0.45),
            Vec2::NEG_X,
            PALE_STONE,
        ),
        (
            (-HALF + 0.35, 0.45),
            (-HALF + 0.35, 0.0),
            Vec2::X,
            PALE_STONE,
        ),
        (
            (HALF + 0.12, 0.45),
            (HALF + 0.12, -0.35),
            Vec2::X,
            PALE_STONE,
        ),
        (
            (-HALF - 0.12, -0.35),
            (-HALF - 0.12, 0.45),
            Vec2::NEG_X,
            PALE_STONE,
        ),
        ((HALF + 0.12, -0.35), (HALF, -0.35), Vec2::NEG_Y, PALE_STONE),
        (
            (-HALF, -0.35),
            (-HALF - 0.12, -0.35),
            Vec2::NEG_Y,
            PALE_STONE,
        ),
    ];
    let mut strip = |a: (f32, f32), b: (f32, f32), facing: Vec2, color: Color| {
        mesh.sheet((1, rows / 2), |column, row| {
            let k = (from + 2 * row).min(to);
            let (out, up) = if column == 0 { a } else { b };
            let normal = line.left(k) * facing.x + Vec3::Y * facing.y;
            // (Across it, over half a sleeper; and along it.)
            let told = Vec2::new(out / 1.05, k as f32 * STEP);
            (on(k, out, up), normal, told, color)
        });
    };
    for (a, b, facing, color) in strips {
        strip(a, b, facing, color);
    }
    for side in [-1.0, 1.0] {
        let rail = side * GAUGE / 2.0;
        strip((rail - 0.05, 0.36), (rail + 0.05, 0.36), Vec2::Y, STEEL);
        strip((rail - 0.05, 0.16), (rail - 0.05, 0.36), Vec2::NEG_X, DARK);
        strip((rail + 0.05, 0.36), (rail + 0.05, 0.16), Vec2::X, DARK);
    }
    under(&mut mesh, line, terrain, (from, to));
    // Its masts, and its wire.
    let masts: Vec<usize> = (open + 6..open_again.saturating_sub(5))
        .step_by(35)
        .collect();
    for ends in masts.windows(2) {
        let wire = [ends[0], ends[1]].map(|k| on(k, 0.0, 5.0));
        bar(&mut mesh, wire[0], wire[1], 0.05, DARK);
    }
    for k in masts {
        bar(&mut mesh, on(k, HALF, -0.3), on(k, HALF, 5.9), 0.17, STEEL);
        bar(&mut mesh, on(k, HALF, 5.6), on(k, -0.3, 5.3), 0.09, STEEL);
        bar(&mut mesh, on(k, HALF, 4.7), on(k, 0.3, 5.3), 0.07, STEEL);
    }
    portal(&mut mesh, line, (from, open));
    portal(&mut mesh, line, (to, open_again));
    mesh
}

/// The walls of stone under its bed, down into the ground: arches, where it
/// is high over it.
fn under(mesh: &mut MeshBuilder, line: &Line, terrain: &Terrain, (from, to): (usize, usize)) {
    let ground = |k: usize| {
        let sides = [-HALF, 0.0, HALF].map(|out| line.at[k] + line.left(k) * out);
        (sides.iter()).fold(f32::MAX, |low, at| low.min(terrain.height(at.xz()))) - 1.0
    };
    // Down each side of it: how far along, and how high its bottom is there.
    let mut foot: Vec<(f32, f32, bool)> = Vec::new();
    let half = ARCH / 2.0;
    let piers = (to - from) as f32 * STEP / PIERS;
    for bay in 0..piers.ceil() as usize {
        let start = from as f32 * STEP + bay as f32 * PIERS;
        let middle = start + PIERS / 2.0;
        let k = |along: f32| ((along / STEP) as usize).clamp(from, to);
        let deck = line.at[k(middle)].y;
        // (No arch where any of it is low.)
        let high = [-half, 0.0, half]
            .into_iter()
            .all(|out| deck - ground(k(middle + out)) > HIGH + 1.0);
        let spring = deck - OVER_ARCH - half;
        for step in 0..=2 {
            let along = start + step as f32 * (PIERS - ARCH) / 4.0;
            foot.push((along, ground(k(along)), false));
        }
        for step in 0..=12 {
            let turn = PI * step as f32 / 12.0;
            let along = middle - half * turn.cos();
            let bottom = ground(k(along));
            let arched = spring + half * turn.sin();
            let bottom = if high { arched.max(bottom) } else { bottom };
            foot.push((along, bottom, high));
        }
        for step in 0..2 {
            let along = middle + half + step as f32 * (PIERS - ARCH) / 4.0;
            foot.push((along, ground(k(along)), false));
        }
    }
    let end = to as f32 * STEP;
    foot.retain(|on| on.0 <= end);
    let place = |along: f32, side: f32, y: f32| {
        let k = ((along / STEP).round() as usize).clamp(from, to);
        let at = line.place(along) + line.left(k) * side * HALF;
        (Vec3::new(at.x, y, at.z), line.left(k))
    };
    for ends in foot.windows(2) {
        let [(a, low_a, in_arch), (b, low_b, still)] = [ends[0], ends[1]];
        let (top_a, top_b) = (line.place(a).y - 0.02, line.place(b).y - 0.02);
        for side in [-1.0, 1.0] {
            let [(p, out), (q, _)] = [place(a, side, low_a), place(b, side, low_b)];
            let up = |at: Vec3, y: f32| Vec3::new(at.x, y, at.z);
            if b - a > 1e-3 {
                let corners = [
                    (p, Vec2::new(a, low_a)),
                    (q, Vec2::new(b, low_b)),
                    (up(q, top_b), Vec2::new(b, top_b)),
                    (up(p, top_a), Vec2::new(a, top_a)),
                ];
                mesh.quad(corners, out * side, STONE);
            }
            if in_arch && still {
                // The arch's own stones, a little proud.
                let proud = out * side * 0.08;
                let ring = [
                    p,
                    q,
                    up(q, (low_b + 0.75).min(top_b)),
                    up(p, (low_a + 0.75).min(top_a)),
                ];
                let on = [(a, low_a), (b, low_b), (b, low_b + 0.75), (a, low_a + 0.75)];
                let corners = [0, 1, 2, 3].map(|k| (ring[k] + proud, Vec2::from(on[k])));
                mesh.quad(corners, out * side, PALE_STONE);
            }
        }
        // Under it, and the piers' faces.
        let [a, b] = [(a, low_a), (b, low_b)];
        let corners = [
            place(a.0, -1.0, a.1).0,
            place(a.0, 1.0, a.1).0,
            place(b.0, 1.0, b.1).0,
            place(b.0, -1.0, b.1).0,
        ];
        let way = (line.place(b.0 + 0.5) - line.place(a.0 - 0.5)).normalize_or(Vec3::X);
        let out = (Vec3::NEG_Y * (b.0 - a.0) + way * (b.1 - a.1)).normalize_or(Vec3::NEG_Y);
        flat(mesh, corners, out, STONE);
    }
}

/// How wide a portal is inside, half of it, and how high (m).
const MOUTH: (f32, f32) = (2.75, 6.6);

/// The mouth of its tunnel: walls and a vault of stone from where the rock
/// covers it (`covered`) out to where it ends (`open`), and its front.
fn portal(mesh: &mut MeshBuilder, line: &Line, (covered, open): (usize, usize)) {
    let outward = if open >= covered { 1isize } else { -1 };
    let last = line.at.len() as isize - 1;
    let step = |k: isize| k.clamp(0, last) as usize;
    let front = step(open as isize + 2 * outward);
    let on = |k: usize, out: f32, up: f32| line.at[k] + line.left(k) * out + Vec3::Y * up;
    let out = (line.at[step(front as isize + outward)] - line.at[front]).normalize_or(Vec3::X);
    // Its vault, in outline: across, and up.
    let (half, tall) = MOUTH;
    let vault = |k: usize| {
        let turn = PI * k as f32 / 10.0;
        (half * turn.cos(), tall - half + half * turn.sin())
    };
    // Its front: a face of stone round its mouth, and dark inside.
    let (wide, top) = (half + 2.2, tall + 1.8);
    for side in [-1.0, 1.0] {
        let face = [(half, -3.0), (wide, -3.0), (wide, top), (half, top)];
        let face = face.map(|(x, y)| (on(front, x * side, y), Vec2::new(x, y)));
        mesh.quad(face, out, STONE);
    }
    for k in 0..10 {
        let (a, b) = (vault(k), vault(k + 1));
        let face = [a, b, (b.0, top), (a.0, top)];
        mesh.quad(
            face.map(|(x, y)| (on(front, x, y), Vec2::new(x, y))),
            out,
            STONE,
        );
        let grown = |(x, y): (f32, f32)| (1.2 * x, tall - half + (y - tall + half) * 1.2);
        let ring = [a, b, grown(b), grown(a)];
        let proud = ring.map(|(x, y)| (on(front, x, y) + out * 0.12, Vec2::new(x, y)));
        mesh.quad(proud, out, PALE_STONE);
        // Inside it, a little way.
        let deep = step(front as isize - 14 * outward);
        let inside = [
            on(front, a.0, a.1),
            on(front, b.0, b.1),
            on(deep, b.0, b.1),
            on(deep, a.0, a.1),
        ];
        let middle = on(front, 0.0, tall - half);
        flat(
            mesh,
            inside,
            (middle - inside[0]).normalize_or(Vec3::NEG_Y),
            DARK,
        );
    }
    let deep = step(front as isize - 14 * outward);
    for side in [-1.0, 1.0] {
        let inside = [
            on(front, side * half, -0.5),
            on(deep, side * half, -0.5),
            on(deep, side * half, tall - half),
            on(front, side * half, tall - half),
        ];
        flat(mesh, inside, line.left(front) * -side, DARK);
    }
    let back = [(-half, -0.5), (half, -0.5), (half, tall), (-half, tall)];
    flat(
        mesh,
        back.map(|(x, y)| on(deep, x, y)),
        out,
        Color::srgba(0.0, 0.0, 0.0, 0.2),
    );
    // Its coping, and its sides and its top back into the rock.
    let coping =
        Transform::from_translation(on(front, 0.0, top + 0.2) - out * 0.3).looking_to(out, Vec3::Y);
    slab(
        mesh,
        coping,
        Vec3::new(2.0 * wide + 0.6, 0.5, 1.2),
        PALE_STONE,
    );
    for side in [-1.0, 1.0] {
        let wall = [
            on(front, side * wide, -3.0),
            on(covered, side * wide, -3.0),
            on(covered, side * wide, top),
            on(front, side * wide, top),
        ];
        flat(mesh, wall, line.left(front) * side, STONE);
    }
    let roof = [
        on(front, -wide, top),
        on(front, wide, top),
        on(covered, wide, top),
        on(covered, -wide, top),
    ];
    flat(mesh, roof, Vec3::Y, TURF);
}

/// How long a car of a train is, from coupling to coupling (m), how many a
/// train has, and how fast it goes (m/s).
const CAR: f32 = 17.2;
const CARS: usize = 5;
const SPEED: f32 = 17.0;
/// How high the top of its rails is over its bed (m).
const RAIL: f32 = 0.36;

/// A car of a train on its line.
#[derive(Component)]
pub struct Rolling {
    line: std::sync::Arc<Line>,
    /// How long after it has gone in it comes out again (s), and how long
    /// after the start it first does.
    every: f32,
    after: f32,
}

impl Rolling {
    /// Each car of each train there is on `line`: whether it is an engine,
    /// and how it goes.
    pub fn on(line: &std::sync::Arc<Line>, railway: &Railway) -> Vec<(bool, Self)> {
        let through = (line.long() + CARS as f32 * CAR) / SPEED;
        let trains = (through / railway.every).ceil() as usize;
        (0..trains * CARS)
            .map(|k| {
                let (train, car) = (k / CARS, k % CARS);
                let rolling = Self {
                    line: line.clone(),
                    every: railway.every * trains as f32,
                    after: railway.after + train as f32 * railway.every + car as f32 * CAR / SPEED,
                };
                (car == 0, rolling)
            })
            .collect()
    }

    /// Where it is so long after the start, on its two bogies.
    pub fn at(&self, now: f32) -> Transform {
        let along = (now - self.after).rem_euclid(self.every) * SPEED;
        let bogie = |ahead: f32| self.line.place(along + ahead) + RAIL * Vec3::Y;
        let (front, back) = (bogie(5.6), bogie(-5.6));
        let middle = (front + back) / 2.0;
        let way = front - back;
        if way.length() < 10.5 {
            // (Out of either end of its line, inside the mountain.)
            return Transform::from_translation(middle - 60.0 * Vec3::Y);
        }
        Transform::from_translation(middle).looking_to(-way, Vec3::Y)
    }
}

/// How high the eaves of a car are (m).
const ROOF: f32 = 3.13;

/// A car of the train, its front to +Z: the engine, or a coach.
pub fn car(engine: bool) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let (half, long) = (1.33, 8.2);
    let body = [
        (-1.0, 0.75, RED),
        (0.75, 1.62, RED),
        (1.62, 1.74, WHITE),
        (1.74, 2.72, GLASS),
        (2.72, 2.84, WHITE),
        (2.84, 3.15, RED),
    ];
    for &(low, high, color) in &body[1..] {
        // (Its windows a little in.)
        let inside = if color == GLASS { 0.03 } else { 0.0 };
        let size = Vec3::new(half - inside, 0.0, long - inside);
        boxed(
            &mut mesh,
            Vec3::new(0.0, low, 0.0) - size,
            Vec3::new(0.0, high, 0.0) + size,
            color,
        );
    }
    // Between its windows, and its doors.
    let panes = if engine { 3 } else { 8 };
    for side in [-1.0, 1.0] {
        for k in 0..=panes {
            let z = (k as f32 / panes as f32 - 0.5) * 2.0 * (long - 0.35);
            let wide = if engine { 2.6 } else { 0.42 };
            let post = Vec3::new(
                side * (half - 0.02),
                2.23,
                z.clamp(0.5 * wide - long, long - 0.5 * wide),
            );
            slab(
                &mut mesh,
                Transform::from_translation(post),
                Vec3::new(0.08, 1.0, wide),
                RED,
            );
        }
        if !engine {
            for z in [-6.3, 6.3] {
                let door = Vec3::new(side * (half + 0.01), 1.7, z);
                slab(
                    &mut mesh,
                    Transform::from_translation(door),
                    Vec3::new(0.06, 2.0, 1.1),
                    WHITE,
                );
                let pane = door + Vec3::new(side * 0.03, 0.45, 0.0);
                slab(
                    &mut mesh,
                    Transform::from_translation(pane),
                    Vec3::new(0.04, 0.8, 0.7),
                    GLASS,
                );
            }
        }
    }
    // Its roof, round.
    sheet(
        &mut mesh,
        (1, 10),
        Vec2::new(2.0 * long, 3.0),
        |u, v| {
            let turn = PI * v;
            let (x, y) = (
                (half + 0.05) * turn.cos(),
                ROOF + 0.45 * turn.sin().powf(0.7),
            );
            Vec3::new(x, y, (0.5 - u) * 2.0 * long)
        },
        |_, _| STEEL,
    );
    for (z, out) in [(long, 1.0), (-long, -1.0)] {
        for k in 0..10 {
            let on = |k: usize| {
                let turn = PI * k as f32 / 10.0;
                Vec3::new(
                    (half + 0.05) * turn.cos(),
                    ROOF + 0.45 * turn.sin().powf(0.7),
                    z,
                )
            };
            let corners = [Vec3::new(0.0, 3.1, z), on(k), on(k + 1)];
            mesh.triangle(corners.map(|p| (p, p.xy())), Vec3::Z * out, RED);
        }
        // Its ends: the engine's, lamps and all; a coach's, a gangway.
        if engine {
            for x in [-0.85, 0.85, 0.0] {
                let lamp = Vec3::new(x, if x == 0.0 { 3.0 } else { 1.15 }, z);
                let on = Transform::from_translation(lamp);
                slab(&mut mesh, on, Vec3::new(0.32, 0.26, 0.12), YELLOW);
            }
            slab(
                &mut mesh,
                Transform::from_xyz(0.0, 2.23, z),
                Vec3::new(0.12, 1.0, 0.06),
                RED,
            );
        } else {
            slab(
                &mut mesh,
                Transform::from_xyz(0.0, 1.9, z),
                Vec3::new(1.1, 2.2, 0.5),
                DARK,
            );
        }
        boxed(
            &mut mesh,
            Vec3::new(-0.9, 0.25, z - 0.2),
            Vec3::new(0.9, 0.75, z + 0.2),
            DARK,
        );
    }
    // Under it, its bogies and their wheels.
    boxed(
        &mut mesh,
        Vec3::new(-1.0, 0.45, -3.4),
        Vec3::new(1.0, 0.76, 3.4),
        DARK,
    );
    for z in [-5.6, 5.6] {
        boxed(
            &mut mesh,
            Vec3::new(-0.95, 0.25, z - 1.3),
            Vec3::new(0.95, 0.75, z + 1.3),
            DARK,
        );
        for (x, ahead) in [(-0.6, -0.95), (0.6, -0.95), (-0.6, 0.95), (0.6, 0.95)] {
            let axle = Transform::from_xyz(x, 0.38, z + ahead)
                .with_rotation(Quat::from_rotation_z(PI / 2.0));
            drum(
                &mut mesh,
                axle,
                &[(0.0, -0.08), (0.38, -0.08), (0.38, 0.08), (0.0, 0.08)],
                14,
                |_| STEEL,
            );
        }
    }
    if engine {
        // What takes its power from the wire.
        boxed(
            &mut mesh,
            Vec3::new(-0.6, 3.5, -2.6),
            Vec3::new(0.6, 3.8, 2.6),
            STEEL,
        );
        for x in [-0.45, 0.45] {
            let knee = Vec3::new(0.8 * x, 4.25, -1.0);
            bar(&mut mesh, Vec3::new(x, 3.7, 0.5), knee, 0.06, DARK);
            bar(&mut mesh, knee, Vec3::new(0.5 * x, 4.62, 0.3), 0.05, DARK);
        }
        bar(
            &mut mesh,
            Vec3::new(-0.75, 4.62, 0.3),
            Vec3::new(0.75, 4.62, 0.3),
            0.07,
            DARK,
        );
    }
    mesh
}

/// A cable up a mountain, its cabins hung from it: from one station to the
/// other, over a mast at each point between them.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cableway {
    /// Its stations and its masts (x, z), and how high over the ground the
    /// cable is at each (m).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub masts: &'static [(Vec2, f32)],
    /// How many cabins go up it and down it.
    pub cabins: usize,
}

/// How far either side of its middle its two cables are (m), how low its
/// cable hangs between two masts, for each metre between them, and how fast
/// its cabins go (m/s).
const CABLES: f32 = 2.6;
const HANGS: f32 = 0.025;
const RIDES: f32 = 5.0;

impl Cableway {
    /// The cable's way, up and down again: a closed line.
    pub fn line(&self, terrain: &Terrain) -> Line {
        let tops: Vec<Vec3> = (self.masts.iter())
            .map(|&(at, high)| Vec3::new(at.x, terrain.height(at) + high, at.y))
            .collect();
        let side = Vec3::Y
            .cross(tops[tops.len() - 1] - tops[0])
            .normalize_or(Vec3::X);
        let mut points = Vec::new();
        for way in [1.0, -1.0] {
            let mut up: Vec<Vec3> = Vec::new();
            for ends in tops.windows(2) {
                let long = ends[0].distance(ends[1]);
                up.extend((0..12).map(|k| {
                    let t = k as f32 / 12.0;
                    let low = 4.0 * HANGS * long * t * (1.0 - t);
                    ends[0].lerp(ends[1], t) + side * way * CABLES - Vec3::Y * low
                }));
            }
            up.push(tops[tops.len() - 1] + side * way * CABLES);
            if way < 0.0 {
                up.reverse();
            }
            points.extend(up);
        }
        points.push(points[0]);
        Line::through(&points)
    }

    /// The ground it takes: its stations, its masts, and a clearing under it.
    pub fn takes(&self) -> Vec<(Vec2, f32)> {
        let last = self.masts.len() - 1;
        let feet = (self.masts.iter().enumerate())
            .map(|(k, mast)| (mast.0, if k % last == 0 { 12.0 } else { 3.0 }));
        let under = self
            .masts
            .windows(2)
            .flat_map(|ends| (1..8).map(|k| (ends[0].0.lerp(ends[1].0, k as f32 / 8.0), 7.0)));
        feet.chain(under).collect()
    }

    /// Its cables, its masts and its two stations.
    pub fn built(&self, terrain: &Terrain) -> MeshBuilder {
        let mut mesh = MeshBuilder::default();
        let line = self.line(terrain);
        for ends in line.at.windows(7).step_by(6) {
            bar(&mut mesh, ends[0], ends[6], 0.07, DARK);
        }
        let last = self.masts.len() - 1;
        let way = (self.masts[last].0 - self.masts[0].0).normalize();
        let ahead = Vec3::new(way.x, 0.0, way.y);
        let side = Vec3::Y.cross(ahead);
        for (k, &(at, high)) in self.masts.iter().enumerate() {
            let foot = Vec3::new(at.x, terrain.height(at), at.y);
            let on = Transform::from_translation(foot).looking_to(-ahead, Vec3::Y);
            if k == 0 || k == last {
                station(&mut mesh, on, high);
                continue;
            }
            let shaft = [(0.75, -2.0), (0.75, 0.4), (0.45, 0.4), (0.3, high + 0.4)];
            drum(
                &mut mesh,
                Transform::from_translation(foot),
                &shaft,
                12,
                |k| {
                    if k < 2 { CONCRETE } else { STEEL }
                },
            );
            let top = foot + (high + 0.45) * Vec3::Y;
            bar(&mut mesh, top - side * 3.1, top + side * 3.1, 0.4, STEEL);
            for out in [-CABLES, CABLES] {
                let rollers = top + side * out - 0.3 * Vec3::Y;
                bar(
                    &mut mesh,
                    rollers - ahead * 1.3,
                    rollers + ahead * 1.3,
                    0.22,
                    DARK,
                );
            }
        }
        mesh
    }
}

/// A station of the cable's: a hall open at both ends, where `at` says, its
/// cable `high` metres up.
fn station(mesh: &mut MeshBuilder, at: Transform, high: f32) {
    let mut put = |x: f32, y: f32, z: f32, size: Vec3, color: Color| {
        slab(mesh, at * Transform::from_xyz(x, y, z), size, color);
    };
    let floor = high - 3.4;
    put(
        0.0,
        floor / 2.0 - 1.5,
        0.0,
        Vec3::new(10.0, floor + 3.0, 15.0),
        PALE_STONE,
    );
    for x in [-4.6, 4.6] {
        put(x, floor + 2.6, 0.0, Vec3::new(0.5, 5.2, 14.0), WOODS[0]);
        put(
            x * 1.06,
            floor + 3.0,
            0.0,
            Vec3::new(0.12, 1.4, 11.0),
            GLASS,
        );
    }
    for x in [-1.0, 1.0] {
        let roof = Transform::from_xyz(x * 2.9, floor + 6.1, 0.0)
            .with_rotation(Quat::from_rotation_z(-0.3 * x));
        slab(mesh, at * roof, Vec3::new(6.3, 0.24, 17.0), SHINGLES[1]);
    }
    let wheel = at * Transform::from_xyz(0.0, high + 0.1, 0.0);
    drum(
        mesh,
        wheel,
        &[(2.3, -0.12), (CABLES, -0.12), (CABLES, 0.12), (2.3, 0.12)],
        24,
        |_| YELLOW,
    );
    for turn in 0..3 {
        let out = Vec2::from_angle(TAU * turn as f32 / 6.0) * 2.4;
        let on = Vec3::new(out.x, 0.0, out.y);
        bar(
            mesh,
            wheel.transform_point(-on),
            wheel.transform_point(on),
            0.16,
            YELLOW,
        );
    }
}

/// A cabin, hung from its cable at its middle.
pub fn cabin() -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    bar(
        &mut mesh,
        Vec3::new(0.0, 0.05, 0.0),
        Vec3::new(0.0, -1.3, 0.0),
        0.12,
        DARK,
    );
    bar(
        &mut mesh,
        Vec3::new(0.0, 0.0, -0.5),
        Vec3::new(0.0, 0.0, 0.5),
        0.2,
        DARK,
    );
    for (low, high, wide, color) in [
        (-1.5, -1.3, 0.85, WHITE),
        (-2.5, -1.5, 0.95, GLASS),
        (-3.3, -2.5, 0.98, RED),
        (-3.45, -3.3, 0.8, DARK),
    ] {
        boxed(
            &mut mesh,
            Vec3::new(-wide, low, -1.2 * wide),
            Vec3::new(wide, high, 1.2 * wide),
            color,
        );
    }
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let foot = Vec3::new(0.95 * x, -2.55, 1.14 * z);
        bar(&mut mesh, foot, foot + 1.1 * Vec3::Y, 0.1, RED);
    }
    mesh
}

/// A cabin on its cable, so far round it (0 to 1) at the start.
#[derive(Component)]
pub struct Riding {
    pub line: std::sync::Arc<Line>,
    pub from: f32,
}

impl Riding {
    pub fn at(&self, now: f32) -> Transform {
        let long = self.line.long();
        let along = (self.from * long + now * RIDES).rem_euclid(long);
        let ahead = self.line.place((along + 2.0).rem_euclid(long)) - self.line.place(along);
        let way = Vec3::new(ahead.x, 0.0, ahead.z).normalize_or(Vec3::Z);
        Transform::from_translation(self.line.place(along)).looking_to(way, Vec3::Y)
    }
}
