//! Forests made in code, for the circuits whose plants are their own: what a
//! plant is grown from ([`Growth`]: masses of leaves with sprays standing out
//! of them, trunks, fronds), and where a circuit's file has them grow
//! ([`Grove`]). What each plant is, is its circuit's to say ([`Flora`]).
//!
//! A plant is in two parts ([`looks`]): what has no gaps, its wood and the
//! masses of its leaves; and the leaves that stand out of them, cut out, few
//! and big, which are only drawn close by. The first is grown twice, the
//! second lighter, for all those further off: of the same shape, so that
//! nobody sees one give way to the other.

use std::f32::consts::{PI, TAU};

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::jungle::kit::{self, FROND, LIANA, sheet};
use super::shapes::{Paint, curve, rope};
use looks::Look;
use motorust_engine::geometry::{fbm, random01, smoothstep};
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::detail::{fading_out, taking_over};
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Side, SnowLine, Span, Species};
use motorust_engine::world::terrain::{Ground, Terrain};

pub mod looks;

/// The plants of a circuit's.
pub trait Flora: Copy + std::fmt::Debug + PartialEq + Send + Sync + 'static {
    /// Every one of them.
    const ALL: &'static [Self];

    /// How far from its stem nothing else may stand (m).
    fn room(self) -> f32;

    /// How far off it is still drawn (m), if not all the way.
    fn seen(self) -> Option<f32>;

    /// Whether it casts a shadow.
    fn shades(self) -> bool {
        true
    }

    /// Whether it is lighter from afar.
    fn lightens(self) -> bool {
        self.seen().is_none()
    }

    /// Whether it is no plant but a stone, drawn as the city's are.
    fn stone(self) -> bool {
        false
    }

    /// What it is laden with snow, if it bears it: the others grow no further
    /// up than the snow line.
    fn laden(self) -> Option<Self> {
        None
    }

    /// Grows one, `seed` telling it from the others of its kind.
    fn grow(self, growth: &mut Growth, seed: u32);

    /// One of its [`SHAPES`], as it is seen from close by or from afar.
    fn grown(self, shape: u32, far: bool) -> Growth {
        let kind = Self::ALL.iter().position(|one| *one == self).unwrap_or(0);
        let mut growth = Growth {
            far,
            apart: !self.stone(),
            ..default()
        };
        self.grow(&mut growth, 1000 * kind as u32 + 131 * shape + 17);
        growth
    }
}

/// How many shapes each plant has.
pub const SHAPES: u32 = 3;
/// How far off the lighter ones take over (m), and over how much further.
const LIGHTER: f32 = 100.0;
const LIGHTER_FADE: f32 = 40.0;
/// How far off the leaves that stand out of a tree are still drawn, and over
/// how much further they go: slowly, for they are what is seen to go.
const LEAFY: f32 = 70.0;
const LEAFY_FADE: f32 = 70.0;
/// And what is not drawn all the way, of its reach.
const SEEN_FADE: f32 = 0.45;
/// Drawn apart, there are so many of the sprays asked for, and each so much
/// bigger.
const FEWER: f32 = 0.36;
const BIGGER: f32 = 1.5;

/// A plant as it grows.
#[derive(Default)]
pub struct Growth {
    pub mesh: MeshBuilder,
    /// The leaves that stand out of it, if they are kept `apart` from it.
    pub leaves: MeshBuilder,
    pub apart: bool,
    /// Whether it is for who sees it from afar.
    pub far: bool,
}

/// The leaves of a tree: the colour of their mass, and of the sprays that
/// stand out of it, each told by its alpha what it is.
#[derive(Clone, Copy)]
pub struct Leaves {
    pub mass: Color,
    pub sprays: Color,
}

impl Growth {
    /// A mass of leaves about `middle`, `size` metres out each way, uneven,
    /// `count` sprays of them out of it.
    pub fn leaves(&mut self, middle: Vec3, size: Vec3, leaves: Leaves, count: u32, seed: u32) {
        let parts = if self.far { (7, 4) } else { (9, 6) };
        self.clump(middle, size, parts, leaves.mass, seed);
        self.sprays(middle, size, count, leaves.sprays, seed);
    }

    /// `count` sprays of leaves out of the mass about `middle`: it is they
    /// that are seen against the sky, and close by.
    pub fn sprays(&mut self, middle: Vec3, size: Vec3, count: u32, color: Color, seed: u32) {
        if self.far {
            return;
        }
        let (count, bigger) = if self.apart {
            ((count as f32 * FEWER).ceil() as u32, BIGGER)
        } else {
            (count, 1.0)
        };
        for k in 0..count {
            let random = |n: u32| random01(seed * 3 + 23 * k + n);
            // Evenly round it, but for its underside.
            let up = 1.0 - 1.45 * (k as f32 + 0.5) / count as f32;
            let round = 2.4 * k as f32 + 0.8 * random(0);
            let flat = (1.0 - up * up).max(0.0).sqrt();
            let out = Vec3::new(flat * round.cos(), up, flat * round.sin());
            let under = if up < 0.0 { 0.62 } else { 1.0 };
            let at = middle + out * size * (0.86 + 0.24 * random(1)) * Vec3::new(1.0, under, 1.0);
            // Half open to who looks at it from outside, turned any way.
            let facing = (out + 0.9 * Vec3::new(random(2) - 0.5, random(3) - 0.2, random(4) - 0.5))
                .normalize_or(Vec3::Y);
            let wide = bigger * (0.5 + 0.35 * random(6));
            self.spray(at, facing, out, wide, color, seed * 7 + k);
        }
    }

    /// One spray of leaves at `at`, `wide` metres out each way, lying as
    /// `facing` says and lit as what faces `out`.
    pub fn spray(&mut self, at: Vec3, facing: Vec3, out: Vec3, wide: f32, color: Color, seed: u32) {
        let twist = Quat::from_axis_angle(facing, TAU * random01(seed + 5));
        let across = twist * facing.any_orthonormal_vector();
        let along = facing.cross(across);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, t)| {
            // (Each its own, by which its leaves are told apart.)
            let on = Vec2::new(s + 4.0 * (seed % 16) as f32, t);
            (at + (across * s + along * t) * wide, on)
        });
        self.leafy().quad(corners, out, color);
    }

    /// Where what is cut out goes.
    fn leafy(&mut self) -> &mut MeshBuilder {
        if self.apart {
            &mut self.leaves
        } else {
            &mut self.mesh
        }
    }

    /// A mass of leaves in so many sides and rings.
    pub fn clump(
        &mut self,
        middle: Vec3,
        size: Vec3,
        (sides, rings): (usize, usize),
        color: Color,
        seed: u32,
    ) {
        let ragged = self.apart;
        sheet(
            &mut self.mesh,
            (sides, rings),
            Vec2::new(TAU * size.x, PI * size.y),
            |u, v| {
                let (round, up) = (TAU * u, PI * v);
                let out = Vec3::new(up.sin() * round.cos(), -up.cos(), up.sin() * round.sin());
                let bulge = fbm(
                    Vec2::new(out.x * 1.6 + out.y, out.z * 1.6 - out.y) + seed as f32 * 0.37,
                    2,
                );
                // Flatter under than over.
                let flat = if out.y < 0.0 { 0.62 } else { 1.0 };
                // Ragged against the sky, where nothing else makes it so.
                let ragged = if ragged {
                    let on = Vec2::new(out.x * 5.3 + 3.0 * out.y, out.z * 5.3 - 2.0 * out.y);
                    0.3 * (fbm(on + seed as f32 * 0.73, 1) - 0.5)
                } else {
                    0.0
                };
                let far = 0.68 + 0.64 * bulge + ragged;
                middle + out * size * far * Vec3::new(1.0, flat, 1.0)
            },
            |_, _| color,
        );
    }

    /// A trunk or a branch through `points`, on coordinates in metres.
    pub fn wood(&mut self, points: &[Vec3], sides: usize, thick: (f32, f32), color: Color) {
        if self.far && thick.0 < 0.2 {
            return;
        }
        let long: f32 = (points.windows(2))
            .map(|ends| ends[0].distance(ends[1]))
            .sum();
        rope(
            &mut self.mesh,
            points,
            if self.far { sides.min(4) } else { sides },
            |along| thick.0.lerp(thick.1, along.powf(0.7)),
            |along| Paint::new(color, Vec2::new(3.0 * thick.0, along * long)),
        );
    }

    /// Lianas hanging from `from`, `long` metres.
    pub fn liana(&mut self, from: Vec3, long: f32, seed: u32) {
        if self.far {
            return;
        }
        let sway = |n: u32| 1.1 * (random01(seed + n) - 0.5);
        let points = [
            from,
            from + Vec3::new(sway(0), -0.35 * long, sway(1)),
            from + Vec3::new(sway(2), -0.7 * long, sway(3)),
            from + Vec3::new(sway(4), -long, sway(5)),
        ];
        rope(
            &mut self.mesh,
            &curve(&points, 6),
            3,
            |_| 0.055,
            |along| Paint::new(LIANA, Vec2::new(0.1, along * long)),
        );
    }

    /// `count` fronds in a crown at `top`, each in so many `pieces`.
    #[allow(clippy::too_many_arguments)]
    pub fn crown(
        &mut self,
        top: Vec3,
        count: u32,
        (long, wide): (f32, f32),
        droop: f32,
        colors: &[Color],
        pieces: usize,
        seed: u32,
    ) {
        for k in 0..count {
            let random = |n: u32| random01(seed + 11 * k + n);
            let turn = TAU * (k as f32 * 0.382 + 0.05 * random(0));
            // The young ones upright, in the middle.
            let young = k as f32 / count as f32;
            Frond {
                from: top,
                way: Vec3::new(turn.cos(), 0.0, turn.sin()),
                rise: 0.18 + 1.0 * young + 0.15 * random(1),
                long: long * (0.8 + 0.3 * random(2)),
                wide,
                droop: droop * (0.8 + 0.4 * random(3)),
                color: colors[(random(4) * colors.len() as f32) as usize % colors.len()],
            }
            .put(self.leafy(), pieces);
        }
    }

    /// What takes root in a crack of old stone at `at`: a tuft of leaves, or
    /// a fern.
    pub fn tuft(&mut self, at: Vec3, size: f32, sprays: Color, seed: u32) {
        if random01(seed + 3) < 0.4 {
            let long = 1.1 * size;
            self.crown(at, 6, (long, 0.2 * long), 0.7, &FROND, 3, seed);
        } else {
            let out = Vec3::new(0.7, 0.42, 0.7) * size;
            self.sprays(at + Vec3::Y * 0.25 * size, out, 7, sprays, seed);
        }
    }
}

/// A frond from `from`, going out `way` and up at first by `rise` (its
/// slope), `long` metres long and `wide` either side, hanging at its end.
struct Frond {
    from: Vec3,
    way: Vec3,
    rise: f32,
    long: f32,
    wide: f32,
    droop: f32,
    color: Color,
}

impl Frond {
    /// Two rows of quads, folded along its rib.
    fn put(&self, mesh: &mut MeshBuilder, pieces: usize) {
        let across = self.way.cross(Vec3::Y);
        let rib = |t: f32| {
            let out = self.long * t * (1.0 - 0.22 * self.droop * t);
            let up = self.long * (self.rise * t - self.droop * t * t);
            self.from + self.way * out + Vec3::Y * up
        };
        let half = |t: f32| self.wide * (0.25 + 3.0 * t).min(1.0) * (1.0 - t.powi(4)).max(0.04);
        for piece in 0..pieces {
            let t = [piece, piece + 1].map(|p| p as f32 / pieces as f32);
            for side in [-1.0, 1.0] {
                let edge =
                    |t: f32| rib(t) + across * side * half(t) * 0.92 - Vec3::Y * half(t) * 0.42;
                mesh.quad(
                    [
                        (rib(t[0]), Vec2::new(self.long * t[0], 0.0)),
                        (rib(t[1]), Vec2::new(self.long * t[1], 0.0)),
                        (edge(t[1]), Vec2::new(self.long * t[1], side)),
                        (edge(t[0]), Vec2::new(self.long * t[0], side)),
                    ],
                    Vec3::Y,
                    self.color,
                );
            }
        }
    }
}

/// A stretch of forest: one of `plants` about every `every` metres of `span`
/// on each side, from `near` to `far` metres from the middle of the track,
/// thicker near it.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(deserialize = "P: serde::Deserialize<'de> + 'static")
)]
pub struct Grove<P: 'static> {
    pub span: Span,
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak")]
    pub plants: &'static [P],
    pub near: f32,
    pub far: f32,
    pub every: f32,
    #[serde(default)]
    pub side: Option<Side>,
    /// How much they keep together, as they do where nobody planted them (0
    /// to 1): in stands of one kind and then another, big ones and small
    /// ones, with clearings between, instead of as evenly mixed as in a
    /// garden.
    #[serde(default)]
    pub wild: f32,
}

/// How big the stands and the clearings of a wild grove are, for each metre
/// between its plants, and at least and at most (m).
const STANDS: f32 = 6.0;
const STAND: (f32, f32) = (9.0, 34.0);

/// A plant of a grove's: which, in which of its shapes, and where.
pub struct Grown<P> {
    pub plant: P,
    pub shape: u32,
    pub at: Transform,
}

/// Whether the water is a step away from `at`: on a steep bank, some of it
/// lies within the water's own edge.
fn on_the_brink(terrain: &Terrain, at: Vec2) -> bool {
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .map(|way| at + 2.5 * way)
        .iter()
        .any(|&by| terrain.height(by) < terrain.water_level(by))
}

/// How steep the ground may be under what grows (its normal's height).
const LEVEL: f32 = 0.72;
/// The same for what clings to it.
const STEEP: f32 = 0.56;

/// Noise that gathers about a half, spread out evenly from 0 to 1.
fn spread(noise: f32) -> f32 {
    smoothstep(0.26, 0.74, noise).min(0.999)
}

impl<P: Flora> Grove<P> {
    pub fn grown(
        &self,
        track: &Track,
        terrain: &Terrain,
        mut free: impl FnMut(Vec2, f32) -> bool,
    ) -> Vec<Grown<P>> {
        let long = self.span.length(track.lap_length());
        let mut all = Vec::new();
        for side in [Side::Left, Side::Right] {
            if self.side.is_some_and(|only| only != side) {
                continue;
            }
            for k in 0..(long / self.every) as u32 {
                let seed = self.span.from as u32 * 3
                    + self.near as u32 * 77
                    + 13 * k
                    + 7919 * (side == Side::Left) as u32;
                let random = |n: u32| random01(seed * 5 + n);
                let index = track.index_at(self.span.from + (k as f32 + random(0)) * self.every);
                let out = self.near.lerp(self.far, random(1).powf(1.3));
                let at = track.offset_point(index, side.sign() * out);
                // (Each kind of grove its own stands: `on` is where in them.)
                let stand = (STANDS * self.every).clamp(STAND.0, STAND.1);
                let on = at / stand + 5.3 * self.near + self.plants.len() as f32;
                let of = random(2).lerp(spread(fbm(on * 0.7 + 40.0, 2)), 0.8 * self.wild);
                let plant =
                    self.plants[(of * self.plants.len() as f32) as usize % self.plants.len()];
                let thick = spread(fbm(on, 2));
                if self.wild * (1.0 - smoothstep(0.25, 0.6, thick)) > random(5) {
                    continue;
                }
                let clear = track.nearest(at).distance;
                // (What is low and wild clings to steep ground, and to rock.)
                let clings = self.wild > 0.0 && plant.room() < TALL;
                let ground = terrain.ground(at);
                if clear < (self.near - 0.5).min(out - 0.5)
                    || !(ground == Ground::Grass || clings && ground == Ground::Rock)
                    || terrain.height(at) < terrain.water_level(at) + 0.5
                    || on_the_brink(terrain, at)
                    || terrain.normal(at).y < if clings { STEEP } else { LEVEL }
                    || !free(at, plant.room())
                {
                    continue;
                }
                // (The tallest in the thick of them, and saplings round them.)
                let grown = random(3).lerp(random(3) * random(6) + 0.7 * (thick - 0.4), self.wild);
                let size = (0.8 + 0.45 * grown).clamp(0.55, 1.45);
                all.push(Grown {
                    plant,
                    shape: (random(4) * SHAPES as f32) as u32 % SHAPES,
                    at: Transform::from_xyz(at.x, terrain.height(at) - 0.05, at.y)
                        .with_rotation(Quat::from_rotation_y(TAU * seed as f32 * 0.618))
                        .with_scale(Vec3::splat(size)),
                });
            }
        }
        all
    }
}

impl<P: Flora> Grown<P> {
    /// It, as it is on a mountain with `snow`: laden with it, fewer and fewer
    /// of them, from the snow line up. (Stones lie anywhere.)
    pub fn under(mut self, snow: Option<SnowLine>) -> Option<Self> {
        let Some(snow) = snow.filter(|_| !self.plant.stone()) else {
            return Some(self);
        };
        let at = self.at.translation;
        match self.plant.laden() {
            Some(laden) => {
                let chance = random01((at.x * 31.0) as i32 as u32 ^ (at.z * 17.0) as i32 as u32);
                let kind = snow.tree(Species::Fir, at, chance)?;
                if kind == Species::SnowyFir {
                    self.plant = laden;
                }
                Some(self)
            }
            None => (snow.over(at) < 0.0).then_some(self),
        }
    }
}

/// What takes this much room (m) stands in the way of a view; what takes less
/// is seen over.
const TALL: f32 = 1.0;

/// Plants `groves`, each plant clear of what is `taken`, which gets those that
/// take room too, and the tall ones of the `views` of what is to be seen from
/// afar; as they are under `snow` where it lies.
pub fn planted<P: Flora>(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    (terrain, snow): (&Terrain, Option<SnowLine>),
    groves: &[Grove<P>],
    (taken, views): (&mut Vec<Footprint>, &[Footprint]),
    assets: &mut Assets3d,
) {
    // (Only those that grow somewhere here: of a wood shared by several
    // circuits, each has a few.)
    let mut used: Vec<P> = Vec::new();
    for &plant in groves.iter().flat_map(|grove| grove.plants) {
        if !used.contains(&plant) {
            used.push(plant);
        }
        if let Some(laden) = plant
            .laden()
            .filter(|one| snow.is_some() && !used.contains(one))
        {
            used.push(laden);
        }
    }
    let mut shapes = |far: bool| -> Vec<Vec<Shape>> {
        let every = (used.iter()).filter(|plant| !far || plant.lightens());
        every
            .map(|plant| {
                (0..SHAPES)
                    .map(|shape| {
                        let grown = plant.grown(shape, far);
                        let mut kept = |mesh: MeshBuilder| {
                            (!mesh.is_empty()).then(|| assets.meshes.add(mesh.build()))
                        };
                        (kept(grown.mesh), kept(grown.leaves))
                    })
                    .collect()
            })
            .collect()
    };
    let (close, lighter) = (shapes(false), shapes(true));
    let place = |plant: P, far: bool| {
        (used.iter())
            .filter(|one| !far || one.lightens())
            .position(|one| *one == plant)
            .expect("one of them")
    };
    for grove in groves {
        let grown = grove.grown(track, terrain, |at, room| {
            let clear = |&(other, radius): &Footprint| other.distance(at) > radius + room;
            taken.iter().all(clear) && (room < TALL || views.iter().all(clear))
        });
        let grown = grown.into_iter().filter_map(|one| one.under(snow));
        for Grown { plant, shape, at } in grown {
            if plant.room() > 2.0 {
                taken.push((at.translation.xz(), plant.room()));
            }
            // How far off it is drawn: if not all the way, until it has gone;
            // else, until the lighter one takes over.
            let range = match plant.seen() {
                Some(seen) => fading_out((1.0 - SEEN_FADE) * seen, SEEN_FADE * seen, false),
                None => {
                    assert!(plant.lightens(), "{plant:?}, seen from anywhere");
                    fading_out(LIGHTER, LIGHTER_FADE, false)
                }
            };
            let (solid, leaves) = &close[place(plant, false)][shape as usize];
            if let Some(mesh) = solid {
                let mut one = world.spawn((Mesh3d(mesh.clone()), at, range.clone()));
                if plant.stone() {
                    one.insert(kit::Jungle);
                } else {
                    one.insert(Look::Solid);
                }
                if !plant.shades() {
                    one.insert(NotShadowCaster);
                }
            }
            if let Some(mesh) = leaves {
                let range = match plant.seen() {
                    Some(_) => range,
                    None => fading_out(LEAFY, LEAFY_FADE, false),
                };
                let mesh = Mesh3d(mesh.clone());
                world.spawn((mesh, Look::Cut, at, range, NotShadowCaster));
            }
            if plant.lightens()
                && let (Some(mesh), _) = &lighter[place(plant, true)][shape as usize]
            {
                // (Its shadow too: the sun's reach further than this.)
                let taking = taking_over(LIGHTER, LIGHTER_FADE, false);
                let mut one = world.spawn((Mesh3d(mesh.clone()), Look::Solid, at, taking));
                if !plant.shades() {
                    one.insert(NotShadowCaster);
                }
            }
        }
    }
}

/// A plant's two parts, those it has: with no gaps, and cut out.
type Shape = (Option<Handle<Mesh>>, Option<Handle<Mesh>>);

#[cfg(test)]
pub mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    /// Every shape of a circuit's plants has fewer corners than `most` says,
    /// and those for who sees them from afar a third of that.
    pub fn assert_light<P: Flora>(most: impl Fn(P) -> usize) {
        for &plant in P::ALL {
            for shape in 0..SHAPES {
                let corners = |far: bool| {
                    let grown = plant.grown(shape, far);
                    assert!(
                        !far || !plant.lightens() || grown.leaves.is_empty(),
                        "{plant:?}"
                    );
                    let mut whole = grown.mesh;
                    whole.join(grown.leaves, Transform::IDENTITY);
                    let mesh = whole.build();
                    let Some(VertexAttributeValues::Float32x3(points)) =
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                    else {
                        panic!("a mesh has positions");
                    };
                    let mut points = points.iter().copied().map(Vec3::from);
                    assert!(points.all(|point| point.is_finite()), "{plant:?}");
                    mesh.count_vertices()
                };
                let (close, far) = (corners(false), corners(true));
                assert!(close < most(plant), "{plant:?}: {close}");
                assert!(
                    !plant.lightens() || 3 * far < most(plant).min(2 * close),
                    "{plant:?}: {far} from afar, {close} from close by"
                );
            }
        }
    }
}
