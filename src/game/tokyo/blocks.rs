//! What Tokio de Noche's streets are lined with: towers of glass, flats with
//! their shops below, the old quarter's wooden houses and the docks' sheds,
//! each made about the middle of its foot, its front to +Z.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

use super::forms::{Facing, Form, Homes, capsules, tower};
use super::kit::*;
use super::quarters::screened;

/// How far under its foot a building's walls go down (m).
const DOWN: f32 = 3.0;
/// How high a shop is (m).
pub const SHOPS: f32 = 3.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// A tower of offices, all of it glass.
    Office,
    /// Flats, or a few floors of them over a shop.
    Flats,
    /// A wooden house of the old quarter's.
    House,
    /// A warehouse by the docks.
    Shed,
}

/// A building: how wide its front is, how deep it goes and how high it is.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub style: Style,
    pub size: Vec3,
    /// Whether its front is on a street, with shops and signs on it.
    pub on_street: bool,
    /// Whether it is seen from close by, and so has all its details.
    pub close: bool,
    pub seed: u32,
}

/// Four walls from `low` to `high`, and a roof on them.
pub fn walls(mesh: &mut MeshBuilder, low: Vec3, high: Vec3, wall: Color, roof: Color) {
    walls_of(mesh, low, high, (wall, 0.0), roof);
}

/// The same, their coordinates along them from `start` on, for those that are
/// told apart by it (see [`Facing`]).
pub fn walls_of(
    mesh: &mut MeshBuilder,
    low: Vec3,
    high: Vec3,
    (wall, start): (Color, f32),
    roof: Color,
) {
    let (a, b) = (low, high);
    let tall = b.y - a.y;
    for (from, to, out) in [
        (Vec2::new(a.x, b.z), Vec2::new(b.x, b.z), Vec3::Z),
        (Vec2::new(b.x, b.z), Vec2::new(b.x, a.z), Vec3::X),
        (Vec2::new(b.x, a.z), Vec2::new(a.x, a.z), Vec3::NEG_Z),
        (Vec2::new(a.x, a.z), Vec2::new(a.x, b.z), Vec3::NEG_X),
    ] {
        let long = from.distance(to);
        let on = |p: Vec2, u: f32, v: f32| (Vec3::new(p.x, a.y + v, p.y), Vec2::new(start + u, v));
        mesh.quad(
            [
                on(from, 0.0, 0.0),
                on(to, long, 0.0),
                on(to, long, tall),
                on(from, 0.0, tall),
            ],
            out,
            wall,
        );
    }
    let top = |x: f32, z: f32| (Vec3::new(x, b.y, z), Vec2::new(x, z));
    let corners = [top(a.x, a.z), top(b.x, a.z), top(b.x, b.z), top(a.x, b.z)];
    mesh.quad(corners, Vec3::Y, roof);
}

/// What flats are faced with.
const FLATS_OF: [(f32, f32, f32); 11] = [
    (0.52, 0.48, 0.42),
    (0.44, 0.34, 0.28),
    (0.5, 0.52, 0.53),
    (0.36, 0.3, 0.27),
    (0.6, 0.57, 0.5),
    (0.33, 0.36, 0.38),
    (0.46, 0.2, 0.13),
    (0.7, 0.69, 0.66),
    (0.22, 0.2, 0.19),
    (0.56, 0.46, 0.28),
    (0.3, 0.38, 0.36),
];

fn pick<T: Copy>(from: &[T], random: f32) -> T {
    from[((random * from.len() as f32) as usize).min(from.len() - 1)]
}

impl Block {
    fn random(&self, n: u32) -> f32 {
        random01(self.seed.wrapping_mul(53).wrapping_add(n + 1700))
    }

    /// The light its front throws on the pavement, if it has shops or a
    /// lantern.
    pub fn thrown(&self) -> Option<Vec3> {
        let (r, g, b) = match self.style {
            Style::Office | Style::Flats => pick(&NEON, self.random(30)),
            Style::House => (1.0, 0.5, 0.2),
            Style::Shed => return None,
        };
        let light = (Vec3::new(r, g, b) + Vec3::new(1.0, 0.86, 0.62)) * 0.07;
        self.on_street.then_some(light)
    }

    pub fn built(&self) -> MeshBuilder {
        let mut mesh = MeshBuilder::default();
        match self.style {
            Style::Office => self.office(&mut mesh),
            Style::Flats => self.flats(&mut mesh),
            Style::House => self.house(&mut mesh),
            Style::Shed => self.shed(&mut mesh),
        }
        mesh
    }

    /// Down into the ground, for a foot of it not to show on a slope.
    fn foot(&self, mesh: &mut MeshBuilder, half: Vec2) {
        let (low, high) = (half.extend(DOWN), half.extend(0.0));
        walls(
            mesh,
            Vec3::new(-low.x, -DOWN, -low.y),
            Vec3::new(high.x, 0.02, high.y),
            CONCRETE,
            CONCRETE,
        );
    }

    fn office(&self, mesh: &mut MeshBuilder) {
        let Vec3 {
            x: wide,
            y: tall,
            z: deep,
        } = self.size;
        let half = Vec2::new(wide, deep) / 2.0;
        self.foot(mesh, half);
        let mut low = 0.0;
        if self.on_street {
            self.shops(mesh, half, wide);
            low = SHOPS;
        }
        let high = low + ((tall - low) / 3.6).round().max(1.0) * 3.6;
        let form = Form::of(tall, self.random(80));
        // (No net of light on a low one, nor on many.)
        let facings = &Facing::ALL[..if tall > 45.0 { 6 } else { 4 }];
        let facing = pick(facings, self.random(81));
        let (r, g, b) = pick(facing.colors(), self.random(0));
        let color = of(r, g, b, OFFICE);
        let random = |n: u32| self.random(400 + n);
        let ends = (low, high);
        let (middle, out, up) = tower(mesh, form, half, ends, (color, facing), random);
        if self.close && form == Form::Steps && self.random(1) < 0.34 {
            self.dressed(mesh, out, low, high);
        }
        let mut top = MeshBuilder::default();
        self.crown(&mut top, out, up);
        mesh.join(top, Transform::from_xyz(middle.x, 0.0, middle.y));
        // Moving pictures over the shops, on some of those by the avenue.
        if self.on_street && self.close && self.random(13) < 0.62 {
            let size = Vec2::new(wide * 0.8, (0.3 * tall).min(12.0));
            let at = Transform::from_xyz(0.0, SHOPS + 3.0 + 0.5 * size.y, half.y + 0.5);
            screened(mesh, at, size, self.seed);
        }
    }

    /// What a tower has on its roof, `up` metres high and `out` each way: its
    /// tanks and a mast, a pad for a helicopter, a great sign, its frame gone
    /// on over it and lit, or a strip of light round it.
    fn crown(&self, mesh: &mut MeshBuilder, out: Vec2, up: f32) {
        let kind = self.random(82);
        let (r, g, b) = pick(&NEON, self.random(12));
        if up > 45.0 && kind < 0.2 && out.min_element() > 5.0 {
            // The pad, its ring and its lights.
            let pad = [(5.4, 1.6), (6.0, 2.2), (6.0, 2.5), (0.0, 2.5)];
            let at = Transform::from_xyz(0.0, up, 0.0);
            drum(mesh, at, &pad, 12, |_| ROOF);
            for k in 0..8 {
                let on = Vec2::from_angle(TAU * k as f32 / 8.0) * 5.6;
                let on = Vec3::new(on.x, up + 2.6, on.y);
                boxed(mesh, on - 0.18, on + 0.18, of(0.3, 1.0, 0.45, LIGHT));
            }
            let mark = of(0.85, 0.85, 0.83, LIT_UP);
            for (x, size) in [
                (-1.5, Vec3::new(0.6, 0.06, 4.6)),
                (1.5, Vec3::new(0.6, 0.06, 4.6)),
                (0.0, Vec3::new(3.0, 0.06, 0.6)),
            ] {
                slab(mesh, Transform::from_xyz(x, up + 2.54, 0.0), size, mark);
            }
        } else if up > 30.0 && kind < 0.42 {
            // Its name, on a frame over its front, lit.
            self.roof(mesh, out, up);
            let wide = (1.7 * out.x).min(18.0);
            let at = Transform::from_xyz(0.0, up + 1.4 + wide / 8.0, out.y - 0.5);
            let said = Said::Lying((self.random(83) * 13.99) as u32);
            sign_box(mesh, at, Vec2::new(wide, wide / 4.0), said, (r, g, b));
            for x in [-0.4, 0.0, 0.4] {
                let foot = Vec3::new(x * wide, up, out.y - 0.8);
                bar(mesh, foot, foot + Vec3::Y * 1.6, 0.3, STEEL);
            }
        } else if up > 45.0 && kind < 0.62 {
            // Its frame, floors high, and the light within it.
            let tall = 5.0 + 6.0 * self.random(84);
            let inner = 0.62 * out;
            let glow = of(0.35 * r + 0.12, 0.35 * g + 0.12, 0.35 * b + 0.12, LIGHT);
            walls(
                mesh,
                Vec3::new(-inner.x, up, -inner.y),
                Vec3::new(inner.x, up + 0.7 * tall, inner.y),
                glow,
                ROOF,
            );
            let edge = of(0.4, 0.41, 0.44, PAINTED);
            for (long, turn) in [(out.x, 0.0), (out.y, 1.0), (out.x, 2.0), (out.y, 3.0)] {
                let front = if turn % 2.0 == 0.0 { out.y } else { out.x };
                let turned = Quat::from_rotation_y(turn * FRAC_PI_2);
                let every = if self.close { 3.2 } else { 7.0 };
                let count = (2.0 * long / every).round().max(2.0) as u32;
                for k in 0..count {
                    let x = long * (2.0 * k as f32 / count as f32 - 1.0);
                    let on = |y: f32| turned * Vec3::new(x, y, front - 0.3);
                    bar(mesh, on(up), on(up + tall), 0.4, edge);
                }
                let on = |x: f32| turned * Vec3::new(x, up + tall, front - 0.3);
                bar(mesh, on(-long), on(long), 0.5, edge);
            }
        } else {
            self.roof(mesh, out, up);
            // A strip of light round its top, on some.
            if up > 45.0 && kind < 0.8 {
                let color = of(0.5 * r + 0.3, 0.5 * g + 0.3, 0.5 * b + 0.3, LIGHT);
                let rim = Vec3::new(2.0 * out.x + 0.24, 0.45, 2.0 * out.y + 0.24);
                slab(mesh, Transform::from_xyz(0.0, up + 0.3, 0.0), rim, color);
            }
        }
    }

    /// The fins, or the ledges, of an office tower's stage, `out` metres each
    /// way, from `low` to `high`; and its parapet.
    fn dressed(&self, mesh: &mut MeshBuilder, out: Vec2, low: f32, high: f32) {
        let shade = 0.24 + 0.2 * self.random(85);
        let edge = of(shade, shade, 1.04 * shade, PAINTED);
        if self.random(14) < 0.6 {
            // Every few panes, on the three sides seen from the road.
            let every = [3.0, 4.5, 6.0][(self.random(15) * 2.99) as usize];
            for (long, turn) in [(out.x, 0.0), (out.y, FRAC_PI_2), (out.y, -FRAC_PI_2)] {
                let front = if turn == 0.0 { out.y } else { out.x };
                let count = (2.0 * long / every).round().max(1.0) as u32;
                for k in 0..=count {
                    let x = long * (2.0 * k as f32 / count as f32 - 1.0);
                    let on = |y: f32| Quat::from_rotation_y(turn) * Vec3::new(x, y, front + 0.12);
                    bar(mesh, on(low), on(high + 0.9), 0.34, edge);
                }
            }
        } else {
            let mut up = low + 3.6;
            while up < high + 0.1 {
                let size = Vec3::new(2.0 * out.x + 0.7, 0.22, 2.0 * out.y + 0.7);
                slab(mesh, Transform::from_xyz(0.0, up, 0.0), size, edge);
                up += 7.2;
            }
        }
        self.parapet(mesh, out, high, edge);
    }

    /// A low wall round a roof.
    fn parapet(&self, mesh: &mut MeshBuilder, out: Vec2, up: f32, color: Color) {
        let corner = |x: f32, z: f32| Vec3::new(x * out.x, up + 0.45, z * out.y);
        for (a, b) in [
            ((-1.0, 1.0), (1.0, 1.0)),
            ((1.0, 1.0), (1.0, -1.0)),
            ((1.0, -1.0), (-1.0, -1.0)),
            ((-1.0, -1.0), (-1.0, 1.0)),
        ] {
            mesh.beam(corner(a.0, a.1), corner(b.0, b.1), 0.3, 0.9, color);
        }
    }

    /// The balconies of flats: a ledge and its wall to each floor, what
    /// stands on them, and the stairs down one side.
    fn balconies(&self, mesh: &mut MeshBuilder, half: Vec2, low: f32, high: f32, wall: Color) {
        let floors = ((high - low) / 2.9).round() as u32;
        let wide = 2.0 * half.x;
        let kind = self.random(70);
        for floor in 0..floors {
            let up = low + 2.9 * floor as f32;
            let ledge = Transform::from_xyz(0.0, up - 0.06, half.y + 0.55);
            slab(mesh, ledge, Vec3::new(wide, 0.2, 1.1), CONCRETE);
            // A wall, or bars.
            if kind < 0.6 {
                let rail = Transform::from_xyz(0.0, up + 0.5, half.y + 1.06);
                slab(mesh, rail, Vec3::new(wide, 0.95, 0.1), wall);
            } else {
                for y in [0.35, 0.68, 1.02] {
                    let rail = Transform::from_xyz(0.0, up + y, half.y + 1.06);
                    slab(mesh, rail, Vec3::new(wide, 0.07, 0.07), STEEL);
                }
            }
            // The walls between one home's and the next's, and their fans.
            let homes = (wide / 6.6).round().max(1.0) as u32;
            for home in 0..homes {
                let x = wide * (home as f32 / homes as f32) - half.x;
                if home > 0 {
                    let part = Transform::from_xyz(x, up + 1.0, half.y + 0.55);
                    slab(mesh, part, Vec3::new(0.09, 2.0, 1.0), wall);
                }
                if self.random(71 + 7 * floor + home) < 0.55 {
                    fan(mesh, Transform::from_xyz(x + 0.75, up + 0.32, half.y + 0.6));
                }
            }
        }
        // Its pipes, down its front.
        for side in [-1.0, 1.0] {
            let on = |y: f32| Vec3::new(side * (half.x - 0.25), y, half.y + 0.12);
            bar(mesh, on(low), on(high), 0.13, STEEL);
        }
        if self.random(72) < 0.5 {
            self.stairs(mesh, half, low, floors);
        }
        self.parapet(mesh, half, high, wall);
    }

    /// Steel stairs, floor to floor, down a side of it.
    fn stairs(&self, mesh: &mut MeshBuilder, half: Vec2, low: f32, floors: u32) {
        let side = if self.random(73) < 0.5 { -1.0 } else { 1.0 };
        let x = side * (half.x + 0.55);
        let (near, far) = (half.y - 1.2, half.y - 5.2);
        for floor in 0..floors {
            let up = low + 2.9 * floor as f32;
            let (a, b) = if floor % 2 == 0 {
                (near, far)
            } else {
                (far, near)
            };
            let (from, to) = (Vec3::new(x, up, a), Vec3::new(x, up + 2.9, b));
            mesh.beam(from, to, 0.95, 0.16, STEEL);
            let out = Vec3::new(side * 0.5, 0.95, 0.0);
            bar(mesh, from + out, to + out, 0.07, STEEL);
            let landing = Transform::from_xyz(x, up + 2.86, b);
            slab(mesh, landing, Vec3::new(1.1, 0.1, 1.3), STEEL);
        }
        for z in [near + 0.6, far - 0.6] {
            let post = Vec3::new(x + side * 0.5, 0.0, z);
            bar(
                mesh,
                post,
                post.with_y(low + 2.9 * floors as f32),
                0.12,
                STEEL,
            );
        }
    }

    /// What a street of shops has before them: an awning over some, a mat of
    /// light under it, boxes and bottles by their doors, a lit board on the
    /// pavement.
    fn before_shops(&self, mesh: &mut MeshBuilder, half: Vec2, count: u32, each: f32) {
        for k in 0..count {
            let random = |n: u32| self.random(140 + 11 * k + n);
            let x = (k as f32 + 0.5) * each - half.x;
            // The posts between one shop and the next.
            let post = Transform::from_xyz(x - 0.5 * each, 0.5 * SHOPS, half.y + 0.1);
            slab(mesh, post, Vec3::new(0.4, SHOPS, 0.3), CONCRETE);
            if random(0) < 0.55 {
                let cloth = [
                    (0.5, 0.1, 0.08),
                    (0.1, 0.28, 0.2),
                    (0.13, 0.17, 0.36),
                    (0.56, 0.44, 0.2),
                ];
                let (r, g, b) = pick(&cloth, random(1));
                let stripes = (each / 0.62) as u32;
                for stripe in 0..stripes {
                    let at = x + ((stripe as f32 + 0.5) / stripes as f32 - 0.5) * 0.9 * each;
                    let (top, low) = (
                        Vec3::new(at, 3.12, half.y + 0.1),
                        Vec3::new(at, 2.62, half.y + 1.5),
                    );
                    let color = if stripe % 2 == 0 {
                        of(r, g, b, LIT_UP)
                    } else {
                        of(0.62, 0.6, 0.55, LIT_UP)
                    };
                    mesh.beam(top, low, 0.9 * each / stripes as f32, 0.05, color);
                }
            }
            if random(2) < 0.5 {
                // A lit board by the door.
                let at = Transform::from_xyz(x + 0.3 * each, 0.62, half.y + 1.7)
                    .with_rotation(Quat::from_rotation_y(0.9 * (random(3) - 0.5)));
                let said = Said::Upright((random(4) * 15.99) as u32);
                slab(mesh, at, Vec3::new(0.62, 1.24, 0.3), DARK);
                let face = at * Transform::from_xyz(0.0, 0.0, 0.16);
                let size = Vec2::new(0.29, 1.16);
                sign(mesh, face, size, said, pick(&NEON, random(5)));
            }
            for thing in 0..(random(6) * 3.99) as u32 {
                let size = 0.38 + 0.2 * self.random(170 + 5 * k + thing);
                let at = Vec3::new(
                    x - 0.36 * each + 0.62 * thing as f32,
                    0.5 * size,
                    half.y + 0.7,
                );
                let color = pick(
                    &[(0.36, 0.25, 0.14), (0.14, 0.2, 0.34), (0.3, 0.3, 0.3)],
                    self.random(180 + 5 * k + thing),
                );
                let (r, g, b) = color;
                let at = Transform::from_translation(at);
                slab(mesh, at, Vec3::splat(size), of(r, g, b, LIT_UP));
            }
        }
    }

    /// What is on a roof `up` metres high: a tank and its fans' boxes, and,
    /// on the tall ones, a red light at each of two corners.
    fn roof(&self, mesh: &mut MeshBuilder, half: Vec2, up: f32) {
        let room = half * 0.45;
        let at = |n: u32| (self.random(n) - 0.5) * 2.0;
        let box_at = Vec3::new(room.x * at(20), up + 1.3, room.y * at(21));
        let size = Vec3::new(half.x * 0.6, 2.6, half.y * 0.5);
        slab(mesh, Transform::from_translation(box_at), size, CONCRETE);
        if up < 45.0 {
            // Its water, in a drum on legs.
            let tank = Transform::from_xyz(-box_at.x, up, -box_at.z);
            let shape = [(0.0, 1.0), (1.2, 1.0), (1.2, 3.0), (0.0, 3.6)];
            drum(mesh, tank, &shape, 8, |_| STEEL);
            return;
        }
        let mast = Vec3::new(box_at.x, up + 2.6, box_at.z);
        let top = mast + Vec3::Y * (6.0 + 8.0 * self.random(22));
        bar(mesh, mast, top, 0.3, STEEL);
        for light in [
            top,
            Vec3::new(half.x - 0.4, up + 0.5, half.y - 0.4),
            Vec3::new(0.4 - half.x, up + 0.5, 0.4 - half.y),
        ] {
            boxed(mesh, light - 0.4, light + 0.4, BEACON);
        }
    }

    /// The shops on its front, lit, a band of signs over them, and those
    /// that stand out over the street.
    fn shops(&self, mesh: &mut MeshBuilder, half: Vec2, wide: f32) {
        let (r, g, b) = pick(&NEON, self.random(30));
        let window = of(0.5 + 0.5 * r, 0.5 + 0.5 * g, 0.5 + 0.5 * b, SHOP);
        walls(
            mesh,
            Vec3::new(-half.x, 0.0, -half.y),
            Vec3::new(half.x, SHOPS, half.y),
            window,
            ROOF,
        );
        // Their signs, side by side, four times as long as high.
        let count = (wide / 6.5).round().max(1.0);
        let each = wide / count;
        for k in 0..count as u32 {
            if self.random(31 + k) < 0.2 {
                continue;
            }
            let x = (k as f32 + 0.5) * each - half.x;
            let size = Vec2::new(each * 0.9, (each * 0.9 / 4.0).min(1.5));
            let at = Transform::from_xyz(x, SHOPS + 0.35, half.y + 0.3);
            let said = Said::Lying((self.random(37 + k) * 13.99) as u32);
            slab(mesh, at, size.extend(0.3), DARK);
            let face = at * Transform::from_xyz(0.0, 0.0, 0.17);
            sign(mesh, face, size, said, pick(&NEON, self.random(43 + k)));
        }
        if self.close {
            self.before_shops(mesh, half, count as u32, each);
        }
    }

    /// A sign to a floor, over one another in the middle of a narrow front,
    /// as where every floor is another place to eat.
    fn floor_signs(&self, mesh: &mut MeshBuilder, half: Vec2, up: f32) {
        let floors = (((up - SHOPS) / 2.9) as u32).min(7);
        for floor in 1..floors {
            if self.random(190 + floor) < 0.2 {
                continue;
            }
            let wide = (1.1 * half.x).min(6.4);
            let y = SHOPS + 2.9 * floor as f32 + 0.45;
            let at = Transform::from_xyz(0.0, y, half.y + 0.24);
            let size = Vec2::new(wide, (wide / 4.0).min(1.5));
            slab(mesh, at, size.extend(0.24), DARK);
            let face = at * Transform::from_xyz(0.0, 0.0, 0.14);
            let said = Said::Lying((self.random(200 + floor) * 13.99) as u32);
            sign(
                mesh,
                face,
                size,
                said,
                pick(&NEON, self.random(210 + floor)),
            );
        }
    }

    /// The upright signs that stand out of its front, one over another, up
    /// to `up`.
    fn upright_signs(&self, mesh: &mut MeshBuilder, half: Vec2, up: f32) {
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            let k = k as u32;
            if self.random(50 + k) < 0.3 {
                continue;
            }
            let high = (up - SHOPS - 2.0).min(6.0 + 5.0 * self.random(52 + k));
            if high < 3.0 {
                continue;
            }
            let size = Vec2::new(high / 4.0, high);
            let at = Transform::from_xyz(
                side * (half.x - 0.5),
                SHOPS + 1.6 + high / 2.0,
                half.y + 0.35 + size.x / 2.0,
            )
            .with_rotation(Quat::from_rotation_y(FRAC_PI_2));
            let said = Said::Upright((self.random(54 + k) * 15.99) as u32);
            sign_box(mesh, at, size, said, pick(&NEON, self.random(56 + k)));
        }
    }

    fn flats(&self, mesh: &mut MeshBuilder) {
        let half = self.size.xz() / 2.0;
        let (r, g, b) = pick(&FLATS_OF, self.random(0));
        self.foot(mesh, half);
        let from = if self.on_street { SHOPS } else { 0.0 };
        let up = from + ((self.size.y - from) / 2.9).round().max(1.0) * 2.9;
        let wall = of(r, g, b, FLATS);
        let plain = of(0.92 * r, 0.92 * g, 0.92 * b, CAST);
        let floors = ((up - from) / 2.9).round() as u32;
        let homes = Homes::of(self.size, self.on_street, self.close, self.random(74));
        // How far back its top's front is.
        let mut back = 0.0;
        match homes {
            Homes::Capsules => {
                let random = |n: u32| self.random(n);
                capsules(mesh, half, (from, up), random);
            }
            Homes::Stepped => {
                let last = (floors / 2).clamp(1, 4);
                let bend = from + 2.9 * (floors - last) as f32;
                let mut box_to = |low: f32, high: f32, back: f32| {
                    let (a, b) = (-half, half - Vec2::Y * back);
                    let (a, b) = (Vec3::new(a.x, low, a.y), Vec3::new(b.x, high, b.y));
                    walls_of(mesh, a, b, (wall, homes.from()), ROOF);
                };
                if bend > from {
                    box_to(from, bend, 0.0);
                }
                for k in 0..last {
                    let low = bend + 2.9 * k as f32;
                    back += 1.7;
                    box_to(low, low + 2.9, back);
                }
                // A rail, and something green, at the edge of each.
                for k in 0..last {
                    let (low, out) = (bend + 2.9 * k as f32, half.y - 1.7 * k as f32);
                    let rail = Transform::from_xyz(0.0, low + 0.5, out - 0.1);
                    slab(mesh, rail, Vec3::new(2.0 * half.x, 1.0, 0.12), plain);
                    if self.close {
                        let x = (self.random(76 + k) - 0.5) * half.x;
                        let green = Transform::from_xyz(x, low + 1.1, out - 0.6);
                        let size = Vec3::new(0.7 * half.x, 0.7, 0.6);
                        slab(mesh, green, size, of(0.1, 0.17, 0.08, PAINTED));
                    }
                }
            }
            _ => walls_of(
                mesh,
                Vec3::new(-half.x, from, -half.y),
                Vec3::new(half.x, up, half.y),
                (wall, homes.from()),
                ROOF,
            ),
        }
        let mut top = MeshBuilder::default();
        self.roof(&mut top, half - Vec2::Y * 0.5 * back, up);
        mesh.join(top, Transform::from_xyz(0.0, 0.0, -0.5 * back));
        if self.close {
            match homes {
                Homes::Narrow => {
                    self.floor_signs(mesh, half, up);
                    self.parapet(mesh, half, up, plain);
                    if self.random(72) < 0.6 {
                        self.stairs(mesh, half, from, floors);
                    }
                }
                Homes::Walkways => {
                    for floor in 1..=floors {
                        let y = from + 2.9 * floor as f32;
                        let ledge = Transform::from_xyz(0.0, y - 0.1, half.y + 0.6);
                        slab(mesh, ledge, Vec3::new(2.0 * half.x, 0.2, 1.2), CONCRETE);
                        if floor < floors {
                            let rail = Transform::from_xyz(0.0, y + 0.5, half.y + 1.15);
                            slab(mesh, rail, Vec3::new(2.0 * half.x, 1.0, 0.1), plain);
                        }
                    }
                    self.stairs(mesh, half, from, floors);
                    self.parapet(mesh, half, up, plain);
                }
                Homes::Balconies => self.balconies(mesh, half, from, up, plain),
                Homes::Stepped | Homes::Capsules => {}
            }
        }
        if self.on_street {
            self.shops(mesh, half, self.size.x);
            self.upright_signs(mesh, half, up);
            // And a big one on the roof of some.
            if back == 0.0 && self.random(60) < 0.35 && self.size.x > 11.0 {
                let wide = self.size.x * 0.8;
                let at = Transform::from_xyz(0.0, up + 1.2 + wide / 8.0, half.y - 0.6);
                let said = Said::Lying((self.random(61) * 13.99) as u32);
                let size = Vec2::new(wide, wide / 4.0);
                sign_box(mesh, at, size, said, pick(&NEON, self.random(62)));
                for x in [-0.4, 0.4] {
                    let foot = Vec3::new(x * wide, up, half.y - 0.6);
                    bar(mesh, foot, foot + Vec3::Y * 1.3, 0.25, STEEL);
                }
            }
        }
    }

    /// Two floors of dark wood, a tiled roof over each, a curtain and a
    /// lantern by the door.
    fn house(&self, mesh: &mut MeshBuilder) {
        let half = self.size.xz() / 2.0;
        self.foot(mesh, half);
        let floors = if self.random(0) < 0.75 { 2.0 } else { 1.0 };
        let up = floors * 2.8;
        let shade = 0.75 + 0.6 * self.random(1);
        let wood = of(0.2 * shade, 0.12 * shade, 0.075 * shade, WOOD);
        walls(
            mesh,
            Vec3::new(-half.x, 0.0, -half.y),
            Vec3::new(half.x, up, half.y),
            wood,
            ROOF,
        );
        const EAVES: f32 = 0.9;
        let out = half + EAVES;
        if floors > 1.0 {
            // The lower roof, over its front.
            slope(
                mesh,
                [
                    Vec3::new(-out.x, 2.75, out.y + 0.1),
                    Vec3::new(out.x, 2.75, out.y + 0.1),
                    Vec3::new(half.x, 3.4, half.y),
                    Vec3::new(-half.x, 3.4, half.y),
                ],
            );
        }
        // Its ridge runs along the street.
        let ridge = up + 0.55 * out.y;
        for way in [-1.0, 1.0] {
            slope(
                mesh,
                [
                    Vec3::new(-out.x, up - 0.1, way * out.y),
                    Vec3::new(out.x, up - 0.1, way * out.y),
                    Vec3::new(out.x, ridge, 0.0),
                    Vec3::new(-out.x, ridge, 0.0),
                ],
            );
            // The gable under it.
            let x = way * half.x;
            let on = |y: f32, z: f32| (Vec3::new(x, y, z), Vec2::new(z, y + 0.6));
            let corners = [on(up, -half.y), on(up, half.y), on(ridge, 0.0)];
            mesh.triangle(corners, Vec3::X * way, of(0.4, 0.36, 0.3, CAST));
        }
        let cap = Vec3::new(out.x + 0.1, ridge + 0.12, 0.0);
        bar(mesh, cap.with_x(-cap.x), cap, 0.36, TILES);
        // The curtain over its door, and a lantern beside it.
        let (r, g, b) = pick(
            &[(0.1, 0.16, 0.42), (0.55, 0.08, 0.06), (0.12, 0.3, 0.22)],
            self.random(5),
        );
        let door = (self.random(6) - 0.5) * half.x;
        let cloth = Transform::from_xyz(door, 1.95, half.y + 0.2);
        slab(
            mesh,
            cloth,
            Vec3::new(2.0, 0.75, 0.05),
            of(r, g, b, PAINTED),
        );
        let red = self.random(7) < 0.6;
        let glow = if red { LANTERN } else { PAPER };
        lantern(
            mesh,
            Vec3::new(door + 1.6, 1.9, half.y + 0.55),
            0.3,
            glow,
            6,
        );
        if self.close {
            self.before_house(mesh, half, up, door);
        }
        if self.on_street && self.random(8) < 0.55 {
            let high = 2.8;
            let at = Transform::from_xyz(half.x - 0.3, 4.6, half.y + 0.75)
                .with_rotation(Quat::from_rotation_y(FRAC_PI_2));
            let said = Said::Upright((self.random(9) * 15.99) as u32);
            let size = Vec2::new(high / 4.0, high);
            sign_box(mesh, at, size, said, pick(&NEON, self.random(10)));
        }
    }

    /// What a wooden house has before it: a step, posts, the rail and the
    /// planter under its windows, a fan; barrels, or flowers in their pots.
    fn before_house(&self, mesh: &mut MeshBuilder, half: Vec2, up: f32, door: f32) {
        let dark = of(0.13, 0.08, 0.05, PAINTED);
        let step = Transform::from_xyz(0.0, 0.1, half.y + 0.35);
        slab(mesh, step, Vec3::new(2.0 * half.x, 0.24, 0.7), CONCRETE);
        let posts = (half.x / 0.95).round() as u32;
        for k in 0..=posts {
            let x = half.x * (2.0 * k as f32 / posts as f32 - 1.0);
            let on = |y: f32| Vec3::new(x, y, half.y + 0.05);
            bar(mesh, on(0.0), on(up), 0.17, dark);
        }
        for y in [0.75, 2.45, 3.55, up - 0.12] {
            if y < up {
                let beam = Transform::from_xyz(0.0, y, half.y + 0.05);
                slab(mesh, beam, Vec3::new(2.0 * half.x, 0.15, 0.15), dark);
            }
        }
        if up > 5.0 {
            // The rail of the windows over its roof.
            for y in [3.95, 4.25] {
                let rail = Transform::from_xyz(0.0, y, half.y + 0.4);
                slab(mesh, rail, Vec3::new(1.7 * half.x, 0.07, 0.07), dark);
            }
            let bars = (1.7 * half.x / 0.45) as u32;
            for k in 0..=bars {
                let x = 0.85 * half.x * (2.0 * k as f32 / bars as f32 - 1.0);
                let on = |y: f32| Vec3::new(x, y, half.y + 0.4);
                bar(mesh, on(3.6), on(4.25), 0.05, dark);
            }
        }
        let away = if door > 0.0 { -1.0 } else { 1.0 };
        fan(
            mesh,
            Transform::from_xyz(away * (half.x - 0.6), 0.5, half.y + 0.85),
        );
        if self.random(90) < 0.4 {
            // Barrels, in a stack, each with its band.
            for (x, y) in [(0.0, 0.0), (0.72, 0.0), (0.36, 0.7)] {
                let shape = [(0.3, 0.0), (0.36, 0.33), (0.3, 0.66), (0.0, 0.68)];
                let at = Transform::from_xyz(away * (0.3 * half.x + x), 0.22 + y, half.y + 0.6);
                drum(mesh, at, &shape, 8, |ring| {
                    if ring == 1 {
                        of(0.72, 0.66, 0.52, LIT_UP)
                    } else {
                        of(0.5, 0.38, 0.2, LIT_UP)
                    }
                });
            }
        } else {
            for k in 0..4 {
                let x = away * (0.2 + 0.24 * k as f32) * half.x;
                let at = Vec3::new(x, 0.36, half.y + 0.62);
                slab(
                    mesh,
                    Transform::from_translation(at),
                    Vec3::new(0.34, 0.3, 0.34),
                    of(0.36, 0.17, 0.1, LIT_UP),
                );
                let green = 0.75 + 0.4 * self.random(91 + k);
                let leaves = at + Vec3::Y * 0.36;
                slab(
                    mesh,
                    Transform::from_translation(leaves)
                        .with_rotation(Quat::from_rotation_y(0.7 + k as f32)),
                    Vec3::new(0.36, 0.5, 0.36),
                    of(0.12 * green, 0.24 * green, 0.1 * green, LIT_UP),
                );
            }
        }
    }

    fn shed(&self, mesh: &mut MeshBuilder) {
        let half = self.size.xz() / 2.0;
        self.foot(mesh, half);
        let up = self.size.y;
        if self.close {
            self.shed_works(mesh, half, up);
        }
        let (r, g, b) = pick(&FLATS_OF, self.random(0));
        let wall = of(0.7 * r, 0.75 * g, 0.85 * b, RIBBED);
        walls(
            mesh,
            Vec3::new(-half.x, 0.0, -half.y),
            Vec3::new(half.x, up, half.y),
            wall,
            ROOF,
        );
        // Its doors, and a lamp over each.
        let doors = (self.size.x / 7.0).floor().max(1.0);
        for k in 0..doors as u32 {
            let x = (k as f32 + 0.5) * self.size.x / doors - half.x;
            let open = self.random(20 + k) < 0.4;
            let door = Transform::from_xyz(x, 1.9, half.y + 0.03);
            let color = if open { of(1.0, 0.9, 0.7, SHOP) } else { STEEL };
            slab(mesh, door, Vec3::new(4.0, 3.8, 0.1), color);
            let lamp = Vec3::new(x, 4.6, half.y + 0.4);
            boxed(
                mesh,
                lamp - Vec3::new(0.5, 0.1, 0.3),
                lamp + Vec3::new(0.5, 0.1, 0.3),
                LAMP,
            );
        }
    }
}

impl Block {
    /// A warehouse's roof, low-pitched, with its vents; its ledge for lorries,
    /// a roof over that; and its number on its wall.
    fn shed_works(&self, mesh: &mut MeshBuilder, half: Vec2, up: f32) {
        let roof = of(0.24, 0.27, 0.3, RIBBED);
        let ridge = up + 1.7;
        for way in [-1.0, 1.0] {
            let corners = [
                Vec3::new(-half.x - 0.5, up - 0.1, way * (half.y + 0.6)),
                Vec3::new(half.x + 0.5, up - 0.1, way * (half.y + 0.6)),
                Vec3::new(half.x + 0.5, ridge, 0.0),
                Vec3::new(-half.x - 0.5, ridge, 0.0),
            ];
            let told = corners.map(|at| (at, at.xz()));
            mesh.quad(told, Vec3::new(0.0, 1.0, 0.2 * way), roof);
            let x = way * half.x;
            let on = |y: f32, z: f32| (Vec3::new(x, y, z), Vec2::new(z, y));
            let gable = [on(up, -half.y), on(up, half.y), on(ridge, 0.0)];
            mesh.triangle(gable, Vec3::X * way, roof);
        }
        let vents = (half.x / 4.0) as u32;
        for k in 0..vents {
            let x = half.x * (2.0 * (k as f32 + 0.5) / vents as f32 - 1.0);
            let shape = [
                (0.45, 0.0),
                (0.45, 0.6),
                (0.7, 0.75),
                (0.55, 1.2),
                (0.0, 1.3),
            ];
            let at = Transform::from_xyz(x, ridge - 0.2, 0.0);
            drum(mesh, at, &shape, 8, |_| STEEL);
        }
        let ledge = Transform::from_xyz(0.0, 0.5, half.y + 0.9);
        slab(mesh, ledge, Vec3::new(2.0 * half.x, 1.0, 1.8), CONCRETE);
        let shade = Transform::from_xyz(0.0, 5.3, half.y + 1.5);
        slab(mesh, shade, Vec3::new(2.0 * half.x, 0.2, 3.0), roof);
        let posts = (half.x / 5.0) as u32;
        for k in 0..=posts {
            let x = (half.x - 0.4) * (2.0 * k as f32 / posts as f32 - 1.0);
            let foot = Vec3::new(x, 0.0, half.y + 2.8);
            bar(mesh, foot, foot.with_y(5.2), 0.24, STEEL);
        }
        for k in 0..2 * vents {
            let x = half.x * (2.0 * (k as f32 + 0.5) / (2 * vents) as f32 - 1.0);
            let tube = Transform::from_xyz(x, 5.12, half.y + 1.6);
            slab(mesh, tube, Vec3::new(1.6, 0.09, 0.2), LAMP);
        }
        let said = Said::Lying((self.random(95) * 13.99) as u32);
        let at = Transform::from_xyz(0.0, up - 1.35, half.y + 0.1);
        let size = Vec2::new(7.2, 1.8);
        sign(mesh, at, size, said, (0.75, 0.8, 0.85));
    }
}

/// A fan's box, such as cools a home, its front to +Z.
fn fan(mesh: &mut MeshBuilder, at: Transform) {
    slab(
        mesh,
        at,
        Vec3::new(0.82, 0.6, 0.32),
        of(0.6, 0.6, 0.57, PAINTED),
    );
    let grille = at * Transform::from_xyz(-0.13, 0.0, 0.165);
    slab(mesh, grille, Vec3::new(0.46, 0.46, 0.02), DARK);
}

/// A slope of tiles, its first two corners along its eaves.
pub fn slope(mesh: &mut MeshBuilder, corners: [Vec3; 4]) {
    let [a, b, c, d] = corners;
    let wide = a.distance(b);
    let tall = ((c + d) / 2.0).distance((a + b) / 2.0);
    let normal = (b - a).cross(d - a).normalize_or(Vec3::Y);
    let normal = if normal.y < 0.0 { -normal } else { normal };
    let told = [
        (a, Vec2::ZERO),
        (b, Vec2::new(wide, 0.0)),
        (c, Vec2::new(wide, tall)),
        (d, Vec2::new(0.0, tall)),
    ];
    mesh.quad(told, normal, TILES);
    // And its boards, seen from under it.
    let under = told.map(|(at, on)| (at - normal * 0.12, on));
    mesh.quad(under, -normal, of(0.16, 0.1, 0.07, PAINTED));
}

/// A paper lantern hung by its middle at `at`.
pub fn lantern(mesh: &mut MeshBuilder, at: Vec3, radius: f32, color: Color, sides: usize) {
    let shape = [
        (0.45 * radius, -1.25 * radius),
        (radius, -0.6 * radius),
        (radius, 0.6 * radius),
        (0.45 * radius, 1.25 * radius),
    ];
    drum(mesh, Transform::from_translation(at), &shape, sides, |_| {
        color
    });
    for up in [-1.25, 1.25] {
        let cap = at + Vec3::Y * up * radius;
        let size = Vec3::new(0.95, 0.16, 0.95) * radius;
        slab(mesh, Transform::from_translation(cap), size, DARK);
    }
}
