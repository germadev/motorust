//! The people who watch a race from beside the track, built in code
//! ([`person`]): each of their own build, clothes and hat, sitting on the
//! benches of a stand or on their feet behind the tape, calm until the bikes
//! come and then up on their toes with their arms in the air ([`cheer`]).
//! They are heard too: each lot of them is a [`Watching`] of the engine's.
//!
//! They are placed by the themes that have them ([`Crowd`], written in a
//! circuit's file) and drawn a dozen metres of them at a time, simpler from
//! afar.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;

use motorust_engine::geometry::{random01, smoothstep, value_noise};
use motorust_engine::sound::Watching;
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::prop_pack::facing;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::scenery::{Side, Span};
use motorust_engine::world::terrain::{SEA_LEVEL, Terrain};

/// People on their feet beside a stretch of the track, in `rows` rows, the
/// nearest `lateral` metres from its middle: in knots with gaps between, as
/// people stand.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crowd {
    pub span: Span,
    pub side: Side,
    pub lateral: f32,
    #[serde(default = "two_rows")]
    pub rows: u32,
}

fn two_rows() -> u32 {
    2
}

/// What the people of a place wear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize)]
pub enum Dress {
    /// T-shirts and shirts, jeans and shorts, caps and straw hats.
    #[default]
    Summer,
    /// Long robes and headcloths, and a visitor in a sun hat among them.
    Desert,
}

/// How far apart they stand along a row, and its rows, at most (m).
const APART: f32 = 0.78;
const ROWS_APART: f32 = 0.85;
/// How far along the track those drawn together stand (m).
const TOGETHER: f32 = 14.0;
/// In how many groups those together jump, each at its own time.
const GROUPS: usize = 3;
/// How far they are drawn whole and how far at all (m).
const WHOLE: f32 = 55.0;
const DRAWN: f32 = 380.0;
/// The most the ground may rise or fall under a person's feet (m).
const STEEP: f32 = 0.35;

/// Muted, as clothes washed many times are.
const TOPS: [Color; 12] = [
    Color::srgb(0.78, 0.76, 0.72),
    Color::srgb(0.2, 0.22, 0.27),
    Color::srgb(0.46, 0.17, 0.15),
    Color::srgb(0.24, 0.33, 0.45),
    Color::srgb(0.33, 0.38, 0.27),
    Color::srgb(0.62, 0.47, 0.24),
    Color::srgb(0.55, 0.57, 0.58),
    Color::srgb(0.14, 0.14, 0.15),
    Color::srgb(0.6, 0.35, 0.24),
    Color::srgb(0.44, 0.52, 0.58),
    Color::srgb(0.68, 0.62, 0.5),
    Color::srgb(0.38, 0.26, 0.34),
];
const BOTTOMS: [Color; 6] = [
    Color::srgb(0.2, 0.26, 0.36),
    Color::srgb(0.28, 0.34, 0.43),
    Color::srgb(0.15, 0.16, 0.19),
    Color::srgb(0.48, 0.42, 0.32),
    Color::srgb(0.33, 0.33, 0.33),
    Color::srgb(0.27, 0.24, 0.2),
];
const ROBES: [Color; 8] = [
    Color::srgb(0.8, 0.77, 0.7),
    Color::srgb(0.72, 0.68, 0.58),
    Color::srgb(0.46, 0.53, 0.58),
    Color::srgb(0.55, 0.48, 0.38),
    Color::srgb(0.36, 0.36, 0.38),
    Color::srgb(0.6, 0.6, 0.58),
    Color::srgb(0.3, 0.36, 0.44),
    Color::srgb(0.42, 0.3, 0.24),
];
const HEADCLOTHS: [Color; 5] = [
    Color::srgb(0.82, 0.79, 0.73),
    Color::srgb(0.75, 0.7, 0.6),
    Color::srgb(0.56, 0.24, 0.2),
    Color::srgb(0.24, 0.3, 0.38),
    Color::srgb(0.66, 0.6, 0.48),
];
const SKINS: [Color; 6] = [
    Color::srgb(0.76, 0.56, 0.44),
    Color::srgb(0.68, 0.47, 0.35),
    Color::srgb(0.58, 0.39, 0.28),
    Color::srgb(0.46, 0.3, 0.21),
    Color::srgb(0.34, 0.22, 0.16),
    Color::srgb(0.8, 0.62, 0.51),
];
const HAIRS: [Color; 5] = [
    Color::srgb(0.07, 0.055, 0.05),
    Color::srgb(0.14, 0.09, 0.06),
    Color::srgb(0.27, 0.17, 0.1),
    Color::srgb(0.42, 0.31, 0.19),
    Color::srgb(0.48, 0.47, 0.45),
];
const STRAW: Color = Color::srgb(0.72, 0.6, 0.39);
const SHOES: Color = Color::srgb(0.16, 0.14, 0.13);

fn one_of(colors: &[Color], random: f32) -> Color {
    colors[((random * colors.len() as f32) as usize).min(colors.len() - 1)]
}

/// What a person has on their head.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hat {
    None,
    Cap(Color),
    Straw,
    Turban(Color),
    /// A cloth down to the shoulders.
    Cloth(Color),
}

/// A person: how they are and what they wear.
#[derive(Clone, Copy, Debug)]
struct Look {
    /// Against someone 1.75 m tall.
    tall: f32,
    broad: f32,
    skin: Color,
    hair: Color,
    long_hair: bool,
    top: Color,
    long_sleeves: bool,
    /// Trousers or, bare below the knee, shorts; or a robe to the ankles.
    bottom: Color,
    shorts: bool,
    robe: bool,
    hat: Hat,
    /// How they hold their arms, of some ways to.
    arms: u32,
}

impl Look {
    /// Someone dressed as `dress` says, always the same from `seed`.
    fn of(dress: Dress, seed: u32) -> Self {
        let random = |n: u32| random01(seed.wrapping_mul(97).wrapping_add(n * 7 + 3));
        let robe = dress == Dress::Desert && random(0) < 0.68;
        let desert = dress == Dress::Desert;
        // (Of those of the desert, the darker half of the skins.)
        let skin = match robe {
            true => one_of(&SKINS[1..5], random(1)),
            false => one_of(&SKINS, random(1)),
        };
        let hat = match (robe, random(2)) {
            (true, r) if r < 0.45 => Hat::Turban(one_of(&HEADCLOTHS, random(3))),
            (true, r) if r < 0.85 => Hat::Cloth(one_of(&HEADCLOTHS, random(3))),
            (true, _) => Hat::None,
            (false, r) if r < if desert { 0.6 } else { 0.2 } => Hat::Straw,
            (false, r) if r < if desert { 0.85 } else { 0.55 } => {
                Hat::Cap(one_of(&TOPS, random(3)))
            }
            _ => Hat::None,
        };
        // A child now and then.
        let tall = match random(4) < 0.08 {
            true => 0.68 + 0.12 * random(5),
            false => 0.93 + 0.13 * random(5),
        };
        Self {
            tall,
            broad: 0.92 + 0.24 * random(6),
            skin,
            hair: one_of(&HAIRS, random(7)),
            long_hair: random(8) < 0.38,
            top: match robe {
                true => one_of(&ROBES, random(9)),
                false => one_of(&TOPS, random(9)),
            },
            long_sleeves: robe || random(10) < 0.25,
            bottom: one_of(&BOTTOMS, random(11)),
            shorts: !robe && random(12) < 0.3,
            robe,
            hat,
            arms: (random(13) * 64.0) as u32,
        }
    }
}

/// How a person is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pose {
    /// On their feet, arms down, folded or clapping.
    Calm,
    /// On their feet, one arm up or both.
    Cheering,
    /// On a bench, their feet on the step below.
    Sitting,
    /// On a bench, arms up.
    SittingCheering,
}

/// How high a bench is over the step their feet are on, and how far before
/// it that is (m).
const BENCH: f32 = 0.43;
const KNEES: f32 = 0.4;

/// People, their surfaces smooth and their corners shared: a third of the
/// memory of a [`motorust_engine::world::quads::MeshBuilder`]'s, and there
/// are hundreds of them.
#[derive(Default)]
struct Bodies {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Bodies {
    /// A part of a body through `rings`, each a point, and how wide it is
    /// there across the person and from front to back: `sides` round.
    fn limb(&mut self, frame: &Transform, rings: &[(Vec3, Vec2)], sides: usize, color: Color) {
        let first = self.positions.len() as u32;
        let color = color.to_linear().to_f32_array();
        for (k, &(middle, wide)) in rings.iter().enumerate() {
            // Across, round a ring facing the way the part runs there.
            let along = rings[(k + 1).min(rings.len() - 1)].0 - rings[k.saturating_sub(1)].0;
            let along = along.normalize_or(Vec3::Y);
            let across = (Vec3::X - along * along.x).normalize_or(Vec3::Z);
            let deep = across.cross(along);
            for side in 0..sides {
                let (sin, cos) = (TAU * (side as f32 + 0.5) / sides as f32).sin_cos();
                let point = middle + across * (cos * wide.x) + deep * (sin * wide.y);
                let normal = across * (cos * wide.y) + deep * (sin * wide.x);
                let normal = (frame.rotation * normal).normalize_or(Vec3::Y);
                self.positions.push(frame.transform_point(point).to_array());
                self.normals.push(normal.to_array());
                self.colors.push(color);
            }
        }
        let sides = sides as u32;
        for k in 0..rings.len() as u32 - 1 {
            for side in 0..sides {
                let next = (side + 1) % sides;
                let [a, b] = [side, next].map(|side| first + k * sides + side);
                let [c, d] = [b + sides, a + sides];
                self.indices.extend([a, c, b, a, d, c]);
            }
        }
    }

    /// A small flat patch, by its corners in turn, `normal` its way.
    fn patch(&mut self, corners: [Vec3; 4], normal: Vec3, color: Color) {
        let first = self.positions.len() as u32;
        let [a, b, c, _] = corners;
        let turned = (b - a).cross(c - a).dot(normal) < 0.0;
        for corner in corners {
            self.positions.push(corner.to_array());
            self.normals.push(normal.to_array());
            self.colors.push(color.to_linear().to_f32_array());
        }
        let order = match turned {
            true => [0, 2, 1, 0, 3, 2],
            false => [0, 1, 2, 0, 2, 3],
        };
        self.indices.extend(order.map(|corner| first + corner));
    }

    fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Rings one over another, each by its height, how far forward it is, and
/// how wide and deep.
fn stack<const N: usize>(rings: [(f32, f32, f32, f32); N]) -> [(Vec3, Vec2); N] {
    rings.map(|(high, front, wide, deep)| (Vec3::new(0.0, high, front), Vec2::new(wide, deep)))
}

/// A person standing at `frame`'s origin, or sitting on it, looking to its
/// +Z; `whole`, with all there is to them, or simpler, to be seen from afar.
fn person(mesh: &mut Bodies, frame: Transform, look: &Look, pose: Pose, whole: bool) {
    let frame = frame.with_scale(Vec3::new(look.tall * look.broad, look.tall, look.tall));
    let (round, thin) = if whole { (8, 6) } else { (4, 3) };
    let sitting = matches!(pose, Pose::Sitting | Pose::SittingCheering);
    let cheering = matches!(pose, Pose::Cheering | Pose::SittingCheering);
    // Sitting, all from the hips up comes down to the bench.
    let down = if sitting { -0.84 } else { 0.0 };
    let body = frame * Transform::from_xyz(0.0, down, 0.0);

    // The legs.
    let trousers = if look.robe { look.top } else { look.bottom };
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
        let (hip, knee, ankle) = match sitting {
            true => (
                at(0.09, 0.07, 0.0),
                at(0.12, 0.09, KNEES),
                at(0.12, 0.09 - BENCH, KNEES),
            ),
            false => (
                at(0.09, 0.92, 0.0),
                at(0.11, 0.5, 0.03),
                at(0.12, 0.08, -0.01),
            ),
        };
        if !look.robe || sitting {
            let thigh = [(hip, Vec2::splat(0.085)), (knee, Vec2::splat(0.06))];
            mesh.limb(&frame, &thigh, thin, trousers);
            let shin = [(knee, Vec2::splat(0.058)), (ankle, Vec2::splat(0.045))];
            let bare = if look.shorts { look.skin } else { trousers };
            mesh.limb(&frame, &shin, thin, bare);
        }
        if whole {
            let foot = ankle - Vec3::Y * 0.035;
            let (heel, toe) = (foot - Vec3::Z * 0.06, foot + Vec3::Z * 0.17);
            let shoe = [
                (heel, Vec2::new(0.06, 0.055)),
                (toe, Vec2::new(0.055, 0.03)),
            ];
            mesh.limb(&frame, &shoe, 4, SHOES);
        }
    }

    // The body, and the robe.
    if look.robe && !sitting {
        let robe = stack([
            (0.07, 0.0, 0.21, 0.17),
            (0.55, 0.0, 0.18, 0.14),
            (0.95, 0.0, 0.175, 0.125),
            (1.3, 0.0, 0.195, 0.125),
            (1.45, 0.0, 0.16, 0.095),
            (1.51, 0.0, 0.06, 0.06),
        ]);
        mesh.limb(&body, &robe, round, look.top);
    } else {
        let torso = stack([
            (0.86, 0.0, 0.15, 0.105),
            (1.05, 0.01, 0.15, 0.105),
            (1.3, 0.0, 0.19, 0.12),
            (1.45, 0.0, 0.155, 0.09),
            (1.51, 0.0, 0.06, 0.055),
        ]);
        mesh.limb(&body, &torso, round, look.top);
    }

    // The arms, by how they hold them.
    let folded = !cheering && look.arms % 4 == 1;
    let clapping = !cheering && look.arms % 4 == 2;
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
        let one = (look.arms / 4).is_multiple_of(2) == (side > 0.0);
        let up = cheering && (!look.arms.is_multiple_of(3) || one);
        let clapped_high = up && look.arms % 7 == 3;
        let (elbow, hand) = if clapped_high {
            (at(0.27, 1.52, 0.17), at(0.035, 1.85, 0.2))
        } else if up {
            let out = 0.05 * (look.arms % 5) as f32;
            (at(0.27 + out, 1.62, 0.06), at(0.2 + 1.4 * out, 1.9, 0.1))
        } else if folded {
            (at(0.24, 1.17, 0.07), at(-0.09, 1.2 + 0.03 * side, 0.19))
        } else if clapping || sitting && look.arms % 4 == 3 {
            (at(0.25, 1.17, 0.08), at(0.04, 1.24, 0.3))
        } else if sitting {
            (at(0.24, 1.17, 0.06), at(0.13, 0.98, 0.31))
        } else {
            (at(0.25, 1.17, -0.03), at(0.24, 0.91, 0.06))
        };
        let shoulder = at(0.17, 1.42, 0.0);
        let sleeve = if look.robe { 0.075 } else { 0.057 };
        let lower = if look.long_sleeves {
            look.top
        } else {
            look.skin
        };
        let upper = [
            (shoulder, Vec2::splat(0.062)),
            (elbow, Vec2::splat(sleeve * 0.85)),
        ];
        mesh.limb(&body, &upper, thin, look.top);
        let wrist = elbow.lerp(hand, 0.85);
        let slack = if look.robe { 0.062 } else { 0.036 };
        let fore = [
            (elbow, Vec2::splat(sleeve * 0.75)),
            (wrist, Vec2::splat(slack)),
        ];
        mesh.limb(&body, &fore, thin, lower);
        if whole {
            let past = hand + (hand - elbow).normalize_or(Vec3::Y) * 0.07;
            let palm = [
                (wrist, Vec2::splat(0.03)),
                (hand, Vec2::splat(0.045)),
                (past, Vec2::splat(0.02)),
            ];
            mesh.limb(&body, &palm, 5, look.skin);
        }
    }

    // The head.
    let head = stack([
        (1.47, 0.0, 0.052, 0.052),
        (1.56, 0.01, 0.055, 0.06),
        (1.6, 0.015, 0.078, 0.09),
        (1.68, 0.01, 0.086, 0.1),
        (1.76, 0.0, 0.074, 0.086),
        (1.8, 0.0, 0.02, 0.025),
    ]);
    mesh.limb(
        &body,
        if whole { &head } else { &head[2..] },
        round,
        look.skin,
    );
    if whole {
        // Its eyes, dark under the brow.
        for side in [-1.0, 1.0] {
            let at = |x: f32, y: f32| {
                let z = 0.112 - 0.35 * (x - 0.02);
                body.transform_point(Vec3::new(side * x, y, z))
            };
            let eye = [
                at(0.02, 1.675),
                at(0.048, 1.675),
                at(0.048, 1.692),
                at(0.02, 1.692),
            ];
            mesh.patch(eye, body.rotation * Vec3::Z, Color::srgb(0.07, 0.05, 0.05));
        }
    }
    let covered = matches!(look.hat, Hat::Turban(_) | Hat::Cloth(_));
    if !covered {
        let hair = stack([
            (
                if look.long_hair { 1.46 } else { 1.61 },
                -0.035,
                0.082,
                0.075,
            ),
            (1.7, -0.018, 0.096, 0.1),
            (1.77, -0.008, 0.085, 0.096),
            (1.822, 0.0, 0.03, 0.035),
        ]);
        mesh.limb(&body, &hair, round, look.hair);
    }
    match look.hat {
        Hat::None => {}
        Hat::Cap(color) => {
            let crown = stack([
                (1.715, -0.002, 0.099, 0.112),
                (1.79, -0.004, 0.09, 0.1),
                (1.84, 0.0, 0.03, 0.03),
            ]);
            mesh.limb(&body, &crown, round, color);
            if whole {
                let visor = [
                    (Vec3::new(0.0, 1.735, 0.08), Vec2::new(0.11, 0.012)),
                    (Vec3::new(0.0, 1.715, 0.21), Vec2::new(0.085, 0.01)),
                ];
                mesh.limb(&body, &visor, 4, color);
            }
        }
        Hat::Straw => {
            let hat = stack([
                (1.722, 0.0, 0.1, 0.11),
                (1.728, 0.0, 0.205, 0.215),
                (1.742, 0.0, 0.104, 0.114),
                (1.83, 0.0, 0.085, 0.095),
                (1.85, 0.0, 0.03, 0.03),
            ]);
            mesh.limb(&body, &hat, round, STRAW);
        }
        Hat::Turban(color) => {
            let cloth = stack([
                (1.7, -0.015, 0.1, 0.105),
                (1.735, -0.008, 0.122, 0.13),
                (1.8, -0.008, 0.118, 0.125),
                (1.86, 0.0, 0.05, 0.05),
            ]);
            mesh.limb(&body, &cloth, round, color);
        }
        Hat::Cloth(color) => {
            let cloth = stack([
                (1.4, -0.05, 0.15, 0.1),
                (1.55, -0.045, 0.115, 0.1),
                (1.7, -0.03, 0.108, 0.118),
                (1.79, -0.008, 0.094, 0.106),
                (1.835, 0.0, 0.03, 0.03),
            ]);
            mesh.limb(&body, &cloth, round, color);
        }
    }
}

/// Someone in a crowd: where, who, and whether on a bench.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub frame: Transform,
    seed: u32,
    sitting: bool,
}

/// Where the people of `crowd` stand, clear of what `taken` says stands
/// there already, on ground level enough: by stretches of [`TOGETHER`]
/// metres.
pub fn stood(
    track: &Track,
    terrain: &Terrain,
    crowd: &Crowd,
    seed: u32,
    taken: &[Footprint],
) -> Vec<Vec<Place>> {
    let lap = track.lap_length();
    let long = crowd.span.length(lap);
    let stretches = (long / TOGETHER).round().max(1.0) as usize;
    let mut places = vec![Vec::new(); stretches];
    for row in 0..crowd.rows {
        let count = (long / APART) as u32;
        for k in 0..count {
            let key = seed.wrapping_mul(7919) + row * 100_003 + k * 31;
            let random = |n: u32| random01(key + n);
            let into = (k as f32 + 0.5 + 0.7 * (random(1) - 0.5) + 0.5 * (row % 2) as f32) * APART;
            // In knots, the front row fuller.
            let knots = value_noise(Vec2::new(into / 5.0, seed as f32 * 17.3));
            let there = smoothstep(0.3, 0.68, knots) * (0.95 - 0.25 * row as f32);
            if into >= long || random(2) > there {
                continue;
            }
            let index = track.index_at((crowd.span.from + into).rem_euclid(lap));
            let out = crowd.lateral + (row as f32 + 0.6 * random(3)) * ROWS_APART;
            let at = track.offset_point(index, crowd.side.sign() * out);
            let blocked = |(middle, reach): &Footprint| middle.distance(at) < reach + 0.35;
            if taken.iter().any(blocked) {
                continue;
            }
            let ground = terrain.height(at);
            let level = [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y]
                .into_iter()
                .all(|aside| (terrain.height(at + 0.4 * aside) - ground).abs() < STEEP);
            // Nor in a jump's flank, nor in the road where it bends back.
            let nearest = track.nearest(at);
            let edge = track.wall_at(nearest.index) + track.jump_beside(&nearest);
            if !level || ground < SEA_LEVEL + 0.3 || nearest.distance < edge + 0.4 {
                continue;
            }
            // Looking up the track, to the bikes that come.
            let toward = track.offset_point(index, 0.0) - at;
            let turned = Quat::from_rotation_y(0.7 * (random(4) - 0.5));
            let stretch = ((into / long * stretches as f32) as usize).min(stretches - 1);
            places[stretch].push(Place {
                frame: Transform::from_xyz(at.x, ground, at.y)
                    .with_rotation(facing(toward) * turned),
                seed: key,
                sitting: false,
            });
        }
    }
    places.retain(|stretch| !stretch.is_empty());
    places
}

/// The benches of a stand: how high each is and how far to its front (m),
/// how far to either side people sit, and how far apart.
pub struct Benches {
    pub rows: &'static [(f32, f32)],
    pub half: f32,
}
const SEATS_APART: f32 = 0.56;
/// How many of the seats have someone on them.
const FULL: f32 = 0.8;

/// Who sits on the `benches` of a stand at `frame`.
pub fn seated(frame: &Transform, benches: &Benches, seed: u32) -> Vec<Place> {
    let seats = (2.0 * benches.half / SEATS_APART) as u32;
    let mut places = Vec::new();
    for (row, &(high, front)) in benches.rows.iter().enumerate() {
        for k in 0..seats {
            let key = seed.wrapping_mul(6007) + row as u32 * 1009 + k * 31;
            let random = |n: u32| random01(key + n);
            if random(1) > FULL {
                continue;
            }
            let aside = (k as f32 + 0.5 + 0.25 * (random(2) - 0.5)) * SEATS_APART - benches.half;
            let turned = Quat::from_rotation_y(0.4 * (random(3) - 0.5));
            let seat = Transform::from_xyz(aside, high, front).with_rotation(turned);
            places.push(Place {
                frame: *frame * seat,
                seed: key,
                sitting: true,
            });
        }
    }
    places
}

/// Some of those together, who jump at the same time: calm, and cheering.
#[derive(Component)]
struct Fans {
    poses: [Handle<Mesh>; 2],
    /// Where in their jump they are when the rest are at nought, and how
    /// excited it takes them to be to get up.
    phase: f32,
    moved_by: f32,
    cheering: bool,
}

/// How high they jump (m) and how often (s).
const JUMP: f32 = 0.16;
const JUMP_EVERY: f32 = 0.56;

/// A group of `places` in one mesh, their feet from `middle`.
fn together<'a>(
    places: impl Iterator<Item = &'a Place>,
    middle: Vec3,
    dress: Dress,
    cheering: bool,
    whole: bool,
) -> Bodies {
    let mut mesh = Bodies::default();
    for place in places {
        let look = Look::of(dress, place.seed);
        let mut frame = place.frame;
        frame.translation -= middle;
        // Of those sitting, some get up to cheer.
        let gets_up = place.sitting && look.arms % 5 < 3;
        let pose = match (place.sitting, cheering) {
            (false, false) => Pose::Calm,
            (false, true) => Pose::Cheering,
            (true, false) => Pose::Sitting,
            (true, true) if gets_up => {
                let feet = Vec3::new(0.0, -BENCH * look.tall, 0.26);
                frame.translation += frame.rotation * feet;
                Pose::Cheering
            }
            (true, true) => Pose::SittingCheering,
        };
        person(&mut mesh, frame, &look, pose, whole);
    }
    mesh
}

/// Puts `places`, people near each other, in the world.
pub fn spawn(
    world: &mut ChildSpawnerCommands,
    places: &[Place],
    dress: Dress,
    material: &Handle<StandardMaterial>,
    assets: &mut Assets3d,
) {
    if places.is_empty() {
        return;
    }
    let middle = places
        .iter()
        .map(|place| place.frame.translation)
        .sum::<Vec3>()
        / places.len() as f32;
    let watching = Watching::new(places.len() as f32);
    let at = Transform::from_translation(middle);
    world
        .spawn((at, Visibility::default(), watching))
        .with_children(|lot| {
            for group in 0..GROUPS {
                let own = || {
                    places
                        .iter()
                        .filter(move |place| place.seed as usize / 31 % GROUPS == group)
                };
                if own().next().is_none() {
                    continue;
                }
                let phase = random01(places[0].seed + group as u32 * 53);
                for whole in [true, false] {
                    let poses = [false, true].map(|cheering| {
                        let mesh = together(own(), middle, dress, cheering, whole);
                        assets.meshes.add(mesh.build())
                    });
                    let (from, to) = if whole { (0.0, WHOLE) } else { (WHOLE, DRAWN) };
                    let mut fans = lot.spawn((
                        Mesh3d(poses[0].clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::default(),
                        VisibilityRange {
                            start_margin: from..from,
                            end_margin: to..to,
                            use_aabb: true,
                        },
                        Fans {
                            poses,
                            phase,
                            moved_by: 0.12 + 0.12 * group as f32,
                            cheering: false,
                        },
                    ));
                    if !whole {
                        fans.insert(NotShadowCaster);
                    }
                }
            }
        });
}

/// What they are all made of.
pub fn cloth() -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: 0.92,
        reflectance: 0.2,
        ..default()
    }
}

pub struct PeoplePlugin;

impl Plugin for PeoplePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, cheer);
    }
}

/// How high a group is in its jump, `excited` as it is.
fn jump(time: f32, phase: f32, excited: f32) -> f32 {
    let turn = (time / JUMP_EVERY + phase).fract();
    JUMP * smoothstep(0.35, 1.0, excited) * 4.0 * turn * (1.0 - turn)
}

/// The people get up and jump as the bikes go by, and sit back down.
fn cheer(
    time: Res<Time>,
    crowds: Query<(&Watching, &Children)>,
    mut fans: Query<(&mut Fans, &mut Transform, &mut Mesh3d)>,
) {
    for (crowd, groups) in &crowds {
        for &group in groups {
            let Ok((mut fans, mut transform, mut mesh)) = fans.get_mut(group) else {
                continue;
            };
            // (Down a little later than up, not to and fro at the edge.)
            let edge = if fans.cheering { 0.6 } else { 1.0 };
            let cheering = crowd.excited > fans.moved_by * edge;
            if cheering != fans.cheering {
                fans.cheering = cheering;
                mesh.0 = fans.poses[cheering as usize].clone();
            }
            let high = match cheering {
                true => jump(time.elapsed_secs(), fans.phase, crowd.excited),
                false => 0.0,
            };
            if transform.translation.y != high {
                transform.translation.y = high;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use motorust_engine::world::prop_pack::bounds;

    fn alone(look: &Look, pose: Pose, whole: bool) -> Mesh {
        let mut mesh = Bodies::default();
        person(&mut mesh, Transform::default(), look, pose, whole);
        mesh.build()
    }

    fn triangles(mesh: &Mesh) -> usize {
        mesh.indices().map_or(0, |indices| indices.len() / 3)
    }

    #[test]
    fn a_person_is_as_tall_as_people_are_and_stands_on_the_ground() {
        for dress in [Dress::Summer, Dress::Desert] {
            for seed in 0..300 {
                let look = Look::of(dress, seed * 31);
                let (low, high) = bounds(&alone(&look, Pose::Calm, true));
                assert!(low.y.abs() < 0.03, "{look:?}: feet at {}", low.y);
                assert!((1.1..2.05).contains(&high.y), "{look:?}: {} m", high.y);
                assert!(high.x - low.x < 0.85, "{look:?}: {} m wide", high.x - low.x);
                // Cheering, the arms are over the head.
                let (_, up) = bounds(&alone(&look, Pose::Cheering, true));
                assert!(up.y > high.y + 0.05 * look.tall, "{look:?}: {} m", up.y);
                // On a bench, the feet are on the step before it.
                let (low, _) = bounds(&alone(&look, Pose::Sitting, true));
                assert!((low.y + BENCH).abs() < 0.16, "{look:?}: feet at {}", low.y);
            }
        }
    }

    #[test]
    fn from_afar_they_are_simpler() {
        for seed in 0..40 {
            let look = Look::of(Dress::Summer, seed * 31);
            let whole = triangles(&alone(&look, Pose::Calm, true));
            let far = triangles(&alone(&look, Pose::Calm, false));
            assert!(whole < 560, "{whole} triangles");
            assert!(far < 190 && far * 2 < whole, "{far} of {whole}");
        }
    }

    #[test]
    fn they_wear_what_the_place_asks_and_no_two_neighbours_the_same() {
        let looks = |dress| (0..200).map(move |k| Look::of(dress, 7919 + k * 31));
        let robes = looks(Dress::Desert).filter(|look| look.robe).count();
        assert!((90..180).contains(&robes), "{robes}");
        assert!(looks(Dress::Summer).all(|look| !look.robe));
        let tops: Vec<Color> = looks(Dress::Summer).map(|look| look.top).collect();
        let same = tops.windows(2).filter(|pair| pair[0] == pair[1]).count();
        assert!(same < 40, "{same} beside someone in the same");
        // None too vivid.
        for color in TOPS.iter().chain(&ROBES).chain(&BOTTOMS).chain(&HEADCLOTHS) {
            let Hsla { saturation, .. } = Hsla::from(*color);
            assert!(saturation < 0.55, "{color:?}");
        }
    }

    #[test]
    fn they_jump_when_excited_and_not_when_calm() {
        let highest = |excited: f32| {
            (0..60)
                .map(|k| jump(k as f32 / 60.0, 0.3, excited))
                .fold(0.0, f32::max)
        };
        assert_eq!(highest(0.2), 0.0);
        assert!(highest(1.0) > 0.9 * JUMP && highest(1.0) < 1.01 * JUMP);
    }

    #[test]
    fn every_part_of_them_faces_out() {
        let mut mesh = Bodies::default();
        let up = [(Vec3::ZERO, Vec2::splat(0.1)), (Vec3::Y, Vec2::splat(0.1))];
        let out = [
            (Vec3::ZERO, Vec2::splat(0.1)),
            (Vec3::new(0.7, -0.4, 0.5), Vec2::splat(0.1)),
        ];
        let turned = Transform::from_rotation(Quat::from_rotation_y(2.0));
        mesh.limb(&Transform::default(), &up, 6, Color::WHITE);
        mesh.limb(&turned, &out, 6, Color::WHITE);
        let at = |k: u32| Vec3::from(mesh.positions[k as usize]);
        for corners in mesh.indices.chunks(3) {
            let [a, b, c] = [corners[0], corners[1], corners[2]];
            let face = (at(b) - at(a)).cross(at(c) - at(a)).normalize();
            let normal = Vec3::from(mesh.normals[a as usize]);
            assert!(face.dot(normal) > 0.5, "{face} against {normal}");
        }
    }
}
