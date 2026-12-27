//! The fronts of the streets Tokio de Noche is best known by, where hardly
//! any wall is seen behind the signs: the narrow street of bars, another
//! behind every lit board and all their names again down the building's
//! edges; the avenue of electronics, its halls faced with pictures; the
//! department stores of the boulevard; and the four corners of a great
//! crossing, screens all the way up both their streets.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use motorust_engine::world::quads::MeshBuilder;

use super::blocks::{Block, SHOPS, pick, walls, walls_of};
use super::forms::{Facing, Homes};
use super::kit::*;
use super::quarters::screened;

/// How high a floor is, behind a board to each (m).
const FLOOR: f32 = 2.9;

impl Block {
    /// The colour `n` of its signs.
    fn neon(&self, n: u32) -> (f32, f32, f32) {
        pick(&NEON, self.random(n))
    }

    /// A column of upright boards standing out over the street, from `low` up
    /// to `high`, `out` metres to the side of its middle: each floor's name,
    /// one over another, every one its own colour.
    fn column(&self, mesh: &mut MeshBuilder, x: f32, front: f32, (low, high): (f32, f32), n: u32) {
        let wide = 1.25 + 0.5 * self.random(n);
        let boards = ((high - low) / (4.0 * wide + 0.25)).floor().max(1.0);
        let each = (high - low) / boards;
        let turned = Quat::from_rotation_y(FRAC_PI_2);
        for k in 0..boards as u32 {
            let y = low + (k as f32 + 0.5) * each;
            let size = Vec2::new(wide, (each - 0.2).min(4.6 * wide));
            let at = Transform::from_xyz(x, y, front + 0.3 + 0.5 * wide).with_rotation(turned);
            let said = Said::Upright((self.random(n + 1 + 3 * k) * 15.99) as u32);
            let look = Look::of(self.random(n + 2 + 3 * k));
            board_box(mesh, at, size, said, self.neon(n + 3 + 3 * k), look);
        }
        // What holds it.
        let on = |y: f32| Vec3::new(x, y, front + 0.12);
        bar(mesh, on(low - 0.4), on(high + 0.4), 0.22, STEEL);
    }

    /// A lit board flat on its front.
    fn flat(&self, mesh: &mut MeshBuilder, at: Vec3, wide: f32, n: u32) {
        let size = Vec2::new(wide, wide / 4.0);
        let at = Transform::from_translation(at);
        slab(mesh, at, size.extend(0.26), DARK);
        let face = at * Transform::from_xyz(0.0, 0.0, 0.15);
        let said = Said::Lying((self.random(n) * 13.99) as u32);
        let look = Look::of(self.random(n + 1));
        board(mesh, face, size, said, self.neon(n + 2), look);
    }

    /// A narrow building of bars and places to eat, a lit board to each floor
    /// and their names again down both its edges.
    pub fn bars(&self, mesh: &mut MeshBuilder) {
        let half = self.size.xz() / 2.0;
        self.foot(mesh, half);
        let floors = ((self.size.y - SHOPS) / FLOOR).round().max(2.0);
        let up = SHOPS + floors * FLOOR;
        let shade = 0.12 + 0.3 * self.random(1);
        let wall = of(shade, 0.92 * shade, 0.88 * shade, FLATS);
        walls_of(
            mesh,
            Vec3::new(-half.x, SHOPS, -half.y),
            Vec3::new(half.x, up, half.y),
            (wall, Homes::Narrow.from()),
            ROOF,
        );
        self.shops(mesh, half, self.size.x);
        let edge = of(shade, shade, shade, CAST);
        self.parapet(mesh, half, up, edge);
        self.roof(mesh, half, up);
        // Its boards, a floor each, but where one of them has two floors for
        // a picture.
        let wide = (1.62 * half.x).min(4.0 * (FLOOR - 0.75));
        let shown = (2.0 + self.random(2) * (floors - 3.0).max(0.0)) as u32;
        let picture = self.random(3) < 0.4 && floors > 4.0;
        for floor in 1..floors as u32 {
            let y = SHOPS + FLOOR * floor as f32;
            if picture && (floor == shown || floor == shown + 1) {
                if floor == shown {
                    let at = Transform::from_xyz(0.0, y + FLOOR - 0.4, half.y + 0.4);
                    let size = Vec2::new(1.55 * half.x, 2.0 * FLOOR - 1.1);
                    screened(mesh, at, size, self.seed);
                }
            } else if self.random(100 + floor) < 0.82 {
                let at = Vec3::new(0.0, y + 0.1, half.y + 0.16);
                self.flat(mesh, at, wide, 300 + 3 * floor);
            }
        }
        for (k, side) in [-1.0, 1.0].into_iter().enumerate() {
            if self.random(5 + k as u32) < 0.86 {
                let high = up - 0.4 - 0.25 * self.random(7 + k as u32) * (up - SHOPS);
                let x = side * (half.x - 0.35);
                self.column(mesh, x, half.y, (SHOPS + 1.4, high), 400 + 60 * k as u32);
            }
        }
        // And over its roof, on some.
        if self.random(9) < 0.4 {
            let wide = 1.9 * half.x;
            let at = Vec3::new(0.0, up + 1.3 + wide / 8.0, half.y - 0.4);
            self.flat(mesh, at, wide, 60);
        }
    }

    /// A hall of electronics: great boards in one colour from side to side,
    /// pictures between them, and its name down its corner, floors high.
    pub fn electric(&self, mesh: &mut MeshBuilder) {
        let half = self.size.xz() / 2.0;
        self.foot(mesh, half);
        let floors = ((self.size.y - SHOPS) / 3.6).round().max(4.0);
        let up = SHOPS + 3.6 * floors;
        // Its own colour, all the way up its front.
        let paints = [
            (0.62, 0.07, 0.05),
            (0.72, 0.5, 0.05),
            (0.06, 0.16, 0.42),
            (0.6, 0.6, 0.58),
            (0.05, 0.3, 0.2),
            (0.13, 0.13, 0.15),
        ];
        let (r, g, b) = pick(&paints, self.random(1));
        let facing = pick(&[Facing::Bands, Facing::Halls], self.random(2));
        walls_of(
            mesh,
            Vec3::new(-half.x, SHOPS, -half.y),
            Vec3::new(half.x, up, half.y),
            (of(r, g, b, OFFICE), facing.from()),
            ROOF,
        );
        self.shops(mesh, half, self.size.x);
        self.roof(mesh, half, up);
        self.parapet(mesh, half, up, of(r, g, b, LIT_UP));
        // A bay at its side for the tall name, the rest for the boards.
        let side = if self.random(3) < 0.5 { -1.0 } else { 1.0 };
        let tall = (up - SHOPS - 3.0).min(18.0);
        let bay = 0.25 * tall + 0.9;
        let at = Transform::from_xyz(
            side * (half.x - 0.5 * bay),
            up - 0.8 - 0.5 * tall,
            half.y + 0.35,
        );
        let said = Said::Upright((self.random(4) * 15.99) as u32);
        let size = Vec2::new(0.25 * tall, tall);
        let own = self.neon(5);
        board_box(
            mesh,
            at,
            size,
            said,
            own,
            Look::of(0.4 + 0.6 * self.random(6)),
        );
        let wide = 2.0 * half.x - bay - 0.8;
        let middle = -side * 0.5 * bay;
        let mut y = SHOPS + 1.7;
        let mut k = 0;
        while y < up - 1.0 {
            let n = 500 + 7 * k;
            let kind = self.random(n);
            let left = up - 0.6 - y;
            if kind < 0.42 && left > 5.0 {
                let high = (0.56 * wide).min(left).min(9.0);
                let at = Transform::from_xyz(middle, y + 0.5 * high, half.y + 0.4);
                screened(mesh, at, Vec2::new(wide, high - 0.7), self.seed + k);
                y += high + 0.5;
            } else {
                let high = (wide / 4.0).min(3.4);
                let at = Vec3::new(middle, y + 0.5 * high, half.y + 0.2);
                self.flat(mesh, at, 4.0 * high, n + 1);
                y += high + 0.35 + 2.4 * self.random(n + 5);
            }
            k += 1;
        }
        self.column(
            mesh,
            -side * (half.x - 0.3),
            half.y,
            (SHOPS + 1.4, up - 6.0 * self.random(8)),
            700,
        );
    }

    /// A department store: two floors of windows under a ledge of light, its
    /// front all glass, stone or lattice over them, its name down one edge.
    pub fn store(&self, mesh: &mut MeshBuilder) {
        let half = self.size.xz() / 2.0;
        self.foot(mesh, half);
        let low = 2.0 * SHOPS;
        let floors = ((self.size.y - low) / 3.6).round().max(4.0);
        let up = low + 3.6 * floors;
        let facings = [Facing::Halls, Facing::Net, Facing::Ribs, Facing::Holes];
        let facing = pick(&facings, self.random(1));
        let (r, g, b) = pick(facing.colors(), self.random(2));
        let warm = of(1.0, 0.9, 0.76, SHOP);
        for floor in 0..2 {
            let y = SHOPS * floor as f32;
            walls(
                mesh,
                Vec3::new(-half.x, y, -half.y),
                Vec3::new(half.x, y + SHOPS, half.y),
                warm,
                ROOF,
            );
        }
        walls_of(
            mesh,
            Vec3::new(-half.x, low, -half.y),
            Vec3::new(half.x, up, half.y),
            (of(r, g, b, OFFICE), facing.from()),
            ROOF,
        );
        // The ledges over its windows and round its top, lit along.
        let light = of(1.0, 0.84, 0.6, LIGHT);
        for (y, out) in [(SHOPS, 0.9), (low, 1.5), (up, 0.5)] {
            let size = Vec3::new(2.0 * half.x + 0.3, 0.35, out);
            let at = Transform::from_xyz(0.0, y + 0.1, half.y + 0.5 * out);
            slab(mesh, at, size, of(0.5, 0.48, 0.45, LIT_UP));
            let under = Transform::from_xyz(0.0, y - 0.14, half.y + out - 0.15);
            slab(mesh, under, Vec3::new(2.0 * half.x, 0.1, 0.12), light);
        }
        let columns = (half.x / 2.4).round().max(2.0) as u32;
        for k in 0..=columns {
            let x = (half.x - 0.35) * (2.0 * k as f32 / columns as f32 - 1.0);
            let at = Transform::from_xyz(x, 0.5 * low, half.y + 0.18);
            slab(
                mesh,
                at,
                Vec3::new(0.6, low, 0.4),
                of(0.62, 0.58, 0.52, LIT_UP),
            );
        }
        self.roof(mesh, half, up);
        self.parapet(mesh, half, up, of(r, g, b, CAST));
        // Its name: down an edge, on a great banner, or over its roof.
        let side = if self.random(3) < 0.5 { -1.0 } else { 1.0 };
        let own = self.neon(4);
        let tall = (up - low - 2.0).min(15.0);
        let said = Said::Upright((self.random(5) * 15.99) as u32);
        let size = Vec2::new(0.25 * tall, tall);
        let y = up - 1.2 - 0.5 * tall;
        if self.random(6) < 0.55 {
            let at = Transform::from_xyz(side * (half.x - 0.4), y, half.y + 0.5 + 0.125 * tall)
                .with_rotation(Quat::from_rotation_y(FRAC_PI_2));
            board_box(mesh, at, size, said, own, Look::of(self.random(7)));
        } else {
            let at = Transform::from_xyz(side * (half.x - 0.125 * tall - 1.0), y, half.y + 0.3);
            board_box(mesh, at, size, said, own, Look::White);
        }
        if self.random(8) < 0.45 {
            let wide = 1.2 * half.x;
            let size = Vec2::new(wide, 0.5 * wide);
            let at =
                Transform::from_xyz(-side * 0.32 * half.x, up - 4.0 - 0.25 * wide, half.y + 0.4);
            screened(mesh, at, size, self.seed);
        }
        if self.random(9) < 0.5 {
            let wide = 1.5 * half.x;
            self.flat(
                mesh,
                Vec3::new(0.0, up + 1.4 + wide / 8.0, half.y - 0.5),
                wide,
                60,
            );
        }
    }

    /// A corner of a great crossing, its two lit fronts on the road's side
    /// and on the other street's (`toward`, to its +X or to its -X): great
    /// screens over boards, a board over its roof to each.
    pub fn corner(&self, mesh: &mut MeshBuilder, toward: f32) {
        let half = self.size.xz() / 2.0;
        self.foot(mesh, half);
        let up = SHOPS + 3.6 * ((self.size.y - SHOPS) / 3.6).round();
        let glass = self.random(1) < 0.5;
        let facing = if glass { Facing::Halls } else { Facing::Bands };
        let (r, g, b) = if glass {
            (0.08, 0.08, 0.09)
        } else {
            (0.62, 0.62, 0.6)
        };
        walls_of(
            mesh,
            Vec3::new(-half.x, SHOPS, -half.y),
            Vec3::new(half.x, up, half.y),
            (of(r, g, b, OFFICE), facing.from()),
            ROOF,
        );
        self.shops(mesh, half, self.size.x);
        self.roof(mesh, half, up);
        self.parapet(mesh, half, up, of(r, g, b, LIT_UP));
        // Each front made as if to +Z, and turned.
        let quarter = Quat::from_rotation_y(toward * FRAC_PI_2);
        for (k, (turn, wide, front)) in [
            (Quat::IDENTITY, 2.0 * half.x, half.y),
            (quarter, 2.0 * half.y, half.x),
        ]
        .into_iter()
        .enumerate()
        {
            let k = k as u32;
            let mut face = MeshBuilder::default();
            let high = (0.42 * up).min(0.62 * wide);
            let middle = up - 1.6 - 0.5 * high;
            let size = Vec2::new(wide - 1.6, high);
            let screen = Transform::from_xyz(0.0, middle, front + 0.45);
            // (The same pictures round its corner.)
            screened(&mut face, screen, size, self.seed);
            // Under it, rows of boards, floors of them.
            let mut y = SHOPS + 1.9;
            let mut row = 0;
            while y < middle - 0.5 * high - 1.6 {
                let boards = 2 + (self.random(20 + row + 9 * k) * 1.99) as u32;
                let each = (wide - 1.4) / boards as f32;
                for board in 0..boards {
                    let x = (board as f32 + 0.5) * each - 0.5 * (wide - 1.4);
                    let n = 800 + 90 * k + 12 * row + 3 * board;
                    let long = (each - 0.3).min(9.6);
                    self.flat(&mut face, Vec3::new(x, y, front + 0.2), long, n);
                }
                y += 0.25 * each.min(9.6) + 0.9;
                row += 1;
            }
            let long = 0.86 * wide;
            let over = Vec3::new(0.0, up + 1.5 + long / 8.0, front - 0.7);
            self.flat(&mut face, over, long, 60 + 4 * k);
            // And its names down the edge away from the crossing.
            let far = if k == 0 { -toward } else { toward };
            self.column(
                &mut face,
                far * (0.5 * wide - 0.35),
                front,
                (SHOPS + 1.4, middle - 0.5 * high),
                900 + 60 * k,
            );
            mesh.join(face, Transform::from_rotation(turn));
        }
    }
}
