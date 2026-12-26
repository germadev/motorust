//! The shop's shelves ([`shelf_run`]), round its walls, in its tall shelving
//! unit and down its aisles: bays between two uprights, each of a department
//! of its own under a lit sign with its name, its boards edged with price
//! tickets and lit from under, stocked with boxes of the shop's prints (see
//! [`super::kit`]), jigsaws, plush, balls and packs on hooks, or with one
//! great thing in a lit window. What stands in them is as dark as it stands
//! deep in them and close under the board over it, painted in its colours.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use motorust_engine::geometry::random01;
use motorust_engine::world::quads::MeshBuilder;

use super::kit::{self, CHROME, LIGHT, MAPLE, PAINT, PLUSH, PRINT, Shop, shaded};
use super::{Furniture, ToyStore, cuboid, y};

/// How deep the shelves round the walls are (m), how tall, and how high
/// each shelf over the one under it.
pub const WALL_SHELF_DEPTH: f32 = 9.0;
pub const WALL_SHELF_HEIGHT: f32 = 43.0;
const SHELF_STEP: f32 = 6.0;
/// The white of the shelving's boards.
const SHELF_WHITE: Color = kit::of(0.86, 0.85, 0.82, PAINT);
/// How long a bay of shelves is at most (m), between two uprights.
const BAY: f32 = 24.0;
/// How high the plinth under the shelves is (m): the first boxes stand on
/// it.
pub const PLINTH: f32 = 1.2;
/// How far the shelves round the walls stop short of a shop's front of
/// glass (m).
const SHELVES_OFF_GLASS: f32 = 3.0;

/// Which of the shop's prints is which, of those with a place of their own:
/// the two dolls' boxes, a jigsaw's, a game's, a carton and a box in white,
/// to be tinted.
const DOLL_BOXES: [u32; 2] = [8, 9];
const JIGSAW_BOX: u32 = 10;
const GAME_BOX: u32 = 11;
const CARTON: u32 = 12;
const WHITE_BOX: u32 = 13;

/// Shelves all round the room's walls, full of toys facing in, but for
/// in front of the shop's glass (see [`crate::game::shopfront`]).
pub fn wall_shelves(shop: &mut Shop, store: &ToyStore) {
    for (k, (from, to, inward)) in wall_runs(store).into_iter().enumerate() {
        shelf_run(
            shop,
            Run::new(from, to, inward, WALL_SHELF_DEPTH, WALL_SHELF_HEIGHT),
            k as u32 * 1000,
            true,
        );
    }
}

/// The runs of shelves round the room's walls: where each starts and ends
/// along its front (the corners left to the walls either side) and the way
/// into the room; the south wall's in two, either side of the shop's
/// glass, if it has any.
fn wall_runs(store: &ToyStore) -> Vec<(Vec2, Vec2, Vec2)> {
    let (min, max) = store.room;
    let d = WALL_SHELF_DEPTH;
    let south = max.y - d;
    let mut runs = vec![
        (
            Vec2::new(min.x, min.y + d),
            Vec2::new(max.x, min.y + d),
            Vec2::Y,
        ),
        (
            Vec2::new(max.x - d, min.y + d),
            Vec2::new(max.x - d, max.y - d),
            -Vec2::X,
        ),
    ];
    match &store.entrance {
        Some(entrance) => {
            for (from, to) in [
                (max.x, entrance.to + SHELVES_OFF_GLASS),
                (entrance.from - SHELVES_OFF_GLASS, min.x),
            ] {
                if from - to > BAY / 4.0 {
                    runs.push((Vec2::new(from, south), Vec2::new(to, south), -Vec2::Y));
                }
            }
        }
        None => runs.push((Vec2::new(max.x, south), Vec2::new(min.x, south), -Vec2::Y)),
    }
    runs.push((
        Vec2::new(min.x + d, max.y - d),
        Vec2::new(min.x + d, min.y + d),
        Vec2::X,
    ));
    runs
}

/// A run of shelves: from `from` along `along` for `length` (m), along its
/// front, facing `inward`, `depth` deep back from it and `height` tall.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub from: Vec2,
    pub along: Vec2,
    pub inward: Vec2,
    pub length: f32,
    pub depth: f32,
    pub height: f32,
    /// Which way it faces, as a road's heading: the boxes' fronts are their
    /// frames' -z.
    pub yaw: f32,
}

impl Run {
    pub fn new(from: Vec2, to: Vec2, inward: Vec2, depth: f32, height: f32) -> Self {
        Self {
            from,
            along: (to - from).normalize_or_zero(),
            inward,
            length: from.distance(to),
            depth,
            height,
            yaw: motorust_engine::geometry::heading_of(inward),
        }
    }

    /// The point `s` along its front, `back` back from it, `up` over the
    /// floor.
    pub fn at(&self, s: f32, back: f32, up: f32) -> Vec3 {
        let ground = self.from + self.along * s - self.inward * back;
        Vec3::new(ground.x, y(up), ground.y)
    }
}

/// What a bay of shelves (between two uprights) holds, as a shop's
/// departments do: each painted its own colour at the back, on its boards'
/// edges and on the board its sign is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Department {
    /// Boxed toys, a few kinds to a shelf, each in a row of its own boxes:
    /// of all kinds, what goes on wheels and wings, or science and space.
    Toys,
    Cars,
    Space,
    /// Dolls, in tall boxes with a window, pink and lilac.
    Dolls,
    /// Jigsaws and board games, lying flat in piles.
    Games,
    /// Big boxes, cartons and playsets, two shelves high.
    Big,
    /// Soft toys sitting in rows: bears and rabbits.
    Plush,
    /// Balls in rows, and a cage full of them at the bottom.
    Balls,
    /// Small toys in blister packs, on hooks off a pegboard, over a shelf
    /// of boxes.
    Pegboard,
    /// No shelves: one great thing against a lit back.
    Window,
}

/// Every department, and its share of the bays.
const DEPARTMENTS: [(Department, u32); 10] = [
    (Department::Toys, 3),
    (Department::Window, 3),
    (Department::Cars, 2),
    (Department::Dolls, 2),
    (Department::Games, 2),
    (Department::Space, 2),
    (Department::Big, 2),
    (Department::Plush, 2),
    (Department::Balls, 1),
    (Department::Pegboard, 2),
];

impl Department {
    /// Its colour, of its sign and of its boards' edges.
    fn color(self) -> Color {
        let (red, green, blue) = match self {
            Department::Toys => (0.13, 0.36, 0.8),
            Department::Cars => (0.8, 0.14, 0.11),
            Department::Space => (0.12, 0.14, 0.36),
            Department::Dolls => (0.86, 0.3, 0.56),
            Department::Games => (0.9, 0.58, 0.07),
            Department::Big => (0.14, 0.55, 0.27),
            Department::Plush => (0.46, 0.27, 0.74),
            Department::Balls => (0.9, 0.42, 0.08),
            Department::Pegboard => (0.07, 0.54, 0.58),
            Department::Window => (0.15, 0.55, 0.76),
        };
        kit::of(red, green, blue, PAINT)
    }

    /// The colour of its back: its own, paler; a pegboard's grey-white.
    fn back(self) -> Color {
        match self {
            Department::Pegboard => kit::of(0.74, 0.74, 0.71, PAINT),
            _ => self.color().mix(&Color::WHITE, 0.42),
        }
    }

    /// Which of the shop's signs is over it, of those that go with it.
    fn sign(self, pick: f32) -> u32 {
        let signs: &[u32] = match self {
            Department::Toys => &[5, 5, 8, 12],
            Department::Cars => &[7, 7, 8],
            Department::Space => &[9],
            Department::Dolls => &[0],
            Department::Games => &[1, 10],
            Department::Big => &[2],
            Department::Plush => &[3],
            Department::Balls => &[4],
            Department::Pegboard => &[6, 14],
            Department::Window => &[11, 13, 15],
        };
        signs[(pick * signs.len() as f32) as usize % signs.len()]
    }

    /// The heights of its boards over the floor, the last its top, in
    /// shelves `height` tall: every [`SHELF_STEP`]; every other for big
    /// boxes; the first two steps left open for a cage of balls; for a
    /// pegboard, one over the plinth's boxes and the top; and the top alone
    /// over a window.
    fn boards(self, height: f32) -> Vec<f32> {
        let steps = (height / SHELF_STEP).floor().max(2.0) as u32;
        let top = steps as f32 * SHELF_STEP;
        let every = |first: u32, by: u32| -> Vec<f32> {
            (first..steps)
                .step_by(by as usize)
                .map(|k| k as f32 * SHELF_STEP)
                .chain([top])
                .collect()
        };
        match self {
            Department::Window => vec![top],
            Department::Pegboard => vec![SHELF_STEP, top],
            Department::Big => every(2, 2),
            Department::Balls => every(2, 1),
            _ => every(1, 1),
        }
    }
}

/// A number from 0 to 1, the `k`th about the thing numbered `seed`: as
/// [`random01`], for numbers of any size.
fn pick(seed: u32, k: u32) -> f32 {
    random01(seed.wrapping_mul(0x9e37_79b9).wrapping_add(k))
}

/// The departments of the `bays` bays of a run of shelves, from `seed`:
/// picked by their shares, no two side by side the same.
fn departments(seed: u32, bays: u32) -> Vec<Department> {
    let total: u32 = DEPARTMENTS.iter().map(|(_, share)| share).sum();
    let mut picked: Vec<Department> = Vec::new();
    for bay in 0..bays {
        let mut ticket = (pick(seed, bay) * total as f32) as u32 % total;
        let mut index = 0;
        while ticket >= DEPARTMENTS[index].1 {
            ticket -= DEPARTMENTS[index].1;
            index += 1;
        }
        if picked.last() == Some(&DEPARTMENTS[index].0) {
            index = (index + 1) % DEPARTMENTS.len();
        }
        picked.push(DEPARTMENTS[index].0);
    }
    picked
}

/// How many bays a run of shelves `length` long (m) is in: as few as are
/// no longer than [`BAY`].
fn bays(length: f32) -> u32 {
    (length / BAY).ceil().max(1.0) as u32
}

/// A run of shelves (see [`Run`]): a plinth, uprights, and between each two
/// a bay of a department of its own (see [`Department`]): its back, its
/// boards, what is on them, and if `signs`, its name over it.
pub fn shelf_run(shop: &mut Shop, run: Run, seed: u32, signs: bool) {
    let half = |x: f32, up: f32, back: f32| Vec3::new(x, up, back);
    let bays = bays(run.length);
    let bay = run.length / bays as f32;
    for k in 0..=bays {
        // The uprights, of wood, standing out a little; the plinth's end.
        let at = run.at(k as f32 * bay, run.depth / 2.0 - 0.25, run.height / 2.0);
        cuboid(
            shop.at(at.xz()),
            at,
            half(0.45, run.height / 2.0, run.depth / 2.0 + 0.25),
            run.yaw,
            MAPLE,
        );
    }
    for (k, department) in departments(seed, bays).into_iter().enumerate() {
        let (start, end) = (k as f32 * bay, (k + 1) as f32 * bay);
        let middle = (start + end) / 2.0;
        let width = (end - start) / 2.0;
        let mesh = shop.at(run.at(middle, 0.0, 0.0).xz());
        cuboid(
            mesh,
            run.at(middle, run.depth / 2.0 + 0.2, PLINTH / 2.0),
            half(width, PLINTH / 2.0, run.depth / 2.0 - 0.2),
            run.yaw,
            kit::of(0.16, 0.17, 0.2, PAINT),
        );
        let boards = department.boards(run.height);
        for &up in &boards {
            board(
                mesh,
                &run,
                (start + 0.45, end - 0.45),
                up,
                department.color(),
            );
        }
        if signs {
            fascia(
                mesh,
                &run,
                (start, end),
                department,
                pick(seed, 300 + k as u32),
            );
        }
        // What is on the plinth and on each board but the top one.
        let floors = std::iter::once(PLINTH).chain(boards[..boards.len() - 1].iter().copied());
        for (row, (floor, above)) in floors.zip(boards.iter().copied()).enumerate() {
            let shelf = Shelf {
                run,
                start: start + 0.8,
                end: end - 0.8,
                floor,
                room: above - 0.6 - floor,
            };
            let n = seed
                .wrapping_mul(7919)
                .wrapping_add(k as u32 * 131 + row as u32 * 17);
            shelf.back(mesh, department);
            match (department, row) {
                (Department::Toys, _) | (Department::Pegboard, 0) => {
                    boxed(mesh, &shelf, n, &TOYS);
                }
                (Department::Cars, _) => boxed(mesh, &shelf, n, &CARS),
                (Department::Space, _) => boxed(mesh, &shelf, n, &SPACE),
                (Department::Dolls, _) => boxed(mesh, &shelf, n, &DOLLS),
                (Department::Big, _) => boxed(mesh, &shelf, n, &BIG),
                (Department::Games, _) => piles(mesh, &shelf, n),
                (Department::Plush, _) => plush(mesh, &shelf, n),
                (Department::Balls, 0) => cage(mesh, &shelf, n),
                (Department::Balls, _) => balls(mesh, &shelf, n),
                (Department::Pegboard, _) => pegs(mesh, &shelf, n),
                (Department::Window, _) => window(mesh, &shelf, n),
            }
        }
    }
}

/// A board from `from` to `to` along `run`, its top `up` over the floor: its
/// edge, the price strip, in `color`, with its tickets; and the lamp under
/// it, along its front.
fn board(mesh: &mut MeshBuilder, run: &Run, (from, to): (f32, f32), up: f32, color: Color) {
    let (middle, width) = ((from + to) / 2.0, (to - from) / 2.0);
    cuboid(
        mesh,
        run.at(middle, run.depth / 2.0, up - 0.25),
        Vec3::new(width, 0.25, run.depth / 2.0),
        run.yaw,
        SHELF_WHITE,
    );
    cuboid(
        mesh,
        run.at(middle, -0.02, up - 0.27),
        Vec3::new(width, 0.36, 0.1),
        run.yaw,
        color,
    );
    let outward = run.inward.extend(0.0).xzy();
    let strip = |s: f32, back: f32, up: f32| (run.at(s, back, up), Vec2::ZERO);
    mesh.quad(
        [
            strip(from, 0.25, up - 0.64),
            strip(to, 0.25, up - 0.64),
            strip(to, 0.7, up - 0.53),
            strip(from, 0.7, up - 0.53),
        ],
        Vec3::NEG_Y,
        kit::of(1.0, 0.93, 0.8, LIGHT),
    );
    // Its tickets, white, one yellow here and there, for what is cheaper.
    let count = ((to - from) / 3.1).floor().max(1.0) as u32;
    for k in 0..count {
        let r = |j: u32| pick(k + (up * 7.0) as u32 + (from.abs() * 3.0) as u32 * 17, j);
        if r(0) < 0.2 {
            continue;
        }
        let s = from + (k as f32 + 0.5 + 0.4 * (r(1) - 0.5)) * (to - from) / count as f32;
        let color = match r(2) {
            pick if pick < 0.16 => kit::of(1.0, 0.8, 0.1, PAINT),
            _ => kit::of(0.95, 0.95, 0.92, PAINT),
        };
        let at = |x: f32, high: f32| (run.at(s + x, -0.14, up - 0.27 + high), Vec2::ZERO);
        mesh.quad(
            [
                at(-0.5, -0.28),
                at(0.5, -0.28),
                at(0.5, 0.28),
                at(-0.5, 0.28),
            ],
            outward,
            color,
        );
    }
}

/// The board over a bay (from `from` to `to` along `run`), in its colour,
/// its department's name lit on it; a lamp along its foot.
fn fascia(
    mesh: &mut MeshBuilder,
    run: &Run,
    (from, to): (f32, f32),
    department: Department,
    pick: f32,
) {
    let middle = (from + to) / 2.0;
    let high = run.height + 2.3;
    cuboid(
        mesh,
        run.at(middle, 0.9, high),
        Vec3::new((to - from) / 2.0 - 0.1, 2.9, 0.6),
        run.yaw,
        department.color(),
    );
    cuboid(
        mesh,
        run.at(middle, 0.3, high - 2.85),
        Vec3::new((to - from) / 2.0 - 0.1, 0.12, 0.16),
        run.yaw,
        kit::LAMP,
    );
    // (A sign faces its +Z, a run its frame's -z.)
    let at = Transform::from_translation(run.at(middle, 0.0, high + 0.1))
        .with_rotation(Quat::from_rotation_y(run.yaw + PI));
    let wide = ((to - from) * 0.7).min(16.0);
    kit::sign_box(mesh, at, wide, department.sign(pick), false);
}

/// A shelf of a bay, as [`shelf_run`] stocks it: from `start` to `end` along
/// the run, its board's top `floor` over the floor, `room` up to the board
/// over it.
struct Shelf {
    run: Run,
    start: f32,
    end: f32,
    floor: f32,
    room: f32,
}

impl Shelf {
    /// How much light comes (1, all of it) `back` back from its front and
    /// `up` over the floor: from the shop's lamps, in over what is before
    /// it, less under the board over it and further in; and from the lamp
    /// under that board, close to it.
    fn light(&self, back: f32, up: f32) -> f32 {
        let under = (self.floor + self.room - up).max(0.0);
        let open = ((under + 1.2 - 0.62 * back) / 4.0).clamp(0.0, 1.0);
        let open = open * open * (3.0 - 2.0 * open);
        let lamp = 0.45 / (1.0 + 0.5 * under * under + 0.12 * back * back);
        (0.24 + 0.7 * open + lamp).min(1.1)
    }

    /// The back of the bay behind it.
    fn back(&self, mesh: &mut MeshBuilder, department: Department) {
        let deep = self.run.depth - 0.7;
        let color = department.back();
        const PARTS: usize = 3;
        for part in 0..PARTS {
            let at = |s: f32, k: usize| {
                let up = self.floor + (self.room + 0.4) * k as f32 / PARTS as f32;
                let light = self.light(deep, up);
                (
                    self.run.at(s, deep, up),
                    Vec2::ZERO,
                    shaded(color, PAINT, light),
                )
            };
            let (from, to) = (self.start - 0.4, self.end + 0.4);
            mesh.shaded_quad(
                [
                    at(from, part),
                    at(to, part),
                    at(to, part + 1),
                    at(from, part + 1),
                ],
                self.run.inward.extend(0.0).xzy(),
            );
        }
    }
}

/// What boxes a shelf of boxed toys is stocked with (see [`boxed`]): which
/// of the shop's prints is on their fronts, how wide (m), and how tall and
/// how deep (of the shelf's room and depth) each kind of box is, between the
/// least and the most; how many of each kind side by side; and how many of
/// every hundred places in a row are sold out, empty.
struct Assortment {
    designs: &'static [u32],
    width: (f32, f32),
    tall: (f32, f32),
    deep: (f32, f32),
    facings: (u32, u32),
    sold_out: f32,
}

const TOYS: Assortment = Assortment {
    designs: &[
        0, 1, 2, 3, 4, 5, 6, 7, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
        WHITE_BOX,
    ],
    width: (3.0, 5.0),
    tall: (0.62, 0.97),
    deep: (0.5, 0.85),
    facings: (2, 5),
    sold_out: 0.05,
};
const CARS: Assortment = Assortment {
    designs: &[1, 1, 4, 7, 22, 22, 6],
    ..TOYS
};
const SPACE: Assortment = Assortment {
    designs: &[3, 14, 0, 31, 14, WHITE_BOX, 21],
    ..TOYS
};
const DOLLS: Assortment = Assortment {
    designs: &[
        DOLL_BOXES[0],
        DOLL_BOXES[1],
        DOLL_BOXES[0],
        DOLL_BOXES[1],
        18,
        23,
    ],
    width: (3.0, 3.6),
    tall: (0.88, 0.96),
    deep: (0.45, 0.55),
    facings: (3, 6),
    sold_out: 0.05,
};
const BIG: Assortment = Assortment {
    designs: &[CARTON, 16, 5, 27, 22, 23, 4],
    width: (6.4, 8.2),
    tall: (0.78, 0.96),
    deep: (0.75, 0.88),
    facings: (1, 3),
    sold_out: 0.0,
};

/// The colours [`WHITE_BOX`] is tinted with.
const TINTS: [Color; 6] = [
    Color::srgb(1.0, 0.45, 0.4),
    Color::srgb(0.45, 0.7, 1.0),
    Color::srgb(1.0, 0.85, 0.35),
    Color::srgb(0.55, 0.9, 0.5),
    Color::srgb(0.85, 0.6, 1.0),
    Color::srgb(1.0, 0.65, 0.3),
];

/// `low` to `high`, by `t` (0 to 1).
fn between((low, high): (f32, f32), t: f32) -> f32 {
    low + (high - low) * t
}

/// Where a box's faces are in the prints: its front, its top and its sides,
/// each a least corner and a size.
#[derive(Clone, Copy)]
struct Faces {
    front: (Vec2, Vec2),
    top: (Vec2, Vec2),
    sides: (Vec2, Vec2),
}

impl Faces {
    /// Those of a box standing up with print `design` on its front, its
    /// other faces of the plain colour at its foot.
    fn of(design: u32) -> Self {
        let front = kit::front(design);
        let plain = (front.0 + front.1 * Vec2::new(0.5, 0.905), Vec2::ZERO);
        Self {
            front,
            top: plain,
            sides: plain,
        }
    }
}

/// A box on a shelf: its front's middle `s` along the shelf's run and `back`
/// back from its front, standing `on` that high over the floor, `size`
/// across, tall and deep, turned `turn` off square; all `tint`, lit as
/// `light` says (`back` and up, as [`Shelf::light`]). (What is never seen of
/// it, its back and its underside, is left out.)
#[allow(clippy::too_many_arguments)]
fn shelf_box(
    mesh: &mut MeshBuilder,
    run: &Run,
    (s, back, on): (f32, f32, f32),
    size: Vec3,
    turn: f32,
    faces: Faces,
    tint: Color,
    light: impl Fn(f32, f32) -> f32,
) {
    let rotation = Quat::from_rotation_y(run.yaw + turn);
    let foot = run.at(s, back + size.z / 2.0, on);
    // (Its frame's -z looks out of the shelves.)
    let corner = |x: f32, up: f32, out: f32, (from, part): (Vec2, Vec2), u: f32, v: f32| {
        let local = Vec3::new(x * size.x / 2.0, up * size.y, -out * size.z / 2.0);
        let deep = back + (1.0 - out) * size.z / 2.0;
        let tint = shaded(tint, PRINT, light(deep, on + up * size.y));
        (foot + rotation * local, from + part * Vec2::new(u, v), tint)
    };
    // Seen from in front of it, its left is its frame's +x.
    let Faces { front, top, sides } = faces;
    mesh.shaded_quad(
        [
            corner(1.0, 0.0, 1.0, front, 0.0, 1.0),
            corner(-1.0, 0.0, 1.0, front, 1.0, 1.0),
            corner(-1.0, 1.0, 1.0, front, 1.0, 0.0),
            corner(1.0, 1.0, 1.0, front, 0.0, 0.0),
        ],
        rotation * Vec3::NEG_Z,
    );
    mesh.shaded_quad(
        [
            corner(1.0, 1.0, 1.0, top, 0.0, 1.0),
            corner(-1.0, 1.0, 1.0, top, 1.0, 1.0),
            corner(-1.0, 1.0, -1.0, top, 1.0, 0.0),
            corner(1.0, 1.0, -1.0, top, 0.0, 0.0),
        ],
        Vec3::Y,
    );
    for side in [-1.0, 1.0] {
        mesh.shaded_quad(
            [
                corner(side, 0.0, 1.0, sides, 0.0, 1.0),
                corner(side, 0.0, -1.0, sides, 1.0, 1.0),
                corner(side, 1.0, -1.0, sides, 1.0, 0.0),
                corner(side, 1.0, 1.0, sides, 0.0, 0.0),
            ],
            rotation * Vec3::X * side,
        );
    }
}

/// What a box of `design` is tinted, `pick`ing.
fn tint_of(design: u32, pick: f32) -> Color {
    if design == WHITE_BOX {
        TINTS[(pick * TINTS.len() as f32) as usize % TINTS.len()]
    } else {
        Color::WHITE
    }
}

/// A shelf of boxed toys, of `assortment`: a few kinds of box, each kind in
/// a row of its own, standing upright, their fronts out.
fn boxed(mesh: &mut MeshBuilder, shelf: &Shelf, n: u32, assortment: &Assortment) {
    let mut s = shelf.start;
    let mut kind = n.wrapping_mul(977);
    loop {
        kind += 1;
        let r = |k: u32| pick(kind, k);
        let design = assortment.designs
            [(r(0) * assortment.designs.len() as f32) as usize % assortment.designs.len()];
        let mut size = Vec3::new(
            between(assortment.width, r(1)),
            shelf.room * between(assortment.tall, r(2)),
            shelf.run.depth * between(assortment.deep, r(3)),
        );
        // (Their pictures no more than a little out of shape.)
        size.x = size.x.clamp(0.6 * size.y, 1.05 * size.y);
        let tint = tint_of(design, r(4));
        let facings = assortment.facings.0
            + (r(5) * (assortment.facings.1 - assortment.facings.0 + 1) as f32) as u32;
        for facing in 0..facings {
            if s + size.x > shelf.end {
                return;
            }
            let r = |k: u32| pick(kind, 16 + facing * 4 + k);
            if r(0) >= assortment.sold_out {
                shelf_box(
                    mesh,
                    &shelf.run,
                    (s + size.x / 2.0, 0.3 + 0.6 * r(1) * r(1), shelf.floor),
                    size,
                    0.07 * (r(2) - 0.5),
                    Faces::of(design),
                    tint,
                    |back, up| shelf.light(back, up),
                );
            }
            s += size.x + 0.16;
        }
        s += 0.4 + 0.6 * r(6);
    }
}

/// A shelf of jigsaws and board games, lying flat in piles, a pile of each,
/// a little askew; their edges out, their names along them, their lids on
/// top.
fn piles(mesh: &mut MeshBuilder, shelf: &Shelf, n: u32) {
    const GAMES: [u32; 7] = [JIGSAW_BOX, GAME_BOX, WHITE_BOX, 20, 21, 29, 31];
    let mut s = shelf.start;
    let mut pile = n.wrapping_mul(613);
    loop {
        pile += 1;
        let r = |k: u32| pick(pile, k);
        let width = between((4.5, 6.6), r(0));
        if s + width > shelf.end {
            return;
        }
        let deep = (width * between((1.0, 1.3), r(1))).min(shelf.run.depth * 0.88);
        let thick = between((0.6, 1.15), r(2));
        let count = ((shelf.room * between((0.45, 0.95), r(3))) / thick)
            .floor()
            .max(1.0) as u32;
        let design = GAMES[(r(4) * GAMES.len() as f32) as usize % GAMES.len()];
        let tint = tint_of(design, r(5));
        let faces = Faces::of(design);
        let faces = Faces {
            // Its edge: the band with its name, at the top of its picture.
            front: (
                faces.front.0 + faces.front.1 * Vec2::new(0.0, 0.03),
                faces.front.1 * Vec2::new(1.0, 0.18),
            ),
            top: faces.front,
            ..faces
        };
        for level in 0..count {
            let r = |k: u32| pick(pile, 16 + level * 4 + k);
            shelf_box(
                mesh,
                &shelf.run,
                (
                    s + width / 2.0 + 0.3 * (r(0) - 0.5),
                    0.4 + 0.4 * r(1),
                    shelf.floor + level as f32 * thick,
                ),
                Vec3::new(width, thick * 0.97, deep),
                0.1 * (r(2) - 0.5),
                faces,
                tint,
                |back, up| shelf.light(back, up),
            );
        }
        s += width + 0.5 + 0.8 * r(6);
    }
}

/// The colours of soft toys: brown, honey, white, pink, blue, grey,
/// yellow.
pub const PLUSHES: [Color; 7] = [
    Color::srgb(0.44, 0.26, 0.14),
    Color::srgb(0.74, 0.52, 0.29),
    Color::srgb(0.88, 0.85, 0.8),
    Color::srgb(0.9, 0.5, 0.64),
    Color::srgb(0.42, 0.6, 0.86),
    Color::srgb(0.5, 0.5, 0.54),
    Color::srgb(0.93, 0.74, 0.3),
];

/// A smooth ball about `center`, `size` metres each way out, turned `turn`,
/// in rings and segments as `detail` says, each corner painted by `paint`
/// (from the way it faces, in the ball's own frame).
pub fn orb(
    mesh: &mut MeshBuilder,
    center: Vec3,
    size: Vec3,
    turn: Quat,
    (rings, segments): (usize, usize),
    paint: impl Fn(Vec3) -> Color,
) {
    mesh.sheet((segments, rings), |segment, ring| {
        let polar = PI * (1.0 - ring as f32 / rings as f32);
        let round = TAU * segment as f32 / segments as f32;
        let out = Vec3::new(
            polar.sin() * round.cos(),
            polar.cos(),
            polar.sin() * round.sin(),
        );
        (
            center + turn * (out * size),
            (turn * (out / size)).normalize(),
            Vec2::ZERO,
            paint(out),
        )
    });
}

/// A soft toy sitting on `base`, looking the way of its frame's -z turned
/// `yaw`, `scale` times 3.6 m tall (to the tips of its ears, a rabbit, 4.7):
/// a body, a head with its muzzle, nose and eyes, ears, arms and legs, in
/// `color`, as dark as `light` says; `fine` close to, or in few faces.
pub fn soft_toy(
    mesh: &mut MeshBuilder,
    base: Vec3,
    yaw: f32,
    scale: f32,
    (color, rabbit): (Color, bool),
    fine: bool,
    light: impl Fn(f32) -> f32,
) {
    let turn = Quat::from_rotation_y(yaw);
    let mut part = |at: Vec3, size: Vec3, tilt: f32, color: Color, stuff: f32, few: usize| {
        let detail = if fine { (12, 18) } else { (few, few + 2) };
        let shade = light(at.y * scale);
        orb(
            mesh,
            base + turn * (at * scale),
            size * scale,
            turn * Quat::from_rotation_z(tilt),
            detail,
            |_| shaded(color, stuff, shade),
        );
    };
    let pale = color.mix(&Color::WHITE, 0.45);
    let dark = Color::srgb(0.03, 0.025, 0.02);
    part(
        Vec3::new(0.0, 1.05, 0.0),
        Vec3::new(1.0, 1.05, 0.9),
        0.0,
        color,
        PLUSH,
        5,
    );
    part(
        Vec3::new(0.0, 1.0, -0.28),
        Vec3::new(0.68, 0.74, 0.7),
        0.0,
        pale,
        PLUSH,
        3,
    );
    part(
        Vec3::new(0.0, 2.6, -0.05),
        Vec3::new(0.9, 0.8, 0.8),
        0.0,
        color,
        PLUSH,
        5,
    );
    part(
        Vec3::new(0.0, 2.4, -0.68),
        Vec3::new(0.38, 0.3, 0.32),
        0.0,
        pale,
        PLUSH,
        3,
    );
    for side in [-1.0_f32, 1.0] {
        // Its legs out before it, its soles showing; its arms at its sides.
        part(
            Vec3::new(0.62 * side, 0.34, -0.85),
            Vec3::new(0.36, 0.36, 0.62),
            0.0,
            color,
            PLUSH,
            3,
        );
        part(
            Vec3::new(0.98 * side, 1.35, -0.3),
            Vec3::new(0.3, 0.68, 0.32),
            0.45 * side,
            color,
            PLUSH,
            3,
        );
        if rabbit {
            part(
                Vec3::new(0.36 * side, 3.85, 0.0),
                Vec3::new(0.2, 0.85, 0.14),
                -0.14 * side,
                color,
                PLUSH,
                3,
            );
        } else {
            part(
                Vec3::new(0.66 * side, 3.2, 0.0),
                Vec3::new(0.34, 0.34, 0.2),
                0.0,
                color,
                PLUSH,
                3,
            );
        }
        if fine {
            part(
                Vec3::new(0.34 * side, 2.75, -0.76),
                Vec3::splat(0.1),
                0.0,
                dark,
                1.0,
                4,
            );
            part(
                Vec3::new(0.62 * side, 0.34, -1.4),
                Vec3::new(0.25, 0.25, 0.1),
                0.0,
                pale,
                PLUSH,
                3,
            );
        }
    }
    if fine {
        part(
            Vec3::new(0.0, 2.52, -1.0),
            Vec3::new(0.14, 0.1, 0.08),
            0.0,
            dark,
            1.0,
            4,
        );
        // A bow under its chin.
        let red = Color::srgb(0.75, 0.08, 0.08);
        for side in [-1.0, 1.0] {
            part(
                Vec3::new(0.34 * side, 1.92, -0.78),
                Vec3::new(0.3, 0.2, 0.1),
                0.3 * side,
                red,
                PLUSH,
                3,
            );
        }
        part(
            Vec3::new(0.0, 1.92, -0.84),
            Vec3::splat(0.12),
            0.0,
            red,
            PLUSH,
            3,
        );
    }
}

/// A shelf of soft toys sitting in a row, facing out, each a little turned:
/// bears and rabbits, as big as the shelf has room for.
fn plush(mesh: &mut MeshBuilder, shelf: &Shelf, n: u32) {
    let mut s = shelf.start;
    let mut toy = n.wrapping_mul(389);
    loop {
        toy += 1;
        let r = |k: u32| pick(toy, k);
        let rabbit = r(2) < 0.35;
        let tall = if rabbit { 4.7 } else { 3.6 };
        let scale = (shelf.room * 0.92 / tall).min(1.4) * between((0.85, 1.0), r(0));
        let width = 2.5 * scale;
        if s + width > shelf.end {
            return;
        }
        let color = PLUSHES[(r(1) * PLUSHES.len() as f32) as usize % PLUSHES.len()];
        let back = shelf.run.depth * 0.4;
        let base = shelf.run.at(s + width / 2.0, back, shelf.floor);
        soft_toy(
            mesh,
            base,
            shelf.run.yaw + 0.5 * (r(3) - 0.5),
            scale,
            (color, rabbit),
            false,
            |up| shelf.light(back, shelf.floor + up),
        );
        s += width + 0.3 + 0.4 * r(4);
    }
}

/// The colours of balls.
pub const BALLS: [Color; 6] = [
    Color::srgb(0.8, 0.08, 0.06),
    Color::srgb(0.08, 0.32, 0.8),
    Color::srgb(0.95, 0.68, 0.06),
    Color::srgb(0.1, 0.55, 0.2),
    Color::srgb(0.92, 0.36, 0.05),
    Color::srgb(0.55, 0.2, 0.74),
];

/// A ball's paint: plain `color`, banded white round its middle, or a
/// beach ball's segments, white between.
pub fn ball_paint(color: Color, kind: u32) -> impl Fn(Vec3) -> Color {
    let white = Color::srgb(0.93, 0.92, 0.88);
    move |normal: Vec3| match kind % 3 {
        1 if normal.y.abs() < 0.3 => white,
        0 | 1 => color,
        _ => {
            let segment = ((normal.z.atan2(normal.x) / TAU + 1.0) * 6.0).floor() as u32;
            if segment.is_multiple_of(2) {
                color
            } else {
                white
            }
        }
    }
}

/// One of `colors`, as `pick` (0 to 1) says.
pub fn one_of(colors: &[Color], pick: f32) -> Color {
    colors[(pick * colors.len() as f32) as usize % colors.len()]
}

/// A shelf of balls in a row, as big as the shelf has room for.
fn balls(mesh: &mut MeshBuilder, shelf: &Shelf, n: u32) {
    let radius = (shelf.room * 0.45).min(2.2);
    let mut s = shelf.start;
    let mut ball = n.wrapping_mul(211);
    while s + 2.0 * radius <= shelf.end {
        ball += 1;
        let r = |k: u32| pick(ball, k);
        let paint = ball_paint(one_of(&BALLS, r(0)), (r(2) * 3.0) as u32);
        let back = shelf.run.depth * 0.45;
        let center = shelf.run.at(s + radius, back, shelf.floor + radius);
        orb(
            mesh,
            center,
            Vec3::splat(radius),
            Quat::from_rotation_y(TAU * r(1)),
            (5, 10),
            |out| {
                let up = shelf.floor + radius * (1.0 + out.y);
                shaded(paint(out), 1.0, shelf.light(back, up))
            },
        );
        s += 2.0 * radius + 0.3 + 0.3 * r(3);
    }
}

/// A wire cage on the plinth, full of balls heaped in it: their front row
/// and top, as much as is seen.
fn cage(mesh: &mut MeshBuilder, shelf: &Shelf, n: u32) {
    const RADIUS: f32 = 1.45;
    let run = &shelf.run;
    let (back, front) = (run.depth - 1.0, 0.4);
    let (low, high) = (shelf.floor, shelf.floor + shelf.room * 0.85);
    let along = (shelf.end - shelf.start) / 2.0;
    let middle = (shelf.start + shelf.end) / 2.0;
    // Its rims, round the bottom and the top, and its bars, round its
    // sides.
    for up in [low + 0.1, (low + high) / 2.0, high] {
        for (a, b) in [
            ((shelf.start, front), (shelf.end, front)),
            ((shelf.start, back), (shelf.end, back)),
            ((shelf.start, front), (shelf.start, back)),
            ((shelf.end, front), (shelf.end, back)),
        ] {
            mesh.beam(
                run.at(a.0, a.1, up),
                run.at(b.0, b.1, up),
                0.15,
                0.15,
                CHROME,
            );
        }
    }
    let bars = (along / 1.0).floor() as u32;
    for k in 0..=bars {
        let s = middle - along + 2.0 * along * k as f32 / bars as f32;
        mesh.beam(
            run.at(s, front, low),
            run.at(s, front, high),
            0.1,
            0.1,
            CHROME,
        );
    }
    // The balls: a row along its front up to its top, and one along its top
    // behind it.
    let across = ((2.0 * along) / (2.0 * RADIUS + 0.1)).floor() as u32;
    let layers = ((high - low - 2.0 * RADIUS) / (1.9 * RADIUS))
        .floor()
        .max(0.0) as u32
        + 1;
    let rows = ((back - front) / (2.0 * RADIUS)).floor().max(1.0) as u32;
    for k in 0..across {
        for (level, depth) in (0..layers)
            .map(|level| (level, 0))
            .chain((1..rows).map(|depth| (layers - 1, depth)))
        {
            let m = n.wrapping_add(k * 31 + level * 7 + depth * 3);
            let r = |j: u32| pick(m, j);
            let deep = front + RADIUS + 0.1 + depth as f32 * 2.0 * RADIUS;
            let up = low + RADIUS + level as f32 * 1.9 * RADIUS;
            let s = shelf.start + RADIUS + 0.1 + k as f32 * (2.0 * RADIUS + 0.1) + 0.3 * r(0);
            let color = shaded(one_of(&BALLS, r(1)), 1.0, shelf.light(deep, up));
            orb(
                mesh,
                run.at(s, deep, up),
                Vec3::splat(RADIUS),
                Quat::from_rotation_y(TAU * r(2)),
                (4, 7),
                |_| color,
            );
        }
    }
}

/// The pegboard of a bay over its first shelf: rows of hooks off it, small
/// toys hanging on them in blister packs, two to a hook, but for a few
/// hooks left empty.
fn pegs(mesh: &mut MeshBuilder, shelf: &Shelf, n: u32) {
    const PACKS: [u32; 12] = [1, 2, 7, 18, 19, 20, 21, 24, 28, 29, 30, 31];
    const ROW: f32 = 4.6;
    const COLUMN: f32 = 3.0;
    let run = &shelf.run;
    let columns = ((shelf.end - shelf.start) / COLUMN).floor().max(1.0) as u32;
    let rows = ((shelf.room - 1.0) / ROW).floor().max(1.0) as u32;
    let wall = run.depth - 0.8;
    for row in 0..rows {
        let up = shelf.floor + shelf.room - 0.6 - row as f32 * ROW;
        for column in 0..columns {
            let s =
                shelf.start + (column as f32 + 0.5) * (shelf.end - shelf.start) / columns as f32;
            // (The same pack down two hooks side by side.)
            let m = n.wrapping_add(row * 37 + column);
            let r = |k: u32| pick(m, k);
            mesh.beam(
                run.at(s, wall, up),
                run.at(s, wall - 3.4, up),
                0.14,
                0.14,
                CHROME,
            );
            if r(0) < 0.1 {
                continue;
            }
            let kind = pick(n.wrapping_add(row * 37 + column / 2), 1);
            let design = PACKS[(kind * PACKS.len() as f32) as usize % PACKS.len()];
            for pack in 0..2 {
                shelf_box(
                    mesh,
                    run,
                    (s, wall - 3.2 + pack as f32 * 0.9, up - 4.0),
                    Vec3::new(2.5, 3.8, 0.25),
                    0.08 * (r(2 + pack) - 0.5),
                    Faces::of(design),
                    Color::WHITE,
                    |back, up| shelf.light(0.6 * back, up),
                );
            }
        }
    }
}

/// A window: one great thing on a stand against a back lit from behind.
fn window(mesh: &mut MeshBuilder, shelf: &Shelf, n: u32) {
    let run = &shelf.run;
    let r = |k: u32| pick(n, k);
    let (middle, wide) = ((shelf.start + shelf.end) / 2.0, shelf.end - shelf.start);
    let deep = run.depth - 1.2;
    // Its back: light, brightest low down, in a colour that goes with what
    // stands before it; ribs across it.
    let color = one_of(
        &[
            Color::srgb(0.3, 0.62, 0.86),
            Color::srgb(0.92, 0.5, 0.24),
            Color::srgb(0.62, 0.36, 0.8),
            Color::srgb(0.24, 0.66, 0.5),
        ],
        r(0),
    );
    let at = |s: f32, up: f32, light: f32| {
        (run.at(s, deep, up), Vec2::ZERO, shaded(color, LIGHT, light))
    };
    let (low, high) = (shelf.floor, shelf.floor + shelf.room);
    mesh.shaded_quad(
        [
            at(shelf.start, low, 0.62),
            at(shelf.end, low, 0.62),
            at(shelf.end, high, 0.12),
            at(shelf.start, high, 0.12),
        ],
        run.inward.extend(0.0).xzy(),
    );
    for k in 1..8 {
        let s = shelf.start + wide * k as f32 / 8.0;
        mesh.beam(
            run.at(s, deep - 0.2, low),
            run.at(s, deep - 0.2, high),
            0.25,
            0.3,
            MAPLE,
        );
    }
    let stand = 0.11 * shelf.room;
    let foot = run.at(middle, run.depth * 0.46, low);
    let round = Vec3::new(wide * 0.36, stand / 2.0, run.depth * 0.42);
    cuboid(
        mesh,
        foot + Vec3::Y * stand / 2.0,
        round,
        run.yaw,
        kit::of(0.9, 0.89, 0.86, PAINT),
    );
    let on = foot + Vec3::Y * stand;
    let room = shelf.room - stand;
    match (r(1) * 3.0) as u32 {
        0 => {
            let rabbit = r(2) < 0.4;
            let tall = if rabbit { 4.7 } else { 3.6 };
            let scale = (0.74 * room / tall).min(run.depth / 1.9);
            soft_toy(
                mesh,
                on,
                run.yaw,
                scale,
                (one_of(&PLUSHES, r(3)), rabbit),
                true,
                |_| 1.0,
            );
        }
        1 => {
            // Balls heaped in a pyramid.
            let radius = (0.11 * room).min(0.12 * wide);
            for level in 0..4_u32 {
                for k in 0..4 - level {
                    let s = middle + (k as f32 - (3 - level) as f32 / 2.0) * 2.0 * radius;
                    let up = low + stand + radius + level as f32 * 1.74 * radius;
                    let kind = level * 5 + k;
                    let paint = ball_paint(one_of(&BALLS, pick(n, 20 + kind)), kind);
                    orb(
                        mesh,
                        run.at(s, run.depth * 0.42, up),
                        Vec3::splat(radius),
                        Quat::from_rotation_y(TAU * pick(n, 40 + kind)),
                        (12, 24),
                        paint,
                    );
                }
            }
        }
        _ => {
            // The toy of the season: its great box, and small ones by it.
            const SEASON: [u32; 5] = [0, 2, 3, 18, 5];
            let design = SEASON[(r(2) * 5.0) as usize % 5];
            let tall = 0.7 * room;
            let mut put = |s: f32, back: f32, up: f32, tall: f32, turn: f32| {
                shelf_box(
                    mesh,
                    run,
                    (s, back, up),
                    Vec3::new(tall / 1.5, tall, (tall * 0.4).min(run.depth * 0.6)),
                    turn,
                    Faces::of(design),
                    Color::WHITE,
                    |_, _| 1.0,
                );
            };
            put(middle, run.depth * 0.3, low + stand, tall, 0.0);
            for side in [-1.0, 1.0] {
                for (k, small) in [0.34, 0.24].into_iter().enumerate() {
                    let s = middle + side * (0.24 + 0.14 * k as f32) * wide;
                    let up = if k == 0 { low + stand } else { low };
                    put(s, run.depth * 0.12, up, small * tall, -0.18 * side);
                }
            }
        }
    }
}

/// A tall shelving unit: shelves of toys on both its long sides, back to
/// back, under its top.
pub fn shelving_unit(shop: &mut Shop, furniture: &Furniture, seed: u32) {
    let half = furniture.size / 2.0;
    // Along its longer side.
    let (length, across) = if half.x > half.y {
        (Vec2::new(half.x, 0.0), Vec2::new(0.0, half.y))
    } else {
        (Vec2::new(0.0, half.y), Vec2::new(half.x, 0.0))
    };
    for side in [1.0, -1.0] {
        let front = |s: f32| furniture.world(across * side + length * s);
        let inward = (furniture.world(across * side) - furniture.center).normalize_or_zero();
        shelf_run(
            shop,
            Run::new(
                front(-1.0),
                front(1.0),
                inward,
                across.length(),
                furniture.top,
            ),
            seed * 7919 + if side > 0.0 { 0 } else { 500 },
            false,
        );
    }
    // Its top, under the road's deck.
    cuboid(
        shop.at(furniture.center),
        Vec3::new(
            furniture.center.x,
            y(furniture.top - 0.3),
            furniture.center.y,
        ),
        Vec3::new(half.x, 0.3, half.y),
        furniture.heading,
        furniture.color,
    );
}

#[cfg(test)]
mod tests {
    use super::super::FurnitureKind;
    use super::super::tests::stores;
    use super::*;

    #[test]
    fn the_shelves_change_department_from_bay_to_bay() {
        crate::game::register();
        // No two bays side by side alike, and every department somewhere
        // round the walls.
        let mut seen = Vec::new();
        for (name, store, _) in stores() {
            for (k, (from, to, _)) in wall_runs(store).into_iter().enumerate() {
                let departments = departments(k as u32 * 1000, bays(from.distance(to)));
                assert!(
                    departments.windows(2).all(|pair| pair[0] != pair[1]),
                    "{name}: {departments:?}"
                );
                seen.extend(departments);
            }
        }
        for (department, _) in DEPARTMENTS {
            assert!(seen.contains(&department), "{department:?}");
        }
    }

    #[test]
    fn every_department_s_boards_leave_room_for_toys() {
        crate::game::register();
        for (_, store, _) in stores() {
            let heights = std::iter::once(WALL_SHELF_HEIGHT).chain(
                store
                    .furniture
                    .iter()
                    .filter(|furniture| furniture.kind == FurnitureKind::Shelves)
                    .map(|furniture| furniture.top),
            );
            for height in heights {
                for (department, _) in DEPARTMENTS {
                    let boards = department.boards(height);
                    assert!(*boards.last().unwrap() <= height, "{department:?}");
                    let mut floor = PLINTH;
                    for &up in &boards {
                        assert!(
                            up - 0.6 - floor >= 4.0,
                            "{department:?} {height} m tall: {boards:?}"
                        );
                        floor = up;
                    }
                }
            }
        }
    }

    #[test]
    fn the_shelves_leave_the_shop_s_glass_clear() {
        crate::game::register();
        for (name, store, _) in stores() {
            let Some(entrance) = &store.entrance else {
                continue;
            };
            let south = store.room.1.y - WALL_SHELF_DEPTH;
            let along_south = wall_runs(store)
                .into_iter()
                .filter(|(from, to, _)| from.y == south && to.y == south);
            for (from, to, _) in along_south {
                let (low, high) = (from.x.min(to.x), from.x.max(to.x));
                assert!(
                    high < entrance.from || low > entrance.to,
                    "{name}: shelves from {low} to {high} in front of the glass"
                );
            }
        }
    }
}
