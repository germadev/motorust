//! The shapes Tokio de Noche's buildings come in: what an office tower is
//! drawn as over its shops, so that no two of those side by side are the same
//! block at another height; and the flats of the back streets.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use motorust_engine::world::quads::MeshBuilder;

use super::blocks::walls_of;
use super::kit::*;

/// What a wall is faced with, as `tokyo.wgsl` tells it apart by how far
/// along it its coordinates begin: a thousand metres for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    /// Panes of glass, floor over floor, as every tower was.
    Panes,
    /// Ribs from its foot to its top, and glass between them.
    Ribs,
    /// Bands of windows, all the way round.
    Bands,
    /// Small windows in stone.
    Holes,
    /// Dark glass under a net of light.
    Net,
    /// Tall floors, all of them lit.
    Halls,
}

impl Facing {
    pub const ALL: [Self; 6] = [
        Self::Panes,
        Self::Ribs,
        Self::Bands,
        Self::Holes,
        Self::Net,
        Self::Halls,
    ];

    /// Where its walls' coordinates begin (m).
    pub fn from(self) -> f32 {
        // (Two metres on, for no rounding to take the first for another's.)
        1000.0 * Self::ALL.iter().position(|one| *one == self).unwrap_or(0) as f32 + 2.0
    }

    /// The colours of its walls.
    pub fn colors(self) -> &'static [(f32, f32, f32)] {
        match self {
            Self::Panes => &[
                (0.1, 0.12, 0.15),
                (0.3, 0.3, 0.32),
                (0.16, 0.13, 0.11),
                (0.08, 0.1, 0.12),
                (0.2, 0.22, 0.26),
            ],
            Self::Ribs => &[
                (0.62, 0.6, 0.55),
                (0.5, 0.42, 0.34),
                (0.34, 0.36, 0.4),
                (0.7, 0.7, 0.68),
            ],
            Self::Bands => &[
                (0.66, 0.66, 0.64),
                (0.42, 0.24, 0.17),
                (0.5, 0.47, 0.4),
                (0.24, 0.28, 0.33),
            ],
            Self::Holes => &[
                (0.56, 0.5, 0.41),
                (0.4, 0.2, 0.14),
                (0.62, 0.59, 0.54),
                (0.3, 0.29, 0.28),
            ],
            // (Its net's own colour.)
            Self::Net => &[
                (0.25, 0.6, 1.0),
                (1.0, 0.55, 0.2),
                (0.75, 0.8, 1.0),
                (0.3, 0.95, 0.75),
                (0.75, 0.35, 1.0),
            ],
            Self::Halls => &[(0.12, 0.12, 0.13), (0.3, 0.27, 0.22), (0.2, 0.25, 0.28)],
        }
    }
}

/// How a tower goes up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Straight up, or stepping in.
    Steps,
    /// Round, widest a third of the way up.
    Cocoon,
    /// Turning as it goes up.
    Twist,
    /// Its corners cut, narrower and narrower.
    Taper,
    /// Two towers on one foot.
    Twins,
    /// Boxes on one another, none quite over the one below.
    Stack,
    /// A sheet of glass and, behind it, what its lifts go up in.
    Sheet,
    /// A great gate: two legs, and floors from one to the other at the top.
    Arch,
    /// Its street side leaning back from half-way up.
    Lean,
}

impl Form {
    /// What stands `tall` metres high is, as `random` has it: only what is
    /// tall enough shows what the odd ones are.
    pub fn of(tall: f32, random: f32) -> Self {
        let some: &[Self] = if tall > 62.0 {
            &[
                Self::Steps,
                Self::Cocoon,
                Self::Twist,
                Self::Taper,
                Self::Twins,
                Self::Stack,
                Self::Sheet,
                Self::Arch,
                Self::Taper,
                Self::Lean,
            ]
        } else if tall > 34.0 {
            &[
                Self::Steps,
                Self::Cocoon,
                Self::Stack,
                Self::Sheet,
                Self::Lean,
                Self::Taper,
                Self::Arch,
            ]
        } else {
            &[Self::Steps, Self::Stack, Self::Sheet, Self::Lean]
        };
        some[((random * some.len() as f32) as usize).min(some.len() - 1)]
    }
}

/// A ring of a tower's: how high, how far out each way, how far turned.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub up: f32,
    pub out: Vec2,
    pub turn: f32,
}

/// The outline of what [`loft`] draws, in shares of how far out it goes.
#[derive(Clone, Copy, Debug)]
pub enum Outline {
    /// So many sides, all alike.
    Round(usize),
    /// Four sides, this share of each cut off at its corners.
    Cut(f32),
}

impl Outline {
    fn points(self) -> Vec<Vec2> {
        match self {
            Self::Round(sides) => (0..sides)
                .map(|k| Vec2::from_angle(-TAU * (k as f32 + 0.5) / sides as f32))
                .collect(),
            Self::Cut(off) => {
                let near = 1.0 - off;
                [
                    (-near, 1.0),
                    (near, 1.0),
                    (1.0, near),
                    (1.0, -near),
                    (near, -1.0),
                    (-near, -1.0),
                    (-1.0, -near),
                    (-1.0, near),
                ]
                .map(|(x, z)| Vec2::new(x, z))
                .to_vec()
            }
        }
    }
}

/// Walls through `rings`, one over another, round `middle`, and a roof on
/// the last.
pub fn loft(
    mesh: &mut MeshBuilder,
    middle: Vec2,
    rings: &[Ring],
    outline: Outline,
    (wall, from): (Color, f32),
) {
    let points = outline.points();
    let on = |ring: &Ring, k: usize| {
        let at = middle + Vec2::from_angle(ring.turn).rotate(points[k % points.len()] * ring.out);
        Vec3::new(at.x, ring.up, at.y)
    };
    let foot = rings[0].up;
    for k in 0..points.len() {
        // (As long as at its widest, all the way up: its windows in line.)
        let long = |k: usize| {
            (rings.iter())
                .map(|ring| on(ring, k).distance(on(ring, k + 1)))
                .fold(0.0, f32::max)
        };
        let before: f32 = (0..k).map(long).sum();
        let (a, b) = (from + before, from + before + long(k));
        for pair in rings.windows(2) {
            let corners = [
                (on(&pair[0], k), Vec2::new(a, pair[0].up - foot)),
                (on(&pair[0], k + 1), Vec2::new(b, pair[0].up - foot)),
                (on(&pair[1], k + 1), Vec2::new(b, pair[1].up - foot)),
                (on(&pair[1], k), Vec2::new(a, pair[1].up - foot)),
            ];
            let along = corners[1].0 - corners[0].0;
            let facing = along.cross(corners[3].0 - corners[0].0);
            mesh.quad(corners, facing.normalize_or(Vec3::Z), wall);
        }
    }
    let top = &rings[rings.len() - 1];
    let tip = Vec3::new(middle.x, top.up, middle.y);
    for k in 0..points.len() {
        let told = [on(top, k), on(top, k + 1), tip].map(|at| (at, at.xz()));
        mesh.triangle(told, Vec3::Y, ROOF);
    }
}

/// A tower's walls over its foot, from `low` to `high`, within `half` metres
/// each way: what its roof is like, for what stands on it (its middle, how
/// far it goes each way and how high it is). What is round or turns is so in
/// fewer steps unless it is seen from `close` by.
pub fn tower(
    mesh: &mut MeshBuilder,
    form: Form,
    half: Vec2,
    (low, high): (f32, f32),
    (color, facing): (Color, Facing),
    close: bool,
    random: impl Fn(u32) -> f32,
) -> (Vec2, Vec2, f32) {
    let tall = high - low;
    let from = facing.from();
    let mut boxed = |low: Vec3, high: Vec3| walls_of(mesh, low, high, (color, from), ROOF);
    match form {
        Form::Steps => {
            let steps = 1 + (random(1) * 2.99) as u32;
            let (mut out, mut foot) = (half, low);
            for k in 0..steps {
                let share = (k + 1) as f32 / steps as f32;
                let to = if k + 1 == steps {
                    high
                } else {
                    low + tall * share * (0.9 + 0.15 * random(2 + k))
                };
                boxed(Vec3::new(-out.x, foot, -out.y), Vec3::new(out.x, to, out.y));
                foot = to;
                if k + 1 < steps {
                    out *= 0.76 + 0.16 * random(6 + k);
                }
            }
            (Vec2::ZERO, out, high)
        }
        Form::Stack => {
            let count = 2 + (tall / 16.0).min(3.0) as u32;
            let mut roof = (Vec2::ZERO, half);
            for k in 0..count {
                let out =
                    half * Vec2::new(0.74 + 0.16 * random(2 + k), 0.76 + 0.14 * random(12 + k));
                let room = half - out;
                let way = Vec2::new(random(22 + k), random(32 + k)) * 2.0 - 1.0;
                // (Each as far off to one side as it may, the next to the
                // other.)
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let at = room * Vec2::new(side, way.y);
                let [a, b] = [k, k + 1].map(|k| low + tall * k as f32 / count as f32);
                boxed(
                    Vec3::new(at.x - out.x, a, at.y - out.y),
                    // (A joint between one and the next.)
                    Vec3::new(
                        at.x + out.x,
                        b - if k + 1 == count { 0.0 } else { 0.9 },
                        at.y + out.y,
                    ),
                );
                roof = (at, out);
            }
            let core = 0.5 * half;
            walls_of(
                mesh,
                Vec3::new(-core.x, low, -core.y),
                Vec3::new(core.x, high - 1.0, core.y),
                (DARK, 0.0),
                ROOF,
            );
            (roof.0, roof.1, high)
        }
        Form::Twins => {
            let foot = low + 0.24 * tall;
            boxed(
                Vec3::new(-half.x, low, -half.y),
                Vec3::new(half.x, foot, half.y),
            );
            let out = half * Vec2::new(0.36, 0.8);
            for (side, up) in [(-1.0, high), (1.0, high - 0.1 * tall * random(3))] {
                let at = side * (half.x - out.x);
                boxed(
                    Vec3::new(at - out.x, foot, -out.y),
                    Vec3::new(at + out.x, up, out.y),
                );
            }
            // The way from one to the other.
            let up = low + 0.68 * tall;
            let size = Vec3::new(half.x, 3.4, 0.7 * half.y);
            slab(
                mesh,
                Transform::from_xyz(0.0, up, 0.0),
                size,
                of(0.75, 0.86, 1.0, PANES),
            );
            (Vec2::new(out.x - half.x, 0.0), out, high)
        }
        Form::Arch => {
            let leg = 0.3 * half.x;
            let lintel = low + 0.72 * tall;
            for side in [-1.0, 1.0] {
                let at = side * (half.x - leg);
                boxed(
                    Vec3::new(at - leg, low, -half.y),
                    Vec3::new(at + leg, lintel, half.y),
                );
            }
            boxed(
                Vec3::new(-half.x, lintel, -half.y),
                Vec3::new(half.x, high, half.y),
            );
            // Under it, lit.
            let under = Transform::from_xyz(0.0, lintel - 0.1, 0.0);
            let size = Vec3::new(2.0 * (half.x - 2.0 * leg), 0.2, 1.7 * half.y);
            slab(mesh, under, size, of(1.0, 0.8, 0.5, LIGHT));
            (Vec2::ZERO, half, high)
        }
        Form::Sheet => {
            let back = 0.36 * half.y;
            boxed(
                Vec3::new(-half.x, low, -back),
                Vec3::new(half.x, high, half.y),
            );
            // What its lifts go up in, a line of light up it.
            let side = if random(3) < 0.5 { -1.0 } else { 1.0 };
            let core = Vec2::new(0.4 * half.x, half.y - back);
            let at = Vec2::new(side * 0.5 * half.x, -back - 0.5 * core.y);
            let up = high + 4.0 + 5.0 * random(4);
            walls_of(
                mesh,
                Vec3::new(at.x - 0.5 * core.x, low, -half.y),
                Vec3::new(at.x + 0.5 * core.x, up, -back + 0.6),
                (CONCRETE, 0.0),
                ROOF,
            );
            let line =
                Transform::from_xyz(at.x + side * (0.5 * core.x + 0.06), 0.5 * (low + up), at.y);
            slab(mesh, line, Vec3::new(0.12, 0.9 * (up - low), 0.5), LAMP);
            (
                Vec2::new(0.0, 0.5 * (half.y - back)),
                Vec2::new(half.x, 0.6 * half.y),
                high,
            )
        }
        Form::Cocoon => {
            let (rings, sides) = if close { (9, 18) } else { (7, 12) };
            let rings: Vec<Ring> = (0..=rings)
                .map(|k| {
                    let up = k as f32 / rings as f32;
                    let wide = 1.0 - 1.25 * (up - 0.34).powi(2) - 0.55 * up.powi(8);
                    Ring {
                        up: low + tall * up,
                        out: half * wide,
                        turn: 0.0,
                    }
                })
                .collect();
            loft(
                mesh,
                Vec2::ZERO,
                &rings,
                Outline::Round(sides),
                (color, from),
            );
            (Vec2::ZERO, 0.6 * rings[rings.len() - 1].out, high)
        }
        Form::Twist => {
            let turned = if random(3) < 0.5 { -1.0 } else { 1.0 } * (0.24 + 0.2 * random(4)) * PI;
            // (Its corners stay on its lot as it turns.)
            let least = half.min_element();
            let out = Vec2::splat(0.86 * least).lerp(half * 0.8, 0.3);
            let rings = if close { 12 } else { 8 };
            let rings: Vec<Ring> = (0..=rings)
                .map(|k| {
                    let up = k as f32 / rings as f32;
                    Ring {
                        up: low + tall * up,
                        out: out * (1.0 - 0.16 * up),
                        turn: turned * up,
                    }
                })
                .collect();
            loft(mesh, Vec2::ZERO, &rings, Outline::Cut(0.14), (color, from));
            (Vec2::ZERO, 0.55 * out, high)
        }
        Form::Taper => {
            let top = 0.42 + 0.3 * random(3);
            let ring = |up: f32, out: f32| Ring {
                up: low + tall * up,
                out: half * out,
                turn: 0.0,
            };
            let rings = [
                ring(0.0, 1.0),
                ring(0.5, 0.5 + 0.5 * top + 0.08),
                ring(1.0, top),
            ];
            loft(mesh, Vec2::ZERO, &rings, Outline::Cut(0.2), (color, from));
            (Vec2::ZERO, 0.8 * half * top, high)
        }
        Form::Lean => {
            let bend = low + tall * (0.4 + 0.2 * random(3));
            let back = half.y * (0.1 - 0.7 * random(4)).min(0.0);
            boxed(
                Vec3::new(-half.x, low, -half.y),
                Vec3::new(half.x, bend, half.y),
            );
            // From there on, its front leans back.
            let (a, b) = (from, from + 2.0 * half.x);
            let on = |x: f32, y: f32, z: f32, u: f32| (Vec3::new(x, y, z), Vec2::new(u, y - low));
            let front = [
                on(-half.x, bend, half.y, a),
                on(half.x, bend, half.y, b),
                on(half.x, high, back, b),
                on(-half.x, high, back, a),
            ];
            let out = Vec3::new(0.0, half.y - back, high - bend).normalize();
            mesh.quad(front, out, color);
            let rear = [
                on(half.x, bend, -half.y, a),
                on(-half.x, bend, -half.y, b),
                on(-half.x, high, -half.y, b),
                on(half.x, high, -half.y, a),
            ];
            mesh.quad(rear, Vec3::NEG_Z, color);
            for side in [-1.0, 1.0] {
                let x = side * half.x;
                let told = [
                    on(x, bend, half.y, from + 2.0 * half.y),
                    on(x, bend, -half.y, from),
                    on(x, high, -half.y, from),
                    on(x, high, back, from + half.y + back),
                ];
                mesh.quad(told, Vec3::X * side, color);
            }
            let top = [
                (-half.x, -half.y),
                (half.x, -half.y),
                (half.x, back),
                (-half.x, back),
            ]
            .map(|(x, z)| (Vec3::new(x, high, z), Vec2::new(x, z)));
            mesh.quad(top, Vec3::Y, ROOF);
            let deep = 0.5 * (back + half.y);
            (Vec2::new(0.0, back - deep), Vec2::new(half.x, deep), high)
        }
    }
}

/// How the flats of a street are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Homes {
    /// Balconies before every window.
    Balconies,
    /// Ways along the outside of every floor, a lamp by each door.
    Walkways,
    /// Its floors stepping back from the street towards its top, as the law
    /// has them do for the street to have some sun.
    Stepped,
    /// Rooms made elsewhere and hung on, each with its round window.
    Capsules,
    /// A few metres wide, glass from side to side, another business on each
    /// floor.
    Narrow,
}

impl Homes {
    /// What flats `size` big are, as `random` has it.
    pub fn of(size: Vec3, on_street: bool, close: bool, random: f32) -> Self {
        if on_street && size.x < 13.0 && random < 0.42 {
            return Self::Narrow;
        }
        match random {
            r if r < 0.5 => Self::Balconies,
            r if r < 0.7 => Self::Stepped,
            // (Each room of capsules is built: only few, and near.)
            r if r > 0.88 && close && size.y < 34.0 => Self::Capsules,
            _ => Self::Walkways,
        }
    }

    /// Where its walls' coordinates begin (m).
    pub fn from(self) -> f32 {
        match self {
            Self::Walkways => 1002.0,
            Self::Narrow => 2002.0,
            _ => 2.0,
        }
    }
}

/// Rooms hung on a tower `half` metres out each way, from `low` to `high`,
/// each with its window, some lit.
pub fn capsules(
    mesh: &mut MeshBuilder,
    half: Vec2,
    (low, high): (f32, f32),
    random: impl Fn(u32) -> f32,
) {
    let floors = ((high - low) / 2.8) as u32;
    let room = Vec2::new(3.0, 2.5);
    let core = half - 2.4;
    walls_of(
        mesh,
        Vec3::new(-core.x, low, -core.y),
        Vec3::new(core.x, high + 1.5, core.y),
        (CONCRETE, 0.0),
        ROOF,
    );
    for (side, (long, front)) in [
        (half.x, half.y),
        (half.y, half.x),
        (half.x, half.y),
        (half.y, half.x),
    ]
    .into_iter()
    .enumerate()
    {
        let turned = Quat::from_rotation_y(side as f32 * TAU / 4.0);
        let count = (2.0 * long / (room.x + 0.25)) as u32;
        for floor in 0..floors {
            for k in 0..count {
                let own = |n: u32| random(300 + 5 * (side as u32 * 97 + floor * 11 + k) + n);
                if own(0) < 0.08 {
                    continue;
                }
                let x = (k as f32 + 0.5 - 0.5 * count as f32) * (room.x + 0.25);
                let up = low + 2.8 * (floor as f32 + 0.5) + if k % 2 == 0 { 0.0 } else { 0.35 };
                let deep = 2.2 + 0.4 * own(1);
                let at = Transform::from_rotation(turned)
                    * Transform::from_xyz(x, up, front - 0.5 * deep);
                let shade = 0.5 + 0.12 * own(2);
                let shell = of(shade, shade, 0.96 * shade, CAST);
                let face = at * Transform::from_xyz(0.0, 0.0, 0.5 * deep);
                slab(mesh, at, Vec3::new(room.x, room.y, deep), shell);
                // (Its back is not seen from the road.)
                if side != 2 {
                    window(mesh, face, 0.78, own(3));
                }
            }
        }
    }
}

/// A round window, `out` metres to its rim, facing the +Z of `at`.
fn window(mesh: &mut MeshBuilder, at: Transform, out: f32, random: f32) {
    const SIDES: usize = 8;
    let lit = if random < 0.35 {
        of(0.03, 0.035, 0.045, PAINTED)
    } else if random < 0.78 {
        of(0.62, 0.42, 0.22, LIGHT)
    } else {
        of(0.4, 0.5, 0.62, LIGHT)
    };
    for (out, up, color) in [(out + 0.14, 0.03, DARK), (out, 0.05, lit)] {
        let on = |k: usize| {
            let way = Vec2::from_angle(TAU * k as f32 / SIDES as f32) * out;
            (at.transform_point(way.extend(up)), way)
        };
        let tip = (at.transform_point(Vec3::Z * up), Vec2::ZERO);
        for k in 0..SIDES {
            mesh.triangle([on(k), on(k + 1), tip], at.rotation * Vec3::Z, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORMS: [Form; 9] = [
        Form::Steps,
        Form::Cocoon,
        Form::Twist,
        Form::Taper,
        Form::Twins,
        Form::Stack,
        Form::Sheet,
        Form::Arch,
        Form::Lean,
    ];

    #[test]
    fn a_tower_of_any_form_keeps_to_its_lot_and_its_height() {
        let half = Vec2::new(11.0, 9.0);
        for form in FORMS {
            for seed in 0..12 {
                let random = |n: u32| motorust_engine::geometry::random01(seed * 977 + n);
                let mut mesh = MeshBuilder::default();
                let wall = (CONCRETE, Facing::Panes);
                let (_, out, up) = tower(
                    &mut mesh,
                    form,
                    half,
                    (4.0, 80.0),
                    wall,
                    seed % 2 == 0,
                    random,
                );
                assert!(up == 80.0 && out.cmple(half).all(), "{form:?}: {out}");
                let mesh = mesh.build();
                let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                let at = at.as_float3().unwrap();
                assert!(at.len() < 1200, "{form:?}: {}", at.len());
                for at in at.iter().map(|at| Vec3::from(*at)) {
                    assert!(at.is_finite());
                    // (Those that turn, a little over it, at its corners.)
                    let over = at.xz().abs() - half;
                    assert!(over.max_element() < 1.6, "{form:?}: {at}");
                    assert!((3.9..90.0).contains(&at.y), "{form:?}: {at}");
                }
            }
        }
    }

    #[test]
    fn there_are_towers_of_every_form() {
        let mut seen: Vec<Form> = Vec::new();
        for tall in [20.0, 40.0, 90.0] {
            for k in 0..60 {
                let form = Form::of(tall, k as f32 / 60.0);
                if !seen.contains(&form) {
                    seen.push(form);
                }
            }
        }
        assert_eq!(seen.len(), FORMS.len());
    }
}
