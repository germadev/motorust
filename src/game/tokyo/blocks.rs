//! What Tokio de Noche's streets are lined with: towers of glass, flats with
//! their shops below, the old quarter's wooden houses and the docks' sheds,
//! each made about the middle of its foot, its front to +Z.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

use super::kit::*;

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
    pub seed: u32,
}

/// Four walls from `low` to `high`, and a roof on them.
fn walls(mesh: &mut MeshBuilder, low: Vec3, high: Vec3, wall: Color, roof: Color) {
    let (a, b) = (low, high);
    let tall = b.y - a.y;
    for (from, to, out) in [
        (Vec2::new(a.x, b.z), Vec2::new(b.x, b.z), Vec3::Z),
        (Vec2::new(b.x, b.z), Vec2::new(b.x, a.z), Vec3::X),
        (Vec2::new(b.x, a.z), Vec2::new(a.x, a.z), Vec3::NEG_Z),
        (Vec2::new(a.x, a.z), Vec2::new(a.x, b.z), Vec3::NEG_X),
    ] {
        let long = from.distance(to);
        let on = |p: Vec2, u: f32, v: f32| (Vec3::new(p.x, a.y + v, p.y), Vec2::new(u, v));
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

/// What towers are faced with, between their panes, and flats.
const FACED: [(f32, f32, f32); 6] = [
    (0.1, 0.12, 0.15),
    (0.3, 0.3, 0.32),
    (0.16, 0.13, 0.11),
    (0.42, 0.42, 0.42),
    (0.08, 0.1, 0.12),
    (0.2, 0.22, 0.26),
];
const FLATS_OF: [(f32, f32, f32); 6] = [
    (0.52, 0.48, 0.42),
    (0.44, 0.34, 0.28),
    (0.5, 0.52, 0.53),
    (0.36, 0.3, 0.27),
    (0.6, 0.57, 0.5),
    (0.33, 0.36, 0.38),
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
        let (r, g, b) = pick(&FACED, self.random(0));
        let glass = of(r, g, b, OFFICE);
        self.foot(mesh, half);
        let mut from = 0.0;
        if self.on_street {
            self.shops(mesh, half, wide);
            from = SHOPS;
        }
        // It steps in once on its way up, or twice.
        let steps = 1 + (self.random(1) * 2.99) as u32;
        let mut out = half;
        for k in 0..steps {
            let to = tall * (k + 1) as f32 / steps as f32
                * if k + 1 == steps {
                    1.0
                } else {
                    0.9 + 0.15 * self.random(2 + k)
                };
            let to = from + ((to - from) / 3.6).round().max(1.0) * 3.6;
            walls(
                mesh,
                Vec3::new(-out.x, from, -out.y),
                Vec3::new(out.x, to, out.y),
                glass,
                ROOF,
            );
            from = to;
            if k + 1 < steps {
                out *= 0.76 + 0.16 * self.random(6 + k);
            }
        }
        self.roof(mesh, out, from);
        // A strip of light round its top, on some.
        if tall > 45.0 && self.random(11) < 0.4 {
            let (r, g, b) = pick(&NEON, self.random(12));
            let color = of(0.5 * r + 0.3, 0.5 * g + 0.3, 0.5 * b + 0.3, LIGHT);
            let rim = out + Vec2::splat(0.12);
            walls(
                mesh,
                Vec3::new(-rim.x, from - 0.9, -rim.y),
                Vec3::new(rim.x, from - 0.45, rim.y),
                color,
                ROOF,
            );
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
        walls(
            mesh,
            Vec3::new(-half.x, from, -half.y),
            Vec3::new(half.x, up, half.y),
            wall,
            ROOF,
        );
        self.roof(mesh, half, up);
        if self.on_street {
            self.shops(mesh, half, self.size.x);
            self.upright_signs(mesh, half, up);
            // And a big one on the roof of some.
            if self.random(60) < 0.35 && self.size.x > 11.0 {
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
        if self.on_street && self.random(8) < 0.55 {
            let high = 2.8;
            let at = Transform::from_xyz(half.x - 0.3, 4.6, half.y + 0.75)
                .with_rotation(Quat::from_rotation_y(FRAC_PI_2));
            let said = Said::Upright((self.random(9) * 15.99) as u32);
            let size = Vec2::new(high / 4.0, high);
            sign_box(mesh, at, size, said, pick(&NEON, self.random(10)));
        }
    }

    fn shed(&self, mesh: &mut MeshBuilder) {
        let half = self.size.xz() / 2.0;
        self.foot(mesh, half);
        let up = self.size.y;
        let (r, g, b) = pick(&FLATS_OF, self.random(0));
        let wall = of(0.7 * r, 0.75 * g, 0.85 * b, CAST);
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
