//! The houses of the old city on the bay: stone, under orange tiles, their
//! shutters green, wall to wall along lanes as narrow as they were laid.

use super::kit::*;
use bevy::prelude::*;
use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

/// How high the storey on the street is, and each one over it (m).
const GROUND: f32 = 3.9;
const STOREY: f32 = 3.1;
/// How far a roof comes out over its walls (m), and how steep it is.
const EAVES: f32 = 0.38;
const PITCH: f32 = 0.42;
/// How far into the ground a house goes (m).
const FOOTING: f32 = 3.0;

/// A house.
#[derive(Clone, Copy, Debug)]
pub struct House {
    /// Along its front and back from it (m).
    pub wide: f32,
    pub deep: f32,
    /// How many storeys there are over the one on the street.
    pub storeys: u32,
    /// Whether there are shops on the street, in its front (+Z).
    pub shops: bool,
    /// Whether it is close enough to the lap for its stonework to be made
    /// out: its frames, its balconies, its gutters.
    pub fine: bool,
    /// Whether another house stands against its right side (+X), and against
    /// its left one.
    pub against: [bool; 2],
    pub seed: u32,
}

/// One side of a box: the middle of its foot, the way along it (from left to
/// right as it is looked at), the way it faces, and how long it is.
#[derive(Clone, Copy)]
struct Face {
    foot: Vec3,
    along: Vec3,
    out: Vec3,
    long: f32,
}

impl Face {
    fn at(&self, x: f32, y: f32, out: f32) -> Vec3 {
        self.foot + self.along * x + Vec3::Y * y + self.out * out
    }

    /// A panel about (x, y), `size` across and up, so far `out` of the wall.
    fn panel(
        &self,
        mesh: &mut MeshBuilder,
        (x, y): (f32, f32),
        size: Vec2,
        out: f32,
        color: Color,
    ) {
        let (w, h) = (size.x / 2.0, size.y / 2.0);
        let corners = [(-w, -h), (w, -h), (w, h), (-w, h)]
            .map(|(a, b)| (self.at(x + a, y + b, out), Vec2::new(a, b)));
        mesh.quad(corners, self.out, color);
    }

    /// A ledge about (x, y): its top, its front and what is under it.
    fn ledge(
        &self,
        mesh: &mut MeshBuilder,
        (x, y): (f32, f32),
        size: Vec2,
        out: f32,
        color: Color,
    ) {
        let (w, h) = (size.x / 2.0, size.y / 2.0);
        self.panel(mesh, (x, y), size, out, color);
        for (up, facing) in [(h, Vec3::Y), (-h, Vec3::NEG_Y)] {
            let corners = [(-w, 0.0), (w, 0.0), (w, out), (-w, out)]
                .map(|(a, b)| (self.at(x + a, y + up, b), Vec2::new(a, b)));
            mesh.quad(corners, facing, color);
        }
    }

    /// A piece standing up out of the wall about (x, y): its front and its
    /// two sides.
    fn post(&self, mesh: &mut MeshBuilder, (x, y): (f32, f32), size: Vec2, out: f32, color: Color) {
        let (w, h) = (size.x / 2.0, size.y / 2.0);
        self.panel(mesh, (x, y), size, out, color);
        for side in [-1.0, 1.0] {
            let corners = [(-h, 0.0), (-h, out), (h, out), (h, 0.0)]
                .map(|(b, deep)| (self.at(x + side * w, y + b, deep), Vec2::new(deep, b)));
            mesh.quad(corners, self.along * side, color);
        }
    }

    /// A window of a house looked at from close by: jambs, a lintel and a
    /// sill standing out of the wall, a cornice over it if `noble`, flowers on
    /// some sills.
    fn fine_window(
        &self,
        mesh: &mut MeshBuilder,
        (x, y): (f32, f32),
        size: Vec2,
        green: Color,
        seed: u32,
        noble: bool,
    ) {
        const JAMB: f32 = 0.17;
        let (w, h) = (size.x / 2.0, size.y / 2.0);
        let shut = random01(seed) < 0.25;
        let inside = if shut { green } else { GLASS };
        self.panel(mesh, (x, y), size, 0.02, inside);
        for side in [-1.0, 1.0] {
            let at = (x + side * (w + JAMB / 2.0), y);
            self.post(mesh, at, Vec2::new(JAMB, size.y), 0.11, FRAME);
            if !shut {
                // (Leaning off the wall a little, each its own way.)
                let leaf = Vec2::new(w, size.y + 0.04);
                let to = (x + side * (w + JAMB + leaf.x / 2.0 + 0.02), y);
                let off = 0.14 + 0.1 * random01(seed + 2);
                self.post(mesh, to, leaf, off, green);
            }
        }
        let wide = size.x + 2.0 * JAMB;
        let lintel = (x, y + h + 0.11);
        self.ledge(mesh, lintel, Vec2::new(wide, 0.22), 0.13, FRAME);
        let sill = (x, y - h - 0.08);
        self.ledge(mesh, sill, Vec2::new(wide + 0.24, 0.13), 0.24, FRAME);
        if noble {
            let over = y + h + 0.42;
            self.ledge(mesh, (x, over), Vec2::new(wide + 0.36, 0.13), 0.34, FRAME);
            for side in [-1.0, 1.0] {
                let under = (x + side * (wide / 2.0 - 0.02), over - 0.2);
                self.post(mesh, under, Vec2::new(0.13, 0.28), 0.24, FRAME);
            }
        }
        if random01(seed + 5) < 0.16 {
            let on = |a: f32| (x + a, y - h + 0.1);
            self.ledge(mesh, on(0.0), Vec2::new(size.x, 0.24), 0.34, LEAVES);
            for k in 0..4 {
                let (a, up) = on(size.x * (0.22 * k as f32 - 0.33));
                let bloom = (a, up + 0.1 * random01(seed + 7 + k));
                self.panel(mesh, bloom, Vec2::splat(0.13), 0.36, RED);
            }
        }
    }

    /// A pair of narrow windows under round arches, a thin column between
    /// them, as in the old palaces.
    fn twin_window(&self, mesh: &mut MeshBuilder, (x, y): (f32, f32), tall: f32) {
        const HALF: f32 = 0.36;
        let low = y - tall / 2.0;
        for (side, out, grown, color) in [
            (-1.0, 0.09, 0.2, FRAME),
            (1.0, 0.09, 0.2, FRAME),
            (-1.0, 0.12, 0.0, GLASS),
            (1.0, 0.12, 0.0, GLASS),
        ] {
            let middle = x + side * (HALF + 0.09);
            let (half, springs) = (HALF + grown, low + tall - HALF);
            let size = Vec2::new(2.0 * half, springs - low);
            self.panel(mesh, (middle, (low + springs) / 2.0), size, out, color);
            const PARTS: usize = 6;
            let on = |k: usize| {
                let turn = std::f32::consts::PI * k as f32 / PARTS as f32;
                let on = Vec2::from_angle(turn) * half;
                (self.at(middle + on.x, springs + on.y, out), on)
            };
            for k in 0..PARTS {
                let centre = (self.at(middle, springs, out), Vec2::ZERO);
                mesh.triangle([centre, on(k), on(k + 1)], self.out, color);
            }
        }
        let column = Vec2::new(0.12, tall - HALF);
        self.post(mesh, (x, low + column.y / 2.0), column, 0.24, WHITE_STONE);
        self.ledge(
            mesh,
            (x, low + tall - HALF),
            Vec2::new(0.3, 0.14),
            0.28,
            WHITE_STONE,
        );
        self.ledge(
            mesh,
            (x, low - 0.08),
            Vec2::new(4.0 * HALF + 0.7, 0.15),
            0.26,
            FRAME,
        );
    }

    /// A balcony of stone `wide` metres across, its floor at `y`, on
    /// brackets, its rail of iron or of little columns.
    fn balcony(&self, mesh: &mut MeshBuilder, x: f32, y: f32, wide: f32, iron: bool) {
        const OUT: f32 = 1.0;
        self.ledge(mesh, (x, y - 0.09), Vec2::new(wide, 0.18), OUT, FRAME);
        let ends = [-1.0, 1.0].map(|side| x + side * wide / 2.0);
        for end in ends {
            let corners = [(-0.18, 0.0), (-0.18, OUT), (0.0, OUT), (0.0, 0.0)]
                .map(|(up, out)| self.at(end, y + up, out));
            flat(mesh, corners, self.along * (end - x), FRAME);
        }
        let brackets = (wide / 1.0).round() as i32;
        for k in 0..=brackets {
            let at = x + (k as f32 / brackets as f32 - 0.5) * (wide - 0.3);
            for (up, out) in [(-0.32, 0.72), (-0.56, 0.42)] {
                self.ledge(mesh, (at, y + up), Vec2::new(0.2, 0.26), out, FRAME);
                self.post(mesh, (at, y + up), Vec2::new(0.2, 0.26), out, FRAME);
            }
        }
        let rail = OUT - 0.08;
        let (thick, tall, color) = match iron {
            true => (0.05, 0.95, IRON),
            false => (0.16, 0.85, WHITE_STONE),
        };
        let top = |a: f32, out: f32| self.at(a, y + tall, out);
        bar(mesh, top(ends[0], rail), top(ends[1], rail), thick, color);
        for end in ends {
            bar(mesh, top(end, 0.0), top(end, rail), thick, color);
        }
        let apart = if iron { 0.2 } else { 0.34 };
        let posts = (wide / apart) as i32;
        for k in 0..=posts {
            let a = ends[0] + wide * k as f32 / posts as f32;
            let foot = self.at(a, y, rail);
            let wide = if iron { 0.025 } else { 0.13 };
            bar(mesh, foot, foot + Vec3::Y * tall, wide, color);
        }
    }

    /// A window with its frame of stone, its sill and its shutters, open or
    /// shut.
    fn window(&self, mesh: &mut MeshBuilder, x: f32, y: f32, size: Vec2, green: Color, shut: bool) {
        self.panel(mesh, (x, y), size + 0.32, 0.03, FRAME);
        self.ledge(
            mesh,
            (x, y - size.y / 2.0 - 0.18),
            Vec2::new(size.x + 0.5, 0.1),
            0.16,
            FRAME,
        );
        if shut {
            self.panel(mesh, (x, y), size, 0.07, green);
            return;
        }
        self.panel(mesh, (x, y), size, 0.045, GLASS);
        let leaf = Vec2::new(size.x / 2.0, size.y);
        for side in [-1.0, 1.0] {
            let to = x + side * (size.x / 2.0 + leaf.x / 2.0 + 0.04);
            self.panel(mesh, (to, y), leaf, 0.09, green);
        }
    }

    /// The doors of the shops on the street, each under its arch with its
    /// counter beside the way in, as in all that street.
    fn shop(&self, mesh: &mut MeshBuilder, x: f32, seed: u32) {
        const HALF: f32 = 1.3;
        let arch = |half: f32, out: f32, foot: f32, color: Color, mesh: &mut MeshBuilder| {
            self.panel(
                mesh,
                (x, (foot + 2.2) / 2.0),
                Vec2::new(2.0 * half, 2.2 - foot),
                out,
                color,
            );
            const PARTS: usize = 8;
            for k in 0..PARTS {
                let on = |k: usize| {
                    let turn = std::f32::consts::PI * k as f32 / PARTS as f32;
                    let on = Vec2::from_angle(turn) * Vec2::new(half, 0.8 * half);
                    (self.at(x + on.x, 2.2 + on.y, out), on)
                };
                let middle = (self.at(x, 2.2, out), Vec2::ZERO);
                mesh.triangle([middle, on(k), on(k + 1)], self.out, color);
            }
        };
        arch(HALF + 0.24, 0.05, 0.0, FRAME, mesh);
        arch(HALF, 0.08, 0.0, GLASS, mesh);
        // The way in is one half of it; the counter fills the foot of the
        // other.
        let side = if random01(seed) < 0.5 { 1.0 } else { -1.0 };
        let counter = Vec2::new(HALF, 1.0);
        self.ledge(mesh, (x + side * HALF / 2.0, 0.5), counter, 0.14, FRAME);
        self.panel(
            mesh,
            (x - side * HALF / 2.0, 1.1),
            Vec2::new(HALF - 0.1, 2.2),
            0.1,
            DOOR,
        );
        if random01(seed + 1) < 0.55 {
            // An awning over it, or a lamp beside it.
            // (Of white canvas, but for a few.)
            let cloth = match random01(seed + 2) {
                few if few < 0.12 => CLOTHS[(few * 41.0) as usize],
                _ => CANVAS,
            };
            let on = |x_: f32, y: f32, out: f32| self.at(x + x_, y, out);
            let (low, high) = (2.75, 3.45);
            let slope = [
                on(-1.75, high, 0.1),
                on(1.75, high, 0.1),
                on(1.75, low, 1.5),
                on(-1.75, low, 1.5),
            ];
            flat(mesh, slope, Vec3::Y + self.out * 0.5, cloth);
            flat(mesh, slope, Vec3::NEG_Y - self.out * 0.5, cloth);
            let hem = [
                on(-1.75, low, 1.5),
                on(1.75, low, 1.5),
                on(1.75, low - 0.25, 1.5),
                on(-1.75, low - 0.25, 1.5),
            ];
            flat(mesh, hem, self.out, cloth);
        } else {
            let arm = self.at(x + 2.0, 3.3, 0.0);
            bar(mesh, arm, arm + self.out * 0.7, 0.06, IRON);
            let lamp = Transform::from_translation(arm + self.out * 0.7 - Vec3::Y * 0.3);
            slab(mesh, lamp, Vec3::new(0.26, 0.42, 0.26), CANVAS);
            // The shop's sign, hung out over the street.
            let arm = self.at(x - 1.75, 3.35, 0.0);
            bar(mesh, arm, arm + self.out * 1.05, 0.05, IRON);
            let sign = CLOTHS[(random01(seed + 4) * 4.99) as usize];
            for side in [-1.0, 1.0] {
                let on = |out: f32, up: f32| arm + self.out * out - Vec3::Y * up;
                let corners = [
                    on(0.25, 0.85),
                    on(0.95, 0.85),
                    on(0.95, 0.12),
                    on(0.25, 0.12),
                ];
                flat(mesh, corners, self.along * side, sign);
            }
        }
    }
}

impl House {
    pub fn eaves(&self) -> f32 {
        GROUND + self.storeys as f32 * STOREY + 0.5
    }

    /// The house, its front to +Z, about the middle of its foot.
    pub fn built(&self) -> MeshBuilder {
        let mut mesh = MeshBuilder::default();
        let random = |n: u32| random01(self.seed.wrapping_mul(131) + n);
        let half = Vec2::new(self.wide, self.deep) / 2.0;
        let stone = match random(7) {
            few if few < 0.13 => PLASTERS[(few * 23.0) as usize],
            _ => HOUSES[(random(0) * 4.99) as usize],
        };
        let green = SHUTTERS[(random(1) * 2.99) as usize];
        let eaves = self.eaves();
        for turn in 0..4 {
            let turned = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 * turn as f32);
            let out = turned * Vec3::Z;
            let (long, back) = if turn % 2 == 0 {
                (self.wide, half.y)
            } else {
                (self.deep, half.x)
            };
            let face = Face {
                foot: out * back,
                along: turned * Vec3::X,
                out,
                long,
            };
            self.side(&mut mesh, &face, turn, stone, green);
        }
        self.roof(&mut mesh, half, eaves, stone);
        mesh
    }

    fn side(&self, mesh: &mut MeshBuilder, face: &Face, turn: u32, stone: Color, green: Color) {
        let random = |n: u32| random01(self.seed.wrapping_mul(131) + 1000 * (turn + 1) + n);
        let eaves = self.eaves();
        let half = face.long / 2.0;
        let corners = [
            (-half, -FOOTING),
            (half, -FOOTING),
            (half, eaves),
            (-half, eaves),
        ]
        .map(|(x, y)| face.at(x, y, 0.0));
        flat(mesh, corners, face.out, stone);
        // Against another house there is nothing on it to be seen; at its
        // back, over the one behind it, only its top windows.
        if (turn == 1 && self.against[0]) || (turn == 3 && self.against[1]) {
            return;
        }
        let fine = self.fine && turn != 2;
        // The cornice.
        face.ledge(
            mesh,
            (0.0, eaves - 0.12),
            Vec2::new(face.long, 0.22),
            0.2,
            FRAME,
        );
        let bays = ((face.long - 0.8) / 2.9).floor().max(1.0) as u32;
        let every = face.long / bays as f32;
        let shops = self.shops && turn == 0;
        // What kind of front it has: a palace's, a merchant's with its
        // balcony, or a plain one.
        let front = if fine && turn == 0 { random(3) } else { 1.0 };
        let (palace, merchant) = (front < 0.16, (0.16..0.42).contains(&front));
        if fine {
            // The long stones of its corners, and the gutter with its pipe.
            const STONE: f32 = 0.6;
            for side in [-1.0, 1.0] {
                for k in 0..((eaves - 0.5) / STONE) as i32 {
                    let long = 0.34 + 0.2 * (k % 2) as f32;
                    let at = (side * (half - long / 2.0), STONE * (k as f32 + 0.5));
                    let size = Vec2::new(long, STONE - 0.07);
                    face.panel(mesh, at, size, 0.045, FRAME);
                }
            }
            let gutter = [-half, half].map(|x| face.at(x, eaves + 0.02, EAVES + 0.05));
            bar(mesh, gutter[0], gutter[1], 0.13, COPPER);
            let x = half - 0.75;
            let bend = face.at(x, eaves - 0.6, 0.12);
            bar(mesh, face.at(x, eaves, EAVES), bend, 0.09, COPPER);
            bar(mesh, bend, face.at(x, 0.0, 0.12), 0.09, COPPER);
            // A course at the foot of each storey, on some.
            if palace || random(4) < 0.4 {
                for storey in 1..self.storeys {
                    let up = GROUND + STOREY * storey as f32;
                    face.ledge(mesh, (0.0, up), Vec2::new(face.long, 0.14), 0.1, FRAME);
                }
            }
        }
        if shops {
            // The course over the shops.
            face.ledge(mesh, (0.0, GROUND), Vec2::new(face.long, 0.18), 0.1, FRAME);
        }
        for bay in 0..bays {
            let x = -half + every * (bay as f32 + 0.5);
            for storey in 0..self.storeys {
                let up = GROUND + STOREY * storey as f32 + 1.55;
                let n = 20 + bay * 7 + storey * 90;
                if (!shops && random(n) < 0.14) || (turn == 2 && storey + 1 < self.storeys) {
                    continue;
                }
                // The top storey's are smaller.
                let size = if storey + 1 == self.storeys && self.storeys > 1 {
                    Vec2::new(0.85, 1.15)
                } else {
                    Vec2::new(0.95, 1.65)
                };
                if !fine {
                    face.window(mesh, x, up, size, green, random(n + 1) < 0.3);
                    continue;
                }
                let middle = bay == bays / 2;
                let first = storey == 0 && self.storeys > 1;
                if first && (merchant && middle || palace && bays < 4 && middle) {
                    // A door onto its balcony.
                    let door = Vec2::new(1.05, 2.25);
                    let floor = GROUND + 0.35;
                    let wide = if palace { every * 1.5 } else { 2.3 };
                    let at = (x, floor + door.y / 2.0);
                    face.fine_window(mesh, at, door, green, self.seed + n, true);
                    face.balcony(mesh, x, floor, wide, merchant);
                } else if first && palace {
                    face.twin_window(mesh, (x, up), 1.9);
                } else {
                    let own = self.seed.wrapping_mul(7) + 1000 * turn + n;
                    face.fine_window(mesh, (x, up), size, green, own, first && front < 0.7);
                }
            }
            if turn == 2 {
                continue;
            }
            let n = 700 + bay * 5;
            if shops {
                face.shop(mesh, x, self.seed.wrapping_mul(17) + n);
            } else if random(n) < 0.3 {
                face.panel(mesh, (x, 1.25), Vec2::new(1.5, 2.6), 0.03, FRAME);
                face.panel(mesh, (x, 1.15), Vec2::new(1.1, 2.3), 0.06, DOOR);
            } else if random(n) < 0.7 {
                face.window(
                    mesh,
                    x,
                    2.2,
                    Vec2::new(0.8, 1.1),
                    green,
                    random(n + 1) < 0.6,
                );
            }
        }
    }

    /// A roof of tiles hipped at both ends, its chimney and its dormers.
    fn roof(&self, mesh: &mut MeshBuilder, half: Vec2, eaves: f32, stone: Color) {
        let random = |n: u32| random01(self.seed.wrapping_mul(131) + 5000 + n);
        let tiles = TILES[(random(0) * 7.99) as usize];
        let long_way = half.x >= half.y;
        // Along its ridge and across it.
        let out = half + EAVES;
        let (long, short) = if long_way {
            (out.x, out.y)
        } else {
            (out.y, out.x)
        };
        let on = |a: f32, up: f32, c: f32| {
            if long_way {
                Vec3::new(a, up, c)
            } else {
                Vec3::new(c, up, -a)
            }
        };
        let rise = PITCH * short;
        let hip = if random(1) < 0.45 { short } else { 0.0 };
        let ridge = long - hip;
        let slope = (short * short + rise * rise).sqrt();
        for side in [-1.0_f32, 1.0] {
            let up = on(0.0, 1.0, side * PITCH);
            let corners = [
                (on(-long, eaves, side * short), Vec2::new(-long, 0.0)),
                (on(long, eaves, side * short), Vec2::new(long, 0.0)),
                (on(ridge, eaves + rise, 0.0), Vec2::new(ridge, slope)),
                (on(-ridge, eaves + rise, 0.0), Vec2::new(-ridge, slope)),
            ];
            mesh.quad(corners, up, tiles);
            let end = [
                (on(side * long, eaves, -short), Vec2::new(-short, 0.0)),
                (on(side * long, eaves, short), Vec2::new(short, 0.0)),
                (on(side * ridge, eaves + rise, 0.0), Vec2::new(0.0, slope)),
            ];
            if hip > 0.0 {
                mesh.triangle(end, on(side * PITCH, 1.0, 0.0), tiles);
            } else {
                // (Its gable is over the wall, not over the edge of the roof.)
                let end = end.map(|(at, uv)| (at - on(side * EAVES, 0.0, 0.0), uv));
                mesh.triangle(end, on(side, 0.0, 0.0), stone);
                let face = Face {
                    foot: on(side * (long - EAVES), eaves, 0.0),
                    along: Vec3::Y.cross(on(side, 0.0, 0.0)),
                    out: on(side, 0.0, 0.0),
                    long: 2.0 * short,
                };
                if self.fine {
                    let size = Vec2::new(0.6, 0.75);
                    face.panel(mesh, (0.0, 0.42 * rise), size + 0.28, 0.03, FRAME);
                    face.panel(mesh, (0.0, 0.42 * rise), size, 0.05, GLASS);
                }
            }
        }
        // What is seen of it from the street.
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(a, c)| on(a * long, eaves - 0.01, c * short));
        flat(mesh, corners, Vec3::NEG_Y, SHADED);
        let ends = [on(-ridge, eaves + rise, 0.0), on(ridge, eaves + rise, 0.0)];
        if ridge > 0.3 {
            bar(mesh, ends[0], ends[1], 0.26, tiles);
        }
        // Its chimney, under a little roof of its own.
        for k in 0..(1 + (random(2) < 0.4) as u32) {
            let a = (ridge.max(1.0)) * (1.6 * random(3 + k) - 0.8);
            let c = short * (0.8 * random(5 + k) - 0.4);
            let foot = on(a, eaves + rise * (1.0 - c.abs() / short) - 0.3, c);
            let size = Vec3::new(0.6, 1.7, 0.6);
            boxed(
                mesh,
                foot - size.with_y(0.0) / 2.0,
                foot + size.with_z(0.3).with_x(0.3),
                HOUSES[1],
            );
            let cap = Transform::from_translation(foot + Vec3::Y * 1.75);
            slab(mesh, cap, Vec3::new(0.8, 0.12, 0.8), tiles);
        }
        // Windows laid in its slopes, and what is on it for the television.
        for k in 0..2_u32 {
            if random(20 + k) > 0.34 {
                continue;
            }
            let side = if k == 0 { 1.0 } else { -1.0 };
            let a = (ridge - 0.8).max(0.0) * (2.0 * random(22 + k) - 1.0);
            let on_slope = |x: f32, share: f32, over: f32| {
                on(
                    a + x,
                    eaves + rise * share + over,
                    side * short * (1.0 - share),
                )
            };
            for (wide, grown, over, color) in [(0.62, 0.04, 0.05, COPPER), (0.48, 0.0, 0.08, GLASS)]
            {
                let (low, high) = (0.42 - grown, 0.7 + grown);
                let corners = [
                    on_slope(-wide, low, over),
                    on_slope(wide, low, over),
                    on_slope(wide, high, over),
                    on_slope(-wide, high, over),
                ];
                flat(mesh, corners, on(0.0, 1.0, side * PITCH), color);
            }
        }
        if self.fine && random(24) < 0.4 {
            let foot = on(-0.7 * ridge, eaves + rise, 0.0);
            bar(mesh, foot, foot + Vec3::Y * 2.1, 0.04, IRON);
            for k in 0..4 {
                let up = Vec3::Y * (2.05 - 0.2 * k as f32);
                let half = Vec3::X * (0.55 - 0.09 * k as f32);
                bar(mesh, foot + up - half, foot + up + half, 0.025, IRON);
            }
        }
        // Dormers along the front of the houses with shops.
        if self.shops && long_way {
            let count = (ridge / 2.2).max(1.0) as i32;
            for k in 0..count {
                let a = (k as f32 - (count - 1) as f32 / 2.0) * 3.0;
                let c = 0.62 * short;
                let foot = on(a, eaves + rise * 0.38 - 0.2, c);
                let (low, high) = (Vec3::new(-0.6, 0.0, -1.5), Vec3::new(0.6, 1.35, 0.0));
                boxed(mesh, foot + low, foot + high, HOUSES[2]);
                let face = Face {
                    foot,
                    along: Vec3::X,
                    out: Vec3::Z,
                    long: 1.2,
                };
                face.panel(mesh, (0.0, 0.75), Vec2::new(0.8, 0.9), 0.03, GLASS);
                for side in [-1.0, 1.0] {
                    let on = |x: f32, y: f32, z: f32| foot + Vec3::new(x, y, z);
                    let corners = [
                        on(side * 0.8, 1.3, 0.2),
                        on(side * 0.8, 1.3, -2.0),
                        on(0.0, 1.75, -2.0),
                        on(0.0, 1.75, 0.2),
                    ];
                    flat(mesh, corners, Vec3::new(side * 0.5, 1.0, 0.0), tiles);
                }
                let gable = [(-0.8, 1.3), (0.8, 1.3), (0.0, 1.75)]
                    .map(|(x, y)| (foot + Vec3::new(x, y, 0.05), Vec2::new(x, y)));
                mesh.triangle(gable, Vec3::Z, HOUSES[2]);
            }
        }
    }
}
