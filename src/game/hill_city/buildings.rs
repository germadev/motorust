//! The buildings of Siete Colinas that are made in code: the flats along its
//! streets, with their bay windows, or of brick with their fire escapes, or
//! of stucco; the offices of the centre; and the houses of the blocks behind
//! them, simpler, seen from afar.

use super::*;

/// How high the storey on the street is, and each one over it (m).
const STREET_FLOOR: f32 = 4.2;
const STOREY: f32 = 3.2;

const IRON: Color = Color::srgb(0.12, 0.12, 0.13);
const BRICK: [Color; 5] = [
    Color::srgb(0.52, 0.29, 0.21),
    Color::srgb(0.6, 0.38, 0.27),
    Color::srgb(0.42, 0.25, 0.2),
    Color::srgb(0.63, 0.5, 0.38),
    Color::srgb(0.47, 0.34, 0.28),
];
const STUCCO: [Color; 6] = [
    Color::srgb(0.83, 0.78, 0.67),
    Color::srgb(0.78, 0.65, 0.53),
    Color::srgb(0.72, 0.76, 0.74),
    Color::srgb(0.8, 0.7, 0.62),
    Color::srgb(0.68, 0.72, 0.64),
    Color::srgb(0.86, 0.84, 0.79),
];
const CLOTHS: [Color; 5] = [
    Color::srgb(0.5, 0.2, 0.17),
    Color::srgb(0.22, 0.36, 0.33),
    Color::srgb(0.25, 0.32, 0.45),
    Color::srgb(0.66, 0.5, 0.25),
    Color::srgb(0.36, 0.22, 0.34),
];

impl Site<'_> {
    /// The four walls of a box from `low` to `high`, its front of one kind
    /// and the other three of another; no roof.
    fn shell(&mut self, low: Vec3, high: Vec3, color: Color, front: Wall, rest: Wall) {
        let on = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let at = self.at;
        let mut side = |a: (f32, f32), b: (f32, f32), facing: Vec3, wall: Wall| {
            // Its texture laid from its own corner, whole windows across it
            // and whole floors up it.
            let long = Vec2::new(b.0 - a.0, b.1 - a.1).length();
            let told = (Vec2::new(long, high.y - low.y) / wall.tile() * 2.0).round() / 2.0;
            let told = told.max(Vec2::splat(0.5));
            let corners = [
                (at * on(a.0, low.y, a.1), Vec2::ZERO),
                (at * on(b.0, low.y, b.1), Vec2::new(told.x, 0.0)),
                (at * on(b.0, high.y, b.1), Vec2::new(told.x, -told.y)),
                (at * on(a.0, high.y, a.1), Vec2::new(0.0, -told.y)),
            ];
            let mesh = self.city.mesh(at.translation, wall);
            mesh.quad(corners, at.rotation * facing, color);
        };
        side((low.x, high.z), (high.x, high.z), Vec3::Z, front);
        side((high.x, low.z), (low.x, low.z), Vec3::NEG_Z, rest);
        side((high.x, high.z), (high.x, low.z), Vec3::X, rest);
        side((low.x, low.z), (low.x, high.z), Vec3::NEG_X, rest);
    }

    /// A flat roof from `low` to `high` across, at `up`, gravelled, within
    /// its parapet's inner sides, `deep` metres down.
    fn roofed(&mut self, low: Vec2, high: Vec2, up: f32, deep: f32) {
        let floor = up - deep;
        let on = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let gravel = Color::srgb(0.5, 0.48, 0.45);
        self.quad(
            [
                on(low.x, floor, low.y),
                on(high.x, floor, low.y),
                on(high.x, floor, high.y),
                on(low.x, floor, high.y),
            ],
            Vec3::Y,
            gravel,
        );
        let inside = gravel.mix(&Color::BLACK, 0.25);
        for (a, b, facing) in [
            ((low.x, high.y), (high.x, high.y), Vec3::NEG_Z),
            ((low.x, low.y), (high.x, low.y), Vec3::Z),
            ((low.x, low.y), (low.x, high.y), Vec3::X),
            ((high.x, low.y), (high.x, high.y), Vec3::NEG_X),
        ] {
            self.quad(
                [
                    on(a.0, floor, a.1),
                    on(b.0, floor, b.1),
                    on(b.0, up, b.1),
                    on(a.0, up, a.1),
                ],
                facing,
                inside,
            );
        }
    }

    /// A ledge out of the plane that faces `facing`, its middle on it, so
    /// `wide`, `high` and so far `out`: its top, its front and its underside.
    fn ledge(&mut self, middle: Vec3, wide: f32, high: f32, out: f32, facing: Vec3, color: Color) {
        let across = Vec3::Y.cross(facing).normalize_or(Vec3::X) * wide / 2.0;
        let (up, out) = (Vec3::Y * high / 2.0, facing * out);
        let (a, b) = (middle - across, middle + across);
        self.quad([a + up, b + up, b + up + out, a + up + out], Vec3::Y, color);
        self.quad(
            [a - up + out, b - up + out, b + up + out, a + up + out],
            facing,
            color,
        );
        let under = color.mix(&Color::BLACK, 0.45);
        self.quad(
            [a - up, b - up, b - up + out, a - up + out],
            Vec3::NEG_Y,
            under,
        );
    }

    /// A window with its sill, and what is over it.
    fn dressed_window(&mut self, middle: Vec3, size: Vec2, facing: Vec3, trim: Color) {
        self.window(middle, size, facing);
        let half = size.y / 2.0;
        let wide = size.x + 0.5;
        let (sill, head) = (Vec3::Y * (half + 0.2), Vec3::Y * (half + 0.24));
        self.lip(middle - sill, wide, 0.14, 0.2, facing, trim);
        self.lip(middle + head, wide, 0.2, 0.14, facing, trim);
    }

    /// A ledge over the heads of all who see it: its front and its underside.
    fn lip(&mut self, middle: Vec3, wide: f32, high: f32, out: f32, facing: Vec3, color: Color) {
        let across = Vec3::Y.cross(facing).normalize_or(Vec3::X) * wide / 2.0;
        let (up, out) = (Vec3::Y * high / 2.0, facing * out);
        let (a, b) = (middle - across, middle + across);
        let front = [a - up + out, b - up + out, b + up + out, a + up + out];
        self.quad(front, facing, color);
        let under = [a - up, b - up, b - up + out, a - up + out];
        self.quad(under, Vec3::NEG_Y, color.mix(&Color::BLACK, 0.45));
    }

    /// A bay standing out of the front at `x`, `wide` across and `out` deep,
    /// its two sides aslant, from `low` up over `storeys` floors, a window on
    /// each side of it on each.
    fn bay(&mut self, x: f32, (wide, out): (f32, f32), low: f32, storeys: u32, paint: Color) {
        let high = low + storeys as f32 * STOREY;
        let (near, far) = (wide / 2.0, wide * 0.29);
        let plan = [(-near, 0.0), (-far, out), (far, out), (near, 0.0)];
        let on = |k: usize, y: f32| Vec3::new(x + plan[k].0, y, plan[k].1);
        for k in 0..3 {
            let (a, b) = (on(k, low), on(k + 1, low));
            let facing = (b - a).normalize().cross(Vec3::Y);
            self.quad([a, b, on(k + 1, high), on(k, high)], facing, paint);
            let across = a.distance(b);
            for storey in 0..storeys {
                let up = low + STOREY * (storey as f32 + 0.54);
                let size = Vec2::new(across - 0.44, 1.8);
                let middle = ((a + b) / 2.0).with_y(up);
                self.window(middle, size, facing);
                // The panel under it, and the band between two floors.
                let band = middle - Vec3::Y * (STOREY * 0.54 - 0.12);
                self.lip(band, across + 0.08, 0.2, 0.09, facing, TRIM);
            }
        }
        let under = paint.mix(&Color::BLACK, 0.4);
        self.quad(
            [on(0, low), on(1, low), on(2, low), on(3, low)],
            Vec3::NEG_Y,
            under,
        );
        self.quad(
            [on(0, high), on(1, high), on(2, high), on(3, high)],
            Vec3::Y,
            TRIM,
        );
    }

    /// A cornice along the top of a front, `half` metres to each side, on
    /// its brackets; how far it stands out.
    fn cornice(&mut self, half: f32, up: f32, out: f32, color: Color) {
        self.floating(
            Vec3::new(-half - 0.12, up, -0.3),
            Vec3::new(half + 0.12, up + 0.34, out),
            color,
        );
        self.floating(
            Vec3::new(-half - 0.04, up - 0.5, -0.3),
            Vec3::new(half + 0.04, up, 0.42 * out),
            color.mix(&Color::BLACK, 0.06),
        );
        let count = (2.0 * half / 1.25).round() as u32;
        for k in 0..=count {
            let x = (half - 0.2) * (2.0 * k as f32 / count as f32 - 1.0);
            self.ledge(
                Vec3::new(x, up - 0.24, 0.42 * out),
                0.22,
                0.46,
                0.42 * out,
                Vec3::Z,
                color,
            );
        }
    }

    /// Steel balconies in front of the windows at `x`, one to a floor, and
    /// the stairs from each to the next.
    fn fire_escape(&mut self, x: f32, low: f32, storeys: u32) {
        const OUT: f32 = 1.15;
        const HALF: f32 = 1.75;
        for storey in 0..storeys {
            let up = low + STOREY * storey as f32 + 0.25;
            self.floating(
                Vec3::new(x - HALF, up - 0.07, 0.05),
                Vec3::new(x + HALF, up, OUT),
                IRON,
            );
            let on = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
            for rail in [0.5, 0.98] {
                let y = up + rail;
                let front = [on(x - HALF, y, OUT), on(x + HALF, y, OUT)];
                self.beam(front[0], front[1], 0.05, 0.05, IRON);
                for side in front {
                    self.beam(side.with_z(0.05), side, 0.05, 0.05, IRON);
                }
            }
            for k in 0..=5 {
                let x = x + HALF * (2.0 * k as f32 / 5.0 - 1.0);
                self.beam(on(x, up, OUT), on(x, up + 0.98, OUT), 0.045, 0.045, IRON);
            }
            if storey + 1 < storeys {
                let way = if storey % 2 == 0 { 1.0 } else { -1.0 };
                for z in [0.42, 0.98] {
                    self.beam(
                        on(x - way * 1.3, up, z),
                        on(x + way * 1.3, up + STOREY - 0.05, z),
                        0.06,
                        0.16,
                        IRON,
                    );
                }
                for k in 1..8 {
                    let t = k as f32 / 8.0;
                    let step = on(x + way * (2.6 * t - 1.3), up + (STOREY - 0.05) * t, 0.7);
                    self.lip(step - Vec3::Z * 0.28, 0.2, 0.05, 0.56, Vec3::Z, IRON);
                }
            }
        }
        // The ladder that comes down to the street.
        for side in [-0.2, 0.2] {
            let top = Vec3::new(x - 1.2 + side, low + 0.2, OUT - 0.1);
            self.beam(top - Vec3::Y * 1.7, top, 0.05, 0.05, IRON);
        }
    }

    /// The shops along a front's foot: their windows between posts, a door
    /// to each, a band for their names, and awnings.
    fn shops(&mut self, half: f32, front: f32, trim: Color, n: u32) {
        let r = |k: u32| random01(n.wrapping_mul(97) + k);
        let count = (2.0 * half / 4.7).round().max(1.0) as u32;
        let step = 2.0 * half / count as f32;
        for k in 0..=count {
            let x = (half - 0.17) * (2.0 * k as f32 / count as f32 - 1.0);
            let low = Vec3::new(x - 0.17, 0.0, front - 0.05);
            self.plain(
                low,
                Vec3::new(x + 0.17, STREET_FLOOR - 0.5, front + 0.16),
                trim,
            );
        }
        let first = pick(&CLOTHS, r(3));
        for k in 0..count {
            let own = |m: u32| r(20 + 9 * k + m);
            let x = -half + (k as f32 + 0.5) * step;
            // A door to one side, and a pane beside it, over a low wall.
            let side = if own(0) < 0.5 { -1.0 } else { 1.0 };
            let door = Vec3::new(x + side * (0.5 * step - 0.95), 1.28, front);
            self.window(door, Vec2::new(0.95, 2.3), Vec3::Z);
            let wide = step - 2.3;
            let pane = Vec3::new(x - side * 0.75, 1.72, front);
            self.window(pane, Vec2::new(wide, 1.9), Vec3::Z);
            for bar in 1..(wide / 1.3).round() as u32 {
                let at = wide * (bar as f32 / (wide / 1.3).round() - 0.5);
                let middle = pane + Vec3::new(at, 0.0, 0.05);
                self.ledge(middle, 0.07, 1.9, 0.05, Vec3::Z, trim);
            }
            // The panes over them, and the board.
            let over = Vec3::new(x, 3.05, front);
            self.window(over, Vec2::new(step - 0.7, 0.4), Vec3::Z);
            let cloth = if own(1) < 0.45 {
                first
            } else {
                pick(&CLOTHS, own(2))
            };
            let board = Vec3::new(x, STREET_FLOOR - 0.52, front);
            self.ledge(board, step - 0.3, 0.62, 0.14, Vec3::Z, cloth);
            if own(3) < 0.6 {
                self.awning(x, 0.45 * step, front + 0.15, cloth, own(4) < 0.6);
            }
        }
        let band = Vec3::new(0.0, STREET_FLOOR - 0.06, front);
        self.ledge(band, 2.0 * half + 0.2, 0.26, 0.36, Vec3::Z, trim);
    }

    /// An awning over a shop, `half` metres to each side of `x`: in stripes,
    /// or of one colour.
    fn awning(&mut self, x: f32, half: f32, front: f32, cloth: Color, striped: bool) {
        let stripes = if striped { 8 } else { 1 };
        let (top, low, out) = (3.42, 2.72, 1.5);
        for stripe in 0..stripes {
            let at = |s: u32| x + half * (2.0 * s as f32 / stripes as f32 - 1.0);
            let (a, b) = (at(stripe), at(stripe + 1));
            let color = if stripe % 2 == 0 { cloth } else { TRIM };
            let on = |x: f32, y: f32, z: f32| Vec3::new(x, y, front + z);
            let slope = [
                on(a, top, 0.0),
                on(b, top, 0.0),
                on(b, low, out),
                on(a, low, out),
            ];
            self.quad(slope, Vec3::new(0.0, 1.0, 0.45), color);
            self.quad(
                slope,
                Vec3::new(0.0, -1.0, -0.45),
                color.mix(&Color::BLACK, 0.5),
            );
            // Its edge hanging.
            let edge = [
                on(a, low - 0.28, out),
                on(b, low - 0.28, out),
                on(b, low, out),
                on(a, low, out),
            ];
            self.quad(edge, Vec3::Z, color);
        }
    }

    /// The street floor of a building of flats with no shop: steps up to its
    /// door, and garages.
    fn garages(&mut self, half: f32, front: f32, trim: Color, n: u32) {
        let r = |k: u32| random01(n.wrapping_mul(89) + k);
        let side = if r(1) < 0.5 { -1.0 } else { 1.0 };
        let door = side * (half - 1.7);
        // The steps, its porch, and the door with a pane over it.
        for step in 0..5 {
            let up = 0.24 * (step + 1) as f32;
            self.plain(
                Vec3::new(door - 1.1, 0.0, front),
                Vec3::new(door + 1.1, up, front + 0.34 * (5 - step) as f32),
                CONCRETE,
            );
        }
        for post in [-1.0, 1.0] {
            let x = door + post * 1.05;
            self.plain(
                Vec3::new(x - 0.13, 0.0, front),
                Vec3::new(x + 0.13, 3.6, front + 0.3),
                trim,
            );
        }
        self.ledge(Vec3::new(door, 3.66, front), 2.7, 0.3, 0.7, Vec3::Z, trim);
        self.window(Vec3::new(door, 2.35, front), Vec2::new(1.1, 2.2), Vec3::Z);
        let room = 2.0 * half - 3.6;
        let count = (room / 3.3).floor().max(1.0) as u32;
        let wood = pick(
            &[
                TRIM,
                Color::srgb(0.42, 0.3, 0.2),
                Color::srgb(0.5, 0.52, 0.52),
            ],
            r(2),
        );
        for k in 0..count {
            let x = -side * (half - room * (k as f32 + 0.5) / count as f32);
            let middle = Vec3::new(x, 1.3, front);
            self.ledge(middle, 2.7, 2.6, 0.04, Vec3::Z, trim);
            for panel in 0..4 {
                let up = Vec3::new(x, 0.36 + 0.62 * panel as f32, front + 0.04);
                self.ledge(up, 2.4, 0.54, 0.04, Vec3::Z, wood);
            }
        }
        let band = Vec3::new(0.0, STREET_FLOOR - 0.1, front);
        self.ledge(band, 2.0 * half + 0.1, 0.24, 0.24, Vec3::Z, trim);
    }

    /// What is on a flat roof: the head of its stairs, chimneys, a skylight,
    /// or a water tank on its legs.
    fn on_the_roof(&mut self, half: f32, deep: f32, up: f32, n: u32) {
        let r = |k: u32| random01(n.wrapping_mul(73) + k);
        let grey = Color::srgb(0.58, 0.56, 0.52);
        let x = half * (r(1) - 0.5);
        self.plain(
            Vec3::new(x - 1.3, up - 0.9, -0.72 * deep),
            Vec3::new(x + 1.3, up + 1.9, -0.72 * deep + 3.2),
            grey,
        );
        for k in 0..2 + (r(2) * 2.0) as u32 {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let at = Vec3::new(
                side * (half - 0.6),
                up - 0.9,
                -deep * (0.2 + 0.24 * k as f32),
            );
            let out = Vec3::new(0.35, 0.0, 0.5);
            self.plain(at - out, at + out + Vec3::Y * 2.3, pick(&BRICK, r(5)));
        }
        if r(4) < 0.4 {
            let foot = Vec3::new(-x.signum() * half * 0.45, up + 1.2, -deep * 0.45);
            let wood = Color::srgb(0.45, 0.36, 0.29);
            self.round(foot, (1.45, 1.4), 2.6, 10, wood);
            let cap = Color::srgb(0.35, 0.34, 0.33);
            self.round(foot + Vec3::Y * 2.6, (1.65, 0.0), 1.1, 10, cap);
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let leg = foot + Vec3::new(x, -2.1, z);
                self.beam(leg, leg + Vec3::Y * 2.1, 0.18, 0.18, STEEL);
            }
            for y in [0.6, 1.4, 2.2] {
                self.round(foot + Vec3::Y * y, (1.5, 1.5), 0.1, 10, IRON);
            }
        }
    }
}

/// A block of flats, `wide` across, down to `foot`: of boards with bay
/// windows, of brick with a fire escape, or of stucco.
pub(super) fn flats(site: &mut Site, wide: f32, foot: f32, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(41) + k);
    let kind = r(5);
    let half = wide / 2.0;
    let deep = 14.0;
    let storeys = 3 + (r(2) * 3.0) as u32;
    let top = STREET_FLOOR + storeys as f32 * STOREY;
    let shops = r(6) < 0.7;
    let (paint, front, rest, trim) = if kind < 0.42 {
        (pick(&PAINTS, r(1)), Wall::Boards, Wall::Flats, TRIM)
    } else if kind < 0.72 {
        let trim = Color::srgb(0.7, 0.64, 0.54);
        (pick(&BRICK, r(1)), Wall::Brick, Wall::BrickFlats, trim)
    } else {
        let paint = pick(&STUCCO, r(1));
        (
            paint,
            Wall::Plain,
            Wall::Flats,
            paint.mix(&Color::WHITE, 0.5),
        )
    };
    // The walls, up past the roof.
    let parapet = top + 0.9;
    let (low, high) = (
        Vec3::new(-half, STREET_FLOOR, -deep),
        Vec3::new(half, top, 0.0),
    );
    site.shell(low, high, paint, front, rest);
    let (low, high) = (low.with_y(top), high.with_y(parapet));
    site.shell(low, high, paint, front, Wall::Plain);
    site.roofed(low.xz(), high.xz(), parapet, 0.9);
    let base = paint.mix(&Color::srgb(0.4, 0.37, 0.35), 0.5);
    site.plain(
        Vec3::new(-half, foot, -deep),
        Vec3::new(half, STREET_FLOOR, 0.1),
        base,
    );
    if shops {
        site.shops(half, 0.1, trim, n);
    } else {
        site.garages(half, 0.1, trim, n);
    }
    let floor = |storey: u32| STREET_FLOOR + STOREY * (storey as f32 + 0.54);
    if kind < 0.42 {
        // Bays, and between two of them a window to each floor.
        let bays = (wide / 5.6).round().max(2.0) as u32;
        let step = wide / bays as f32;
        let own = paint.mix(&Color::WHITE, 0.12);
        for k in 0..bays {
            let x = -half + (k as f32 + 0.5) * step;
            site.bay(x, (3.1, 1.0), STREET_FLOOR + 0.12, storeys, own);
            if k > 0 {
                for storey in 0..storeys {
                    let middle = Vec3::new(x - step / 2.0, floor(storey), 0.0);
                    site.dressed_window(middle, Vec2::new(0.95, 1.8), Vec3::Z, TRIM);
                }
            }
        }
        site.cornice(half, top + 0.5, 1.3, TRIM);
    } else {
        let brick = kind < 0.72;
        let count = (wide / 2.7).round() as u32;
        let step = wide / count as f32;
        let escape = brick.then(|| (count / 2).max(1));
        for k in 0..count {
            let x = -half + (k as f32 + 0.5) * step;
            for storey in 0..storeys {
                let middle = Vec3::new(x, floor(storey), 0.0);
                let size = Vec2::new(if brick { 1.15 } else { 1.5 }, 1.85);
                site.dressed_window(middle, size, Vec3::Z, trim);
            }
        }
        if let Some(k) = escape {
            // Piers between the windows, and the stairs before two of them.
            for k in (0..=count).step_by(2) {
                let x = (half - 0.25) * (2.0 * k as f32 / count as f32 - 1.0);
                let middle = Vec3::new(x, (STREET_FLOOR + top) / 2.0 + 0.2, 0.0);
                site.ledge(middle, 0.5, top - STREET_FLOOR, 0.16, Vec3::Z, paint);
            }
            site.fire_escape(-half + k as f32 * step, STREET_FLOOR, storeys);
            site.cornice(half, top + 0.55, 0.95, paint.mix(&Color::BLACK, 0.3));
        } else {
            // Fins up its middle and past its top, and a band at each floor.
            for storey in 1..storeys {
                let up = STREET_FLOOR + STOREY * storey as f32;
                let band = Vec3::new(0.0, up - 0.02, 0.0);
                site.ledge(band, wide, 0.16, 0.1, Vec3::Z, trim);
            }
            let from = STREET_FLOOR + 0.2;
            for (x, over) in [(-0.9, 1.5), (0.0, 2.4), (0.9, 1.5)] {
                site.plain(
                    Vec3::new(x - 0.2, from, -0.2),
                    Vec3::new(x + 0.2, parapet + over, 0.34),
                    trim,
                );
            }
            let coping = Vec3::new(0.0, parapet - 0.12, 0.0);
            site.ledge(coping, wide + 0.1, 0.3, 0.22, Vec3::Z, trim);
            // Its sign, out over the pavement, up the front.
            if shops && r(8) < 0.5 {
                let x = if r(9) < 0.5 { -half + 0.7 } else { half - 0.7 };
                let cloth = pick(&CLOTHS, r(10));
                site.floating(
                    Vec3::new(x - 0.16, STREET_FLOOR + 1.2, 0.35),
                    Vec3::new(x + 0.16, top - 1.4, 1.75),
                    cloth,
                );
                for y in [STREET_FLOOR + 1.8, top - 2.0] {
                    let on = Vec3::new(x, y, 0.0);
                    site.beam(on, on + Vec3::Z * 0.5, 0.1, 0.1, IRON);
                }
            }
        }
    }
    site.on_the_roof(half, deep, parapet, n);
}

/// What a tall building is like.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tall {
    /// Of the twenties: stone, its piers going up past each step back, to a
    /// crown of its own.
    Stepped,
    /// A slab of glass between two blind walls of stone, fins up its front.
    Slab,
    /// Glass, its corners cut, a band of plant half way up.
    Cut,
    /// Round, its floors told by bands.
    Drum,
    /// Two shafts, one higher, and the lifts between them.
    Pair,
    /// Narrowing all the way up, a cross of steel over each of its faces.
    Braced,
    /// Of the eighties: stone with a strip of glass up its middle and a
    /// gable for a top.
    Gabled,
    /// Of brick, with bays all the way up: flats with a view.
    Bays,
}

impl Tall {
    const ALL: [Self; 8] = [
        Tall::Stepped,
        Tall::Slab,
        Tall::Cut,
        Tall::Drum,
        Tall::Pair,
        Tall::Braced,
        Tall::Gabled,
        Tall::Bays,
    ];
}

/// Glass of several tints, and the stones between it.
const GLASSES: [Color; 6] = [
    Color::srgb(0.62, 0.72, 0.78),
    Color::srgb(0.5, 0.62, 0.62),
    Color::srgb(0.72, 0.7, 0.62),
    Color::srgb(0.56, 0.6, 0.68),
    Color::srgb(0.78, 0.8, 0.8),
    Color::srgb(0.46, 0.44, 0.42),
];
const STONES: [Color; 6] = [
    Color::srgb(0.8, 0.76, 0.68),
    Color::srgb(0.72, 0.62, 0.52),
    Color::srgb(0.62, 0.61, 0.6),
    Color::srgb(0.84, 0.83, 0.79),
    Color::srgb(0.58, 0.46, 0.4),
    Color::srgb(0.7, 0.68, 0.6),
];

/// An office building made here, `wide` across, `deep` back and `high` up:
/// on a foot of columns, a tower of one of the ways of [`Tall`], or a lower
/// one of glass, of stone or of brick.
pub(super) fn office(site: &mut Site, wide: f32, deep: f32, foot: f32, high: f32, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(43) + k);
    let half = wide / 2.0;
    let kind = Tall::ALL[((r(11) * 8.0) as usize).min(7)];
    let stone = pick(&STONES, r(1));
    foot_of_columns(site, (wide, deep), foot, stone, n);
    let (low, high) = (HALL, high.max(HALL + 8.0));
    let (a, b) = (Vec3::new(-half, low, -deep), Vec3::new(half, high, 0.0));
    let glass = pick(&GLASSES, r(2));
    if high < 34.0 {
        // A lower one: its walls, its cornice and what is on its roof.
        let (paint, wall) = match r(3) {
            x if x < 0.3 => (glass, Wall::Offices),
            x if x < 0.7 => (stone, Wall::Deco),
            _ => (pick(&BRICK, r(4)), Wall::BrickFlats),
        };
        site.shell(a, b, paint, wall, wall);
        site.crowned(a, b, stone, 0.5);
        if wall != Wall::Offices {
            site.corner_piers(a, b, 0.7, stone);
        }
        site.plant(a, b, stone, n);
        return;
    }
    match kind {
        Tall::Stepped => {
            let steps = 3 + (r(5) * 2.0) as usize;
            let (mut low, mut inset) = (low, 0.0);
            for step in 0..steps {
                let share = [0.5, 0.7, 0.86, 1.0][step + 4 - steps];
                let to = low.max(high * share);
                let a = Vec3::new(-half + inset, low, -deep + inset);
                let b = Vec3::new(half - inset, to, -inset);
                site.shell(a, b, stone, Wall::Deco, Wall::Deco);
                site.piers(a, b, 5.6, 1.8, stone);
                site.crowned(a, b, stone, 0.25);
                low = to;
                inset += wide.min(deep) * (0.07 + 0.035 * r(6 + step as u32));
            }
            // Its crown: a lantern, a cap of copper, and a mast.
            let out = (wide.min(deep) / 2.0 - inset).max(2.0) * 0.9;
            let at = Vec3::new(0.0, high, -deep / 2.0);
            let copper = Color::srgb(0.4, 0.55, 0.49);
            site.round(at, (out, out), 4.5, 8, stone);
            site.round(at + Vec3::Y * 4.5, (out * 1.08, out * 0.25), 6.5, 8, copper);
            site.round(at + Vec3::Y * 11.0, (0.45, 0.08), 9.0, 6, STEEL);
        }
        Tall::Slab => {
            let wall = 1.4;
            let (c, d) = (a + Vec3::X * wall, b - Vec3::X * wall);
            site.shell(c, d, glass, Wall::Offices, Wall::Offices);
            for x in [a.x, b.x - wall] {
                let from = Vec3::new(x, low, a.z - 0.7);
                site.plain(from, Vec3::new(x + wall, high + 2.6, 0.7), stone);
            }
            site.piers(c, d, 3.6, 0.6, glass.mix(&Color::WHITE, 0.45));
            for up in [0.33, 0.66] {
                site.belt(
                    a,
                    b,
                    low + (high - low) * up,
                    3.0,
                    stone.mix(&Color::BLACK, 0.3),
                );
            }
            site.crowned(c, d, stone, 0.1);
            site.plant(a, b, stone, n);
        }
        Tall::Cut => {
            let cut = wide.min(deep) * 0.2;
            let waist = low + (high - low) * (0.4 + 0.3 * r(6));
            let ring = |grown: f32| corners_cut(a, b, cut, grown);
            site.walls(&ring(0.0), low, waist, glass, Wall::Offices);
            site.walls(&ring(-0.7), waist, waist + 3.6, STEEL, Wall::Plain);
            site.walls(&ring(0.0), waist + 3.6, high, glass, Wall::Offices);
            for up in [waist - 0.5, waist + 3.4, high - 0.2] {
                site.hoop(&ring(0.4), up, 0.7, stone);
            }
            site.lid(&ring(0.0), high, stone);
            let (c, d) = (
                a.lerp(b, 0.22).with_y(high),
                a.lerp(b, 0.78).with_y(high + 5.0),
            );
            site.shell(c, d, glass, Wall::Offices, Wall::Offices);
            site.crowned(c, d, stone, 0.3);
            site.plant(c, d, stone, n);
        }
        Tall::Drum => {
            let out = wide.min(deep) / 2.0;
            let middle = Vec2::new(0.0, -deep / 2.0);
            let ring = |out: f32| -> Vec<Vec2> {
                let turn = |k: u32| TAU * k as f32 / 16.0;
                (0..16)
                    .map(|k| middle + out * Vec2::new(turn(k).cos(), -turn(k).sin()))
                    .collect()
            };
            site.walls(&ring(out), low, high, glass, Wall::Offices);
            let bands = ((high - low) / 7.4).round() as u32;
            for k in 1..=bands {
                let up = low + (high - low) * k as f32 / bands as f32;
                site.hoop(&ring(out + 0.45), up - 0.6, 1.1, stone);
            }
            site.lid(&ring(out), high, stone);
            site.walls(&ring(out * 0.72), high, high + 5.2, stone, Wall::Plain);
            site.hoop(&ring(out * 0.8), high + 4.8, 0.7, stone);
            site.lid(&ring(out * 0.72), high + 5.2, stone);
            let mast = Vec3::new(middle.x, high + 5.2, middle.y);
            site.round(mast, (0.4, 0.1), 10.0, 6, STEEL);
        }
        Tall::Pair => {
            let split = half * (0.1 + 0.25 * r(6));
            let lower = high * (0.72 + 0.14 * r(7));
            let first = (a, Vec3::new(split - 1.6, high, -deep * 0.12));
            let second = (
                Vec3::new(split + 1.6, low, -deep * 0.88),
                Vec3::new(half, lower, 0.0),
            );
            for (a, b) in [first, second] {
                site.shell(a, b, glass, Wall::Offices, Wall::Offices);
                site.crowned(a, b, stone, 0.2);
                site.corner_piers(a, b, 1.0, stone);
                site.plant(a, b, stone, n);
            }
            let shaft = high + 4.0;
            site.shell(
                Vec3::new(split - 1.8, low, -deep * 0.8),
                Vec3::new(split + 1.8, shaft, -deep * 0.2),
                stone,
                Wall::Plain,
                Wall::Plain,
            );
            let (c, d) = (split - 1.8, split + 1.8);
            let roof = [(c, -0.8), (d, -0.8), (d, -0.2), (c, -0.2)];
            let roof = roof.map(|(x, z)| Vec3::new(x, shaft, z * deep));
            site.quad(roof, Vec3::Y, stone);
        }
        Tall::Braced => {
            let top = 0.62 + 0.14 * r(6);
            let stages = ((high - low) / (wide * 1.05)).round().max(2.0) as u32;
            let middle = Vec3::new(0.0, 0.0, -deep / 2.0);
            let ring = |t: f32, grown: f32| -> [Vec3; 4] {
                let share = 1.0f32.lerp(top, t);
                let out = Vec2::new(half, deep / 2.0) * share + grown;
                let up = Vec3::Y * low.lerp(high, t);
                [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
                    .map(|(x, z)| middle + up + Vec3::new(x * out.x, 0.0, z * out.y))
            };
            for stage in 0..stages {
                let at = |s: u32| s as f32 / stages as f32;
                let (from, to) = (ring(at(stage), 0.0), ring(at(stage + 1), 0.0));
                let (c, d) = (ring(at(stage), 0.3), ring(at(stage + 1), 0.3));
                for k in 0..4 {
                    let l = (k + 1) % 4;
                    let side = [from[k], from[l], to[l], to[k]];
                    site.face(side, glass, Wall::Offices);
                    site.beam(c[k], d[l], 0.8, 0.8, stone);
                    site.beam(c[l], d[k], 0.8, 0.8, stone);
                    site.beam(c[k], c[l], 0.8, 0.9, stone);
                    site.beam(c[k], d[k], 1.2, 1.2, stone);
                }
            }
            let up = ring(1.0, 0.0);
            site.quad(up, Vec3::Y, stone);
            for x in [-0.3, 0.3] {
                let mast = Vec3::new(x * half, high, -deep / 2.0);
                site.round(mast, (0.8, 0.15), high * 0.17, 6, STEEL);
            }
            let out = Vec3::new(half * 0.4, 0.0, deep * 0.2);
            let at = middle.with_y(high);
            site.plain(at - out, at + out + Vec3::Y * 4.0, stone);
        }
        Tall::Gabled => {
            site.shell(a, b, stone, Wall::Deco, Wall::Deco);
            site.corner_piers(a, b, 1.6, stone);
            // The strip of glass up the front and the back, let into a frame.
            for (z, facing) in [(0.0, Vec3::Z), (-deep, Vec3::NEG_Z)] {
                let strip = half * 0.36;
                let on = |x: f32, y: f32| Vec3::new(x, y, z) + facing * 0.35;
                let pane = [
                    on(-strip, low),
                    on(strip, low),
                    on(strip, high - 5.0),
                    on(-strip, high - 5.0),
                ];
                site.face(pane, glass, Wall::Offices);
                for x in [-strip, strip] {
                    let from = Vec3::new(x - 0.35, low, z - 0.6);
                    site.plain(from, Vec3::new(x + 0.35, high - 5.0, z + 0.6), stone);
                }
            }
            let cap = pick(&[STONES[1], TILES, Color::srgb(0.36, 0.47, 0.44)], r(6));
            site.belt(a, b, high - 1.0, 1.4, stone);
            site.gable(a, b, wide * 0.42, cap, stone);
            for z in [-deep, 0.0] {
                let rose = Vec3::new(0.0, high + wide * 0.13, z);
                let facing = if z < 0.0 { Vec3::NEG_Z } else { Vec3::Z };
                site.window(rose, Vec2::splat(wide * 0.17), facing);
            }
        }
        Tall::Bays => {
            let brick = pick(&BRICK, r(4)).mix(&stone, 0.35 * r(6));
            site.shell(a, b, brick, Wall::BrickFlats, Wall::BrickFlats);
            let count = (wide / 7.5).round().max(1.0) as u32;
            for k in 0..count {
                let x = -half + wide * (k as f32 + 0.5) / count as f32;
                for (z, facing) in [(0.0, 1.0), (-deep, -1.0)] {
                    let ring = [(-1.9, 0.0), (-1.1, 1.0), (1.1, 1.0), (1.9, 0.0)]
                        .map(|(out, ahead)| Vec2::new(x + out * facing, z + ahead * facing));
                    for side in ring.windows(2) {
                        let on = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
                        let [c, d] = [side[0], side[1]];
                        let (from, to) = (low + 3.0, high - 1.5);
                        let pane = [on(c, from), on(d, from), on(d, to), on(c, to)];
                        site.face(pane, stone, Wall::Offices);
                    }
                }
            }
            for up in [0.4, 0.8] {
                site.belt(a, b, low + (high - low) * up, 0.6, stone);
            }
            site.crowned(a, b, stone, 0.9);
            // A house on the roof, set back, with its terrace.
            let (c, d) = (
                a.lerp(b, 0.18).with_y(high),
                a.lerp(b, 0.82).with_y(high + 6.4),
            );
            site.shell(c, d, brick, Wall::BrickFlats, Wall::BrickFlats);
            site.crowned(c, d, stone, 0.6);
            site.plant(c, d, stone, n);
        }
    }
}

/// How high the hall at the foot of an office building is (m).
const HALL: f32 = 6.2;

/// The plan of a box from `low` to `high` with its corners `cut` off, grown
/// by `grown`; round it from its front's left.
fn corners_cut(low: Vec3, high: Vec3, cut: f32, grown: f32) -> Vec<Vec2> {
    let (a, b) = (low.xz() - grown, high.xz() + grown);
    vec![
        Vec2::new(a.x + cut, b.y),
        Vec2::new(b.x - cut, b.y),
        Vec2::new(b.x, b.y - cut),
        Vec2::new(b.x, a.y + cut),
        Vec2::new(b.x - cut, a.y),
        Vec2::new(a.x + cut, a.y),
        Vec2::new(a.x, a.y + cut),
        Vec2::new(a.x, b.y - cut),
    ]
}

/// The foot of an office building: its hall behind columns on its four
/// sides, a step round it, and a canopy over its door.
fn foot_of_columns(site: &mut Site, (wide, deep): (f32, f32), foot: f32, stone: Color, n: u32) {
    let half = wide / 2.0;
    site.plain(
        Vec3::new(-half + 0.5, foot, -deep + 0.5),
        Vec3::new(half - 0.5, HALL, -0.5),
        stone.mix(&Color::BLACK, 0.35),
    );
    site.plain(
        Vec3::new(-half - 0.3, foot, -deep - 0.3),
        Vec3::new(half + 0.3, 0.35, 0.3),
        stone,
    );
    for (long, front, turn) in [
        (half, 0.0, 0.0),
        (deep / 2.0, half - deep / 2.0, 1.0),
        (half, 0.0, 2.0),
        (deep / 2.0, half - deep / 2.0, 3.0),
    ] {
        let turned = Transform::from_xyz(0.0, 0.0, -deep / 2.0)
            * Transform::from_rotation(Quat::from_rotation_y(turn * PI / 2.0))
            * Transform::from_xyz(0.0, 0.0, deep / 2.0 + front);
        let at = site.at * turned;
        let mut side = Site {
            city: site.city,
            at,
        };
        let count = (2.0 * long / 4.6).round().max(2.0) as u32;
        let step = 2.0 * long / count as f32;
        for k in 0..=count {
            let x = (long - 0.45) * (2.0 * k as f32 / count as f32 - 1.0);
            side.plain(
                Vec3::new(x - 0.45, 0.3, -0.6),
                Vec3::new(x + 0.45, HALL - 0.6, 0.12),
                stone,
            );
        }
        for k in 0..count {
            let x = -long + (k as f32 + 0.5) * step;
            side.window(Vec3::new(x, 3.0, -0.5), Vec2::new(step - 1.2, 4.6), Vec3::Z);
        }
        let band = Vec3::new(0.0, HALL - 0.3, 0.0);
        side.ledge(band, 2.0 * long + 0.5, 0.7, 0.35, Vec3::Z, stone);
        if turn == 0.0 {
            let cloth = pick(&CLOTHS, random01(n.wrapping_mul(43) + 12));
            side.floating(Vec3::new(-2.4, 3.7, 0.0), Vec3::new(2.4, 3.95, 2.6), cloth);
        }
    }
}

/// What tall buildings are made of.
impl Site<'_> {
    /// A quad out of any plane, from its lower corners round it, facing out:
    /// whole windows across it and whole floors up it.
    fn face(&mut self, corners: [Vec3; 4], color: Color, wall: Wall) {
        let [a, b, c, d] = corners;
        let facing = (b - a).cross(d - a).normalize_or(Vec3::Z);
        let size = Vec2::new(a.distance(b), a.distance(d));
        let told = ((size / wall.tile() * 2.0).round() / 2.0).max(Vec2::splat(0.5));
        let at = self.at;
        let corners = [
            (at * a, Vec2::ZERO),
            (at * b, Vec2::new(told.x, 0.0)),
            (at * c, Vec2::new(told.x, -told.y)),
            (at * d, Vec2::new(0.0, -told.y)),
        ];
        let mesh = self.city.mesh(at.translation, wall);
        mesh.quad(corners, at.rotation * facing, color);
    }

    /// Walls up from `low` to `high` round a plan.
    fn walls(&mut self, plan: &[Vec2], low: f32, high: f32, color: Color, wall: Wall) {
        for k in 0..plan.len() {
            let (a, b) = (plan[k], plan[(k + 1) % plan.len()]);
            let on = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
            self.face(
                [on(a, low), on(b, low), on(b, high), on(a, high)],
                color,
                wall,
            );
        }
    }

    /// A band round a plan, `high` tall from `low` up, its top and its
    /// underside going in to what it goes round.
    fn hoop(&mut self, plan: &[Vec2], low: f32, high: f32, color: Color) {
        self.walls(plan, low, low + high, color, Wall::Plain);
        let middle = plan.iter().sum::<Vec2>() / plan.len() as f32;
        for k in 0..plan.len() {
            let (a, b) = (plan[k], plan[(k + 1) % plan.len()]);
            let within = |p: Vec2| p + (middle - p).normalize_or_zero() * 1.3;
            for (up, facing) in [(low, Vec3::NEG_Y), (low + high, Vec3::Y)] {
                let ring = [a, b, within(b), within(a)].map(|p| Vec3::new(p.x, up, p.y));
                self.quad(ring, facing, color);
            }
        }
    }

    /// A flat roof over a plan.
    fn lid(&mut self, plan: &[Vec2], up: f32, color: Color) {
        let middle = plan.iter().sum::<Vec2>() / plan.len() as f32;
        for k in 0..plan.len() {
            let (a, b) = (plan[k], plan[(k + 1) % plan.len()]);
            let [m, a, b] = [middle, a, b].map(|p| Vec3::new(p.x, up, p.y));
            self.quad([m, a, b, m], Vec3::Y, color);
        }
    }

    /// The top of a box: a cornice standing `out` of it, a parapet, and the
    /// roof within it.
    fn crowned(&mut self, low: Vec3, high: Vec3, stone: Color, out: f32) {
        let to = high.y;
        let around = Vec3::new(out, 0.0, out);
        self.belt(low, high, to - 0.35, 0.7, stone);
        let (a, b) = (
            low.with_y(to) - around * 0.2,
            high.with_y(to + 1.1) + around * 0.2,
        );
        self.shell(a, b, stone, Wall::Plain, Wall::Plain);
        self.roofed(a.xz(), b.xz(), to + 1.1, 1.0);
        if out > 0.2 {
            let under = stone.mix(&Color::BLACK, 0.12);
            self.floating(
                low.with_y(to - 0.9) - around,
                (high + around).with_y(to),
                under,
            );
        }
    }

    /// A band round a box, its middle at `up`.
    fn belt(&mut self, low: Vec3, high: Vec3, up: f32, tall: f32, color: Color) {
        let out = Vec3::new(0.22, 0.0, 0.22);
        let half = tall / 2.0;
        self.floating(
            low.with_y(up - half) - out,
            high.with_y(up + half) + out,
            color,
        );
    }

    /// Piers up the four corners of a box, `wide` across.
    fn corner_piers(&mut self, low: Vec3, high: Vec3, wide: f32, color: Color) {
        let out = Vec3::new(wide / 2.0, 0.0, wide / 2.0);
        for (x, z) in [
            (low.x, low.z),
            (low.x, high.z),
            (high.x, low.z),
            (high.x, high.z),
        ] {
            let at = Vec3::new(x, low.y, z);
            self.plain(at - out, (at + out).with_y(high.y + 1.6), color);
        }
    }

    /// Piers up the four sides of a box, some `every` metres, going on
    /// `over` its top.
    fn piers(&mut self, low: Vec3, high: Vec3, every: f32, over: f32, color: Color) {
        let mut side = |from: Vec3, along: Vec3, long: f32, facing: Vec3| {
            let count = (long / every).round().max(1.0) as u32;
            for k in 0..=count {
                let at = from + along * long * k as f32 / count as f32;
                let across = along * 0.32;
                let tall = Vec3::Y * (high.y - low.y + over);
                let ahead = facing * 0.45;
                let (a, b) = (at - across, at + across);
                self.quad(
                    [a + ahead, b + ahead, b + ahead + tall, a + ahead + tall],
                    facing,
                    color,
                );
                for (edge, way) in [(a, -along), (b, along)] {
                    let back = edge - facing * 0.3;
                    let ring = [back, edge + ahead, edge + ahead + tall, back + tall];
                    self.quad(ring, way, color);
                }
                let top = [a + ahead, b + ahead, b - facing * 0.3, a - facing * 0.3];
                self.quad(top.map(|p| p + tall), Vec3::Y, color);
            }
        };
        let (wide, deep) = (high.x - low.x, high.z - low.z);
        let front = Vec3::new(low.x, low.y, high.z);
        side(front, Vec3::X, wide, Vec3::Z);
        side(low, Vec3::X, wide, Vec3::NEG_Z);
        side(low, Vec3::Z, deep, Vec3::NEG_X);
        side(Vec3::new(high.x, low.y, low.z), Vec3::Z, deep, Vec3::X);
    }

    /// What stands on a flat roof: the lifts' house, its cooling towers, and
    /// a mast on some.
    fn plant(&mut self, low: Vec3, high: Vec3, stone: Color, n: u32) {
        let r = |k: u32| random01(n.wrapping_mul(83) + k);
        let up = high.y + 0.1;
        let on = |x: f32, z: f32| Vec3::new(low.x.lerp(high.x, x), up, low.z.lerp(high.z, z));
        let (a, b) = (on(0.2 + 0.1 * r(1), 0.25), on(0.62, 0.7));
        self.plain(
            a,
            b + Vec3::Y * (2.8 + 1.8 * r(2)),
            stone.mix(&Color::BLACK, 0.12),
        );
        for k in 0..3 {
            let at = on(0.78, 0.28 + 0.2 * k as f32);
            self.round(at, (0.95, 0.95), 1.9, 8, STEEL);
        }
        if r(3) < 0.35 {
            let mast = on(0.4, 0.5) + Vec3::Y * 3.0;
            self.round(mast, (0.3, 0.06), 9.0 + 8.0 * r(4), 5, STEEL);
        }
    }
}

/// The houses of a block seen from afar, side by side, no two alike: some
/// with bays, some with a gable, some of brick; a cornice on those with
/// flat roofs.
pub(super) fn homes(site: &mut Site, size: Vec2, tall: f32, foot: f32, n: u32) {
    let r = |k: u32| random01(n.wrapping_mul(61) + k);
    let homes = 2 + (r(1) * 2.0) as u32;
    let wide = size.x / homes as f32;
    for home in 0..homes {
        let own = |k: u32| r(20 + 40 * home + k);
        let brick = own(1) < 0.25;
        let (paint, wall) = if brick {
            (pick(&BRICK, own(2)), Wall::BrickFlats)
        } else if own(0) < 0.62 {
            (pick(&PAINTS, own(2)), Wall::Flats)
        } else {
            (pick(&WALLS, own(2)), Wall::Flats)
        };
        // Whole floors of it.
        let storeys = ((tall * (0.75 + 0.5 * own(3)) - 3.4) / STOREY)
            .round()
            .max(1.0);
        let high = 3.4 + STOREY * storeys;
        let x = -size.x / 2.0 + wide * home as f32;
        let front = -1.6 * own(4) - 1.0;
        let back = -size.y + 1.0 + 1.6 * own(5);
        let (low, top) = (Vec3::new(x, 3.4, back), Vec3::new(x + wide, high, front));
        site.shell(low, top, paint, wall, wall);
        let base = paint.mix(&Color::srgb(0.42, 0.4, 0.38), 0.45);
        site.plain(low.with_y(foot), top.with_y(3.4), base);
        let middle = x + wide / 2.0;
        let gabled = !brick && own(6) < 0.4;
        if gabled {
            site.gable(low, top, wide * 0.34, pick(&ROOFS, own(7)), paint);
        } else {
            let gravel = Color::srgb(0.52, 0.5, 0.47);
            site.quad(
                [
                    Vec3::new(x, high, back),
                    Vec3::new(x + wide, high, back),
                    Vec3::new(x + wide, high, front),
                    Vec3::new(x, high, front),
                ],
                Vec3::Y,
                gravel,
            );
            let stairs = Vec3::new(
                middle + wide * 0.2 * (own(8) - 0.5),
                high,
                (front + back) / 2.0,
            );
            let out = Vec3::new(1.2, 0.0, 1.6);
            site.plain(stairs - out, stairs + out + Vec3::Y * 2.0, gravel);
        }
        let trim = if brick { base } else { TRIM };
        for (z, facing) in [(front, Vec3::Z), (back, Vec3::NEG_Z)] {
            if !gabled {
                let at = Vec3::new(middle, high + 0.1, z);
                site.ledge(at, wide + 0.1, 0.9, 0.55, facing, trim);
            }
            let band = Vec3::new(middle, 3.35, z);
            site.ledge(band, wide, 0.26, 0.2, facing, trim);
            // A garage or a shop's window, and its door.
            let side = if own(9) < 0.5 { -1.0 } else { 1.0 };
            let at = Vec3::new(middle + side * wide * 0.16, 1.4, z);
            site.window(at, Vec2::new(wide * 0.4, 2.2), facing);
            let at = Vec3::new(middle - side * wide * 0.3, 1.3, z);
            site.window(at, Vec2::new(1.0, 2.2), facing);
        }
        // Its bay, or two, up its front.
        if !brick && own(10) < 0.7 {
            let bays = if wide > 9.0 { 2 } else { 1 };
            let light = paint.mix(&Color::WHITE, 0.15);
            for k in 0..bays {
                let x = x + wide * (k as f32 + 0.5) / bays as f32;
                far_bay(site, x, front, high - 0.2, light);
            }
        }
    }
}

/// A bay seen from afar: its three sides, and a dark pane to each floor on
/// its front.
fn far_bay(site: &mut Site, x: f32, front: f32, high: f32, paint: Color) {
    const LOW: f32 = 3.6;
    let plan = [(-1.6, 0.0), (-0.95, 0.95), (0.95, 0.95), (1.6, 0.0)];
    let on = |k: usize, y: f32| Vec3::new(x + plan[k].0, y, front + plan[k].1);
    for k in 0..3 {
        let (a, b) = (on(k, LOW), on(k + 1, LOW));
        let facing = (b - a).normalize().cross(Vec3::Y);
        site.quad([a, b, on(k + 1, high), on(k, high)], facing, paint);
    }
    site.quad(
        [on(0, high), on(1, high), on(2, high), on(3, high)],
        Vec3::Y,
        TRIM,
    );
    let storeys = ((high + 0.2 - LOW) / STOREY).round() as u32;
    for storey in 0..storeys {
        let up = 3.4 + STOREY * (storey as f32 + 0.54);
        site.window(Vec3::new(x, up, front + 0.95), Vec2::new(1.4, 1.8), Vec3::Z);
    }
}

/// What gables are roofed with.
const ROOFS: [Color; 4] = [
    TILES,
    Color::srgb(0.35, 0.33, 0.32),
    Color::srgb(0.42, 0.3, 0.24),
    Color::srgb(0.3, 0.35, 0.36),
];

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    /// Every corner of what `build` builds.
    fn corners(build: impl Fn(&mut Site)) -> Vec<Vec3> {
        let mut city = City::default();
        build(&mut city.site(Transform::IDENTITY));
        let meshes = city.squares.into_values().map(MeshBuilder::build);
        meshes
            .flat_map(|mesh| match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(points)) => points.clone(),
                _ => panic!("the mesh has positions"),
            })
            .map(Vec3::from)
            .collect()
    }

    #[test]
    fn an_office_building_keeps_to_its_plot_whatever_it_is_like() {
        let (wide, deep) = (26.0, 24.0);
        for high in [20.0, 48.0, 110.0] {
            let mut shapes = Vec::new();
            for n in 0..60 {
                let built = corners(|site| office(site, wide, deep, -3.0, high, n));
                assert!(built.len() < 9_000, "{} corners", built.len());
                let top = built.iter().map(|p| p.y).fold(f32::MIN, f32::max);
                assert!((high..1.25 * high + 26.0).contains(&top), "{top} of {high}");
                for p in &built {
                    assert!(p.is_finite() && p.y > -3.1, "{p}");
                    let across = p.x.abs() < wide / 2.0 + 1.7;
                    assert!(across && p.z < 2.7 && p.z > -deep - 1.7, "{p} out of it");
                }
                shapes.push(built.len());
            }
            shapes.sort_unstable();
            shapes.dedup();
            assert!(high < 34.0 || shapes.len() >= 8, "{shapes:?} at {high} m");
        }
    }

    #[test]
    fn flats_and_homes_stand_on_their_plots() {
        for n in 0..60 {
            let built = corners(|site| flats(site, 16.0, -2.0, n));
            assert!(built.len() < 7_000, "{} corners", built.len());
            for p in built {
                assert!(p.x.abs() < 8.6 && p.z < 2.9 && p.z > -14.1, "{p}");
            }
            let built = corners(|site| homes(site, Vec2::new(26.0, 20.0), 14.0, -2.0, n));
            assert!(built.len() < 1_500, "{} corners", built.len());
            for p in built {
                assert!(p.x.abs() < 13.2 && p.z < 0.7 && p.z > -20.1, "{p}");
            }
        }
    }
}
