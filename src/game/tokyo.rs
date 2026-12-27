//! What stands round Tokio de Noche ([`Tokyo`]), the road circuit through a
//! great city at night: the towers and the flats over their shops, the bars and
//! the great stores along its streets, all lit; the old quarter's wooden houses, under
//! its strings of lanterns; the streets across it, and what the city is known
//! by from afar.
//!
//! All of it is made in code, with one material of its own ([`kit`],
//! `tokyo.wgsl`) that draws lit windows, signs and light. The signs' letters
//! are a picture's (`tools/tokyo_signs.py`), and say what such shops are:
//! none is a real one's name.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"tokyo": (...)`.

mod blocks;
mod forms;
mod fronts;
mod kit;
mod landmarks;
mod quarters;
mod trains;
mod works;

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::prelude::*;

use motorust_engine::geometry::{random01, value_noise};
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Scenery, Side, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

use crate::game::people::{self, Crowd, Dress};
use blocks::{Block, Style};
use kit::{City, Pools};
use trains::{Railway, Rolling};

/// A great city at night (see [`crate::game::tokyo`]).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tokyo {
    /// The rows of buildings along the road, their fronts to it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub streets: &'static [Street],
    /// The parts of the city that are not towers and flats: how far round a
    /// place each goes (m).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub districts: &'static [District],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub landmarks: &'static [Landmark],
    /// Where the great crossings are: another street across the road, people
    /// going over from every corner to every other, and screens on the four of
    /// them.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub crossings: &'static [f32],
    /// Where other streets cross it, with no such crossing, or come to it.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub side_streets: &'static [f32],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub railways: &'static [Railway],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub lamps: &'static [Span],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub lanterns: &'static [Span],
    /// The signs over the motorway, and which two each has.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub road_signs: &'static [(f32, (u32, u32))],
    /// Where the road goes through a tower, and where the great screens are
    /// beside it (see [`quarters`]).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub pierced: &'static [f32],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub screens: &'static [(f32, Side)],
    /// Where it goes under a street's glass
    /// roof, between cherry trees, by poles and their wires, and under
    /// another motorway.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub arcades: &'static [Span],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub blossoms: &'static [Span],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub poles: &'static [Span],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub skyways: &'static [Span],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub crowd: &'static [Crowd],
}

/// Buildings side by side along a stretch of the road.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Street {
    pub span: Span,
    pub side: Side,
    pub kind: Part,
}

/// What a part of the city is like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Part {
    /// Shops with flats and offices over them, by an avenue.
    Avenue,
    /// Towers either side of the elevated motorway.
    Towers,
    /// Wooden houses, close to the road.
    OldQuarter,
    /// Narrow buildings of bars, close to the road and all signs.
    Bars,
    /// Halls of electronics.
    Electric,
    /// Department stores.
    Stores,
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct District {
    pub at: Vec2,
    pub radius: f32,
    pub kind: Part,
}

/// Something the city is known by, at `at` (x, z), its front turned so (rad,
/// from +Z to +X).
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Landmark {
    Tower {
        at: Vec2,
        heading: f32,
    },
    Pagoda {
        at: Vec2,
        heading: f32,
    },
    Wheel {
        at: Vec2,
        heading: f32,
    },
    /// A red gate over the road, so far along the lap.
    Gate {
        along: f32,
    },
}

impl Landmark {
    /// Where it stands and how far from there it goes, but a gate.
    fn place(self) -> Option<(Vec2, f32, f32)> {
        match self {
            Landmark::Tower { at, heading } => Some((at, heading, 46.0)),
            Landmark::Pagoda { at, heading } => Some((at, heading, 13.0)),
            Landmark::Wheel { at, heading } => Some((at, heading, 34.0)),
            Landmark::Gate { .. } => None,
        }
    }
}

/// How big a plot of the city's is, streets and all (m): as its ground's
/// blocks are, two by two.
const PLOT: f32 = 34.0;
/// How near the road's middle a building of a plot may come (m), over its
/// walls, where nothing says what stands along it.
const CLEAR: f32 = 7.0;

/// Another street across the road: where its middle crosses the road's, and
/// the ways the road goes there and it does (to the road's left).
#[derive(Clone, Copy, Debug)]
struct Across {
    at: Vec2,
    ahead: Vec2,
    left: Vec2,
}

impl Across {
    /// How wide it is, half of it, fronts to fronts, and how far it goes on
    /// either side of the road (m).
    const HALF: f32 = 9.0;
    const LONG: f32 = 150.0;

    fn of(track: &Track, along: f32) -> Self {
        let index = track.index_at(along);
        let at = track.offset_point(index, 0.0);
        let ahead = works::ahead(track, index).xz();
        let left = (track.offset_point(index, 1.0) - at).normalize_or(Vec2::X);
        Self { at, ahead, left }
    }

    /// So far along the road from its middle, and to the road's left.
    fn place(&self, along: f32, left: f32) -> Vec2 {
        self.at + self.ahead * along + self.left * left
    }

    /// Whether `at` is on it.
    fn takes(&self, at: Vec2) -> bool {
        let from = at - self.at;
        from.dot(self.ahead).abs() < Self::HALF && from.dot(self.left).abs() < Self::LONG
    }
}

/// How big the corners of a great crossing are, but for their height (m).
const CORNER: f32 = 21.0;

/// A building's place on the ground: turned about its middle, so far out
/// each way.
#[derive(Clone, Copy, Debug)]
struct Lot {
    at: Transform,
    half: Vec2,
}

impl Lot {
    fn corners(&self) -> [Vec2; 4] {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| {
            let on = Vec3::new(x * self.half.x, 0.0, z * self.half.y);
            self.at.transform_point(on).xz()
        })
    }

    /// Whether any of it is on any of `other`.
    fn meets(&self, other: &Lot) -> bool {
        let [a, b] = [self, other].map(Lot::corners);
        let far = self.at.translation.xz() - other.at.translation.xz();
        if far.length() > self.half.length() + other.half.length() {
            return false;
        }
        // Apart if they are, seen along any of their sides.
        [&a, &b].iter().all(|own| {
            [own[1] - own[0], own[2] - own[1]].iter().all(|way| {
                let reach = |corners: &[Vec2; 4]| {
                    let on = corners.map(|corner| corner.dot(*way));
                    let low = on.iter().fold(f32::MAX, |low, x| low.min(*x));
                    (low, on.iter().fold(f32::MIN, |high, x| high.max(*x)))
                };
                let ((a0, a1), (b0, b1)) = (reach(&a), reach(&b));
                a0 < b1 && b0 < a1
            })
        })
    }

    /// Points of it, a few metres apart along its edges, and its middle.
    fn edges(&self) -> impl Iterator<Item = Vec2> + use<> {
        let corners = self.corners();
        let middle = self.at.translation.xz();
        (0..4)
            .flat_map(move |k| {
                (0..4).map(move |part| corners[k].lerp(corners[(k + 1) % 4], part as f32 / 4.0))
            })
            .chain([middle])
    }
}

/// The lots already taken, by squares of ground.
#[derive(Default)]
struct Plan {
    lots: Vec<(Lot, Block)>,
    squares: HashMap<IVec2, Vec<usize>>,
}

impl Plan {
    const SQUARE: f32 = 60.0;

    fn free(&self, lot: &Lot) -> bool {
        let square = (lot.at.translation.xz() / Self::SQUARE).floor().as_ivec2();
        !(-1..=1)
            .flat_map(|x| (-1..=1).map(move |z| square + IVec2::new(x, z)))
            .filter_map(|square| self.squares.get(&square))
            .flatten()
            .any(|&k| self.lots[k].0.meets(lot))
    }

    fn take(&mut self, lot: Lot, block: Block) {
        let square = (lot.at.translation.xz() / Self::SQUARE).floor().as_ivec2();
        let k = self.lots.len();
        self.lots.push((lot, block));
        self.squares.entry(square).or_default().push(k);
    }
}

impl Tokyo {
    /// Whether `lot` is on dry ground, `clear` metres from the road's walls
    /// and off what the city is known by.
    fn may_stand(&self, lot: &Lot, clear: f32, track: &Track, terrain: &Terrain) -> bool {
        let reach = lot.half.length();
        let middle = lot.at.translation.xz();
        let landmark = |landmark: &Landmark| {
            (landmark.place()).is_some_and(|(at, _, out)| at.distance(middle) < out + 0.8 * reach)
        };
        let railway = |line: &Railway| line.takes(middle, reach);
        let pierced = |along: &f32| {
            let at = track.offset_point(track.index_at(*along), 0.0);
            at.distance(middle) < quarters::pierced_room(track) + 0.8 * reach
        };
        if self.landmarks.iter().any(landmark)
            || self.railways.iter().any(railway)
            || self.pierced.iter().any(pierced)
        {
            return false;
        }
        let across = |at: Vec2| self.across(track).any(|street| street.takes(at));
        if lot.edges().any(across) {
            return false;
        }
        let near = track.distance_to_centerline(middle) < reach + track.wall() + clear;
        lot.edges().all(|at| {
            terrain.height(at) > terrain.water_level(at) + 1.2
                && (!near || track.distance_to_centerline(at) > track.wall() + clear)
        })
    }

    /// The streets across the road.
    fn across(&self, track: &Track) -> impl Iterator<Item = Across> {
        (self.crossings.iter().chain(self.side_streets)).map(|along| Across::of(track, *along))
    }

    /// The four corners of the great crossing at `along`.
    fn corners(&self, along: f32, seed: u32, plan: &mut Plan, track: &Track, terrain: &Terrain) {
        let across = Across::of(track, along);
        let out = track.wall() + 6.4 + CORNER / 2.0;
        let off = Across::HALF + 1.2 + CORNER / 2.0;
        for (k, (before, side)) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
            .into_iter()
            .enumerate()
        {
            let at = across.place(before * off, side * out);
            let to_road = -side * across.left;
            let turn = Quat::from_rotation_y(to_road.x.atan2(to_road.y));
            let right = (turn * Vec3::X).xz().dot(-before * across.ahead) > 0.0;
            let key = seed * 1013 + k as u32 * 19;
            let lot = Lot {
                at: Transform::from_xyz(at.x, terrain.height(at), at.y).with_rotation(turn),
                half: Vec2::splat(CORNER / 2.0),
            };
            if self.may_stand(&lot, 4.0, track, terrain) && plan.free(&lot) {
                let block = Block {
                    style: Style::Corner { right },
                    size: Vec3::new(CORNER, 33.0 + 15.0 * random01(key), CORNER),
                    on_street: true,
                    close: true,
                    seed: key,
                };
                plan.take(lot, block);
            }
        }
    }

    /// What stands along the street across the road at `along`, for what is
    /// seen down it to be a street.
    fn off(&self, along: f32, seed: u32, plan: &mut Plan, track: &Track, terrain: &Terrain) {
        let across = Across::of(track, along);
        for (row, (way, side)) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
            .into_iter()
            .enumerate()
        {
            let mut out = track.wall() + 6.0;
            let mut k = 0;
            while out < Across::LONG - 12.0 {
                k += 1;
                let key = seed * 1021 + 211 * row as u32 + k * 17;
                let random = |n: u32| random01(key + n * 101);
                let size = Vec3::new(7.0 + 6.0 * random(1), 14.0 + 20.0 * random(4), 13.0);
                let half = size.xz() / 2.0;
                let off = Across::HALF + 0.6 + 0.6 * random(5) + half.y;
                let at = across.place(way * off, side * (out + half.x));
                let to_it = -way * across.ahead;
                let lot = Lot {
                    at: Transform::from_xyz(at.x, terrain.height(at), at.y)
                        .with_rotation(Quat::from_rotation_y(to_it.x.atan2(to_it.y))),
                    half,
                };
                if self.may_stand(&lot, 3.4, track, terrain) && plan.free(&lot) {
                    let style = if random(6) < 0.6 {
                        Style::Bars
                    } else {
                        Style::Flats
                    };
                    let block = Block {
                        style,
                        size,
                        on_street: true,
                        close: out < 60.0,
                        seed: key,
                    };
                    plan.take(lot, block);
                    out += size.x + 0.4;
                } else {
                    out += 2.0;
                }
            }
        }
    }

    /// What the city is like at `at`, its towers apart: none, but for what
    /// its districts say.
    fn district(&self, at: Vec2) -> Option<Part> {
        self.districts
            .iter()
            .find(|district| district.at.distance(at) < district.radius)
            .map(|district| district.kind)
    }

    /// Every building of the city, where it stands.
    fn plan(&self, track: &Track, terrain: &Terrain) -> Plan {
        let mut plan = Plan::default();
        for (k, &along) in self.crossings.iter().enumerate() {
            self.corners(along, k as u32 + 1, &mut plan, track, terrain);
        }
        for (k, street) in self.streets.iter().enumerate() {
            self.line(street, k as u32 + 1, &mut plan, track, terrain);
        }
        for (k, &along) in self.crossings.iter().chain(self.side_streets).enumerate() {
            self.off(along, k as u32 + 1, &mut plan, track, terrain);
        }
        self.fill(&mut plan, track, terrain);
        plan
    }

    /// The buildings of `street`, one after another.
    fn line(&self, street: &Street, seed: u32, plan: &mut Plan, track: &Track, terrain: &Terrain) {
        let long = street.span.length(track.lap_length());
        let mut into = 0.0;
        let mut k = 0;
        while into < long {
            k += 1;
            let key = seed * 1009 + k * 17;
            let random = |n: u32| random01(key + n * 101);
            // (How wide, how deep and how high; how far its front is past
            // the road's walls; and how far on the next one is.)
            let (style, size, clear, gap) = match street.kind {
                Part::Avenue => {
                    let tall = random(3) < 0.3;
                    let high = if tall {
                        38.0 + 34.0 * random(4)
                    } else {
                        15.0 + 17.0 * random(4)
                    };
                    let size = Vec3::new(10.0 + 9.0 * random(1), high, 15.0 + 7.0 * random(2));
                    let style = if tall { Style::Office } else { Style::Flats };
                    (style, size, 6.0 + 0.8 * random(5), 0.7)
                }
                Part::Towers => {
                    let high = 34.0 + 62.0 * random(4) * random(5) + 14.0 * random(6);
                    let size = Vec3::new(16.0 + 14.0 * random(1), high, 16.0 + 9.0 * random(2));
                    let style = if random(3) < 0.62 {
                        Style::Office
                    } else {
                        Style::Flats
                    };
                    (style, size, 6.0 + 8.0 * random(7), 4.0 + 9.0 * random(8))
                }
                Part::OldQuarter => {
                    let size = Vec3::new(5.5 + 3.5 * random(1), 8.0, 7.5 + 2.5 * random(2));
                    (Style::House, size, 3.4 + 0.9 * random(5), 1.6)
                }
                Part::Bars => {
                    let size = Vec3::new(6.4 + 4.6 * random(1), 15.0 + 17.0 * random(4), 13.0);
                    (Style::Bars, size, 4.6 + 0.4 * random(5), 0.35)
                }
                Part::Electric => {
                    let size = Vec3::new(12.5 + 8.0 * random(1), 25.0 + 19.0 * random(4), 17.0);
                    (Style::Electric, size, 5.6 + 0.4 * random(5), 0.6)
                }
                Part::Stores => {
                    let size = Vec3::new(16.0 + 11.0 * random(1), 30.0 + 7.0 * random(4), 20.0);
                    (Style::Store, size, 7.0, 0.8)
                }
            };
            let index = track.index_at(street.span.from + into + size.x / 2.0);
            let half = size.xz() / 2.0;
            let sign = street.side.sign();
            // A little further out in bends, for its corners to clear them.
            let place = [0.0, 1.5, 3.0, 5.0, 8.0].into_iter().find_map(|more| {
                let out = track.wall() + clear + more + half.y;
                let at = track.offset_point(index, sign * out);
                let to_road = track.offset_point(index, 0.0) - at;
                let lot = Lot {
                    at: Transform::from_xyz(at.x, terrain.height(at), at.y)
                        .with_rotation(Quat::from_rotation_y(to_road.x.atan2(to_road.y))),
                    half,
                };
                let stands = self.may_stand(&lot, clear - 0.8, track, terrain);
                (stands && plan.free(&lot)).then_some(lot)
            });
            let Some(lot) = place else {
                // (Another, a little further on.)
                into += 2.5;
                continue;
            };
            into += size.x + gap;
            let block = Block {
                style,
                size,
                on_street: street.kind != Part::Towers,
                close: true,
                seed: key,
            };
            plan.take(lot, block);
        }
    }

    /// The rest of the city, a building to a plot as far as it can be seen.
    fn fill(&self, plan: &mut Plan, track: &Track, terrain: &Terrain) {
        const SEEN: f32 = 620.0;
        let (low, high) = track.bounds();
        let [from, to] = [low - SEEN, high + SEEN].map(|end| (end / PLOT).floor().as_ivec2());
        for x in from.x..=to.x {
            for z in from.y..=to.y {
                let key = (x * 7919 + z * 104_729).unsigned_abs() % 1_000_003;
                let random = |n: u32| random01(key + n * 977);
                let middle = (Vec2::new(x as f32, z as f32) + 0.5) * PLOT;
                let far = track.distance_to_centerline(middle);
                // (From far off the front rows hide most of the others.)
                if far > SEEN || (far > 240.0 && random(0) < 0.58) {
                    continue;
                }
                let kind = self.district(middle);
                // Where the towers crowd, and where the city is low.
                let crowded = value_noise(middle / 210.0);
                let (style, size) = match kind {
                    Some(Part::OldQuarter) => (
                        Style::House,
                        Vec3::new(9.0 + 6.0 * random(1), 8.0, 9.0 + 3.0 * random(2)),
                    ),
                    _ => {
                        let tall = random(3) < 0.25 + 0.6 * crowded;
                        let high = if tall {
                            26.0 + 120.0 * crowded * random(4) + 30.0 * random(5)
                        } else {
                            11.0 + 19.0 * random(4)
                        };
                        (
                            if tall { Style::Office } else { Style::Flats },
                            Vec3::new(16.0 + 12.0 * random(1), high, 16.0 + 12.0 * random(2)),
                        )
                    }
                };
                // (Nor is what is low, but from close by or from the flyover.)
                if far > 120.0 && size.y < 24.0 && random(7) < 0.45 {
                    continue;
                }
                let turn = (4.0 * random(6)).floor() * TAU / 4.0;
                let lot = Lot {
                    at: Transform::from_xyz(middle.x, terrain.height(middle), middle.y)
                        .with_rotation(Quat::from_rotation_y(turn)),
                    half: size.xz() / 2.0,
                };
                if self.may_stand(&lot, CLEAR, track, terrain) && plan.free(&lot) {
                    let block = Block {
                        style,
                        size,
                        on_street: false,
                        // (Behind the first row, but for the nearest.)
                        close: far < 34.0,
                        seed: key,
                    };
                    plan.take(lot, block);
                }
            }
        }
    }

    /// All of the city that keeps still.
    fn city(&self, plan: &Plan, track: &Track, terrain: &Terrain) -> (City, Pools) {
        let mut city = City::default();
        let mut pools = Pools::default();
        for (lot, block) in &plan.lots {
            city.stand(block.built(), lot.at);
            // What its shops throw on the pavement before them.
            if let Some(light) = block.thrown() {
                let front = lot.half.y + 3.2;
                pools.throw(Vec2::new(lot.half.x * 1.25, 4.6), light, |on| {
                    let at = lot.at.transform_point(Vec3::new(on.x, 0.0, front + on.y));
                    at.with_y(terrain.height(at.xz()))
                });
            }
        }
        for landmark in self.landmarks {
            let (mesh, at) = landmark.built(track, terrain);
            city.stand(mesh, at);
        }
        for railway in self.railways {
            railway.build(&mut city, track, terrain);
        }
        for &span in self.lamps {
            works::lamps(&mut city, &mut pools, track, span, 34.0);
        }
        for &span in self.lanterns {
            works::lanterns(&mut city, &mut pools, track, span, 21.0);
            works::machines(&mut city, track, terrain, span, track.wall() + 2.2);
        }
        for &along in self.pierced {
            quarters::pierced(&mut city, &mut pools, track, terrain, along);
        }
        for &(along, side) in self.screens {
            quarters::billboard(&mut city, track, terrain, along, side);
        }
        // (Whether there is room for something so far across.)
        let free = |at: Vec2, out: f32| {
            let lot = Lot {
                at: Transform::from_xyz(at.x, 0.0, at.y),
                half: Vec2::splat(out),
            };
            plan.free(&lot)
                && terrain.height(at) > terrain.water_level(at) + 0.6
                && track.distance_to_centerline(at) > track.wall() + 0.6
        };
        for &span in self.arcades {
            quarters::arcade(&mut city, &mut pools, track, terrain, span);
        }
        for &span in self.blossoms {
            quarters::blossoms(&mut city, &mut pools, track, terrain, span, free);
        }
        for &span in self.poles {
            quarters::poles(&mut city, track, terrain, span);
        }
        for &span in self.skyways {
            quarters::skyway(&mut city, &mut pools, track, terrain, span);
        }
        for &along in self.crossings {
            works::crossing(&mut city, track, along);
        }
        for (k, across) in self.across(track).enumerate() {
            let great = k < self.crossings.len();
            works::side_street(
                &mut city, &mut pools, track, terrain, &across, k as u32, great,
            );
        }
        for &(along, (left, right)) in self.road_signs {
            works::road_sign(&mut city, track, along, [left, right]);
        }
        (city, pools)
    }
}

impl Landmark {
    /// What of it keeps still, and where.
    fn built(self, track: &Track, terrain: &Terrain) -> (MeshBuilder, Transform) {
        let mesh = match self {
            Landmark::Tower { .. } => landmarks::tower(),
            Landmark::Pagoda { .. } => landmarks::pagoda(),
            Landmark::Wheel { .. } => landmarks::wheel_stand(),
            Landmark::Gate { .. } => landmarks::gate(track.wall()),
        };
        let at = match (self, self.place()) {
            (Landmark::Gate { along }, _) => {
                let index = track.index_at(along);
                Transform::from_translation(track.surface_point(index, 0.0))
                    .looking_to(works::ahead(track, index), Vec3::Y)
            }
            (_, Some((at, heading, _))) => Transform::from_xyz(at.x, terrain.height(at), at.y)
                .with_rotation(Quat::from_rotation_y(heading)),
            _ => Transform::default(),
        };
        (mesh, at)
    }
}

/// How long the great wheel takes to go round (s).
const ROUND: f32 = 170.0;

/// What turns with the great wheel: itself, or a cabin of it, so far round
/// from its first.
#[derive(Component)]
struct Turning {
    hub: Transform,
    cabin: Option<f32>,
}

impl Turning {
    fn at(&self, time: f32) -> Transform {
        let turned = TAU * time / ROUND;
        match self.cabin {
            None => self.hub * Transform::from_rotation(Quat::from_rotation_z(turned)),
            Some(round) => {
                let on = Vec2::from_angle(turned + round) * landmarks::WHEEL;
                self.hub * Transform::from_translation(on.extend(0.0))
            }
        }
    }
}

/// Turns the great wheel, moves the trains, and has the material of the city.
pub struct TokyoPlugin;

impl Plugin for TokyoPlugin {
    fn build(&self, app: &mut App) {
        kit::plugin(app);
        app.add_systems(Update, (turn, roll));
    }
}

fn turn(time: Res<Time>, mut wheels: Query<(&Turning, &mut Transform)>) {
    for (wheel, mut transform) in &mut wheels {
        *transform = wheel.at(time.elapsed_secs());
    }
}

fn roll(time: Res<Time>, mut cars: Query<(&Rolling, &mut Transform)>) {
    for (car, mut transform) in &mut cars {
        *transform = car.at(time.elapsed_secs());
    }
}

impl Theme for Tokyo {
    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let plan = self.plan(track, terrain);
        let (city, pools) = self.city(&plan, track, terrain);
        city.spawn(world, assets);
        pools.spawn(world, assets);
        let mut taken: Vec<Footprint> = (plan.lots.iter())
            .map(|(lot, _)| (lot.at.translation.xz(), lot.half.min_element()))
            .collect();
        for landmark in self.landmarks {
            let Some((at, _, out)) = landmark.place() else {
                continue;
            };
            taken.push((at, out));
            if let Landmark::Wheel { .. } = landmark {
                let (_, stand) = landmark.built(track, terrain);
                let hub = stand * Transform::from_xyz(0.0, landmarks::HUB, 0.0);
                let wheel = Turning { hub, cabin: None };
                let mesh = assets.meshes.add(landmarks::wheel().build());
                world.spawn((Mesh3d(mesh), kit::Tokyo, wheel.at(0.0), wheel));
                let mesh = assets.meshes.add(landmarks::cabin().build());
                for k in 0..landmarks::CABINS {
                    let round = TAU * k as f32 / landmarks::CABINS as f32;
                    let cabin = Turning {
                        hub,
                        cabin: Some(round),
                    };
                    world.spawn((Mesh3d(mesh.clone()), kit::Tokyo, cabin.at(0.0), cabin));
                }
            }
        }
        if !self.railways.is_empty() {
            let mesh = assets.meshes.add(trains::car().build());
            for car in self.railways.iter().flat_map(Railway::cars) {
                world.spawn((Mesh3d(mesh.clone()), kit::Tokyo, car.at(0.0), car));
            }
        }
        let cloth = assets.materials.add(people::cloth());
        for (k, crowd) in self.crowd.iter().enumerate() {
            for lot in people::stood(track, terrain, crowd, k as u32 + 1, &taken) {
                people::spawn(world, &lot, Dress::Summer, &cloth, assets);
            }
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every circuit through a great city at night.
    fn each(check: impl Fn(&Tokyo, &Track, &Terrain)) {
        let mut checked = 0;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(tokyo) = circuit.scenery.themes.get::<Tokyo>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            check(tokyo, &track, &terrain);
            checked += 1;
        }
        assert!(checked > 0);
    }

    /// Where the corners of `mesh` are.
    fn corners(mesh: MeshBuilder) -> Vec<Vec3> {
        let mesh = mesh.build();
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        (at.as_float3().unwrap().iter())
            .map(|at| Vec3::from(*at))
            .collect()
    }

    #[test]
    fn its_buildings_stand_clear_of_the_road_and_of_each_other_on_dry_ground() {
        each(|tokyo, track, terrain| {
            let plan = tokyo.plan(track, terrain);
            assert!(plan.lots.len() > 900, "{}", plan.lots.len());
            for (k, (lot, block)) in plan.lots.iter().enumerate() {
                for at in lot.edges() {
                    let near = track.distance_to_centerline(at) - track.wall();
                    assert!(near > 2.0, "{:?} at {at}: {near}", block.style);
                    assert!(terrain.height(at) > terrain.water_level(at) + 1.0, "{at}");
                }
                for (other, _) in &plan.lots[..k] {
                    assert!(!lot.meets(other), "{lot:?} and {other:?}");
                }
            }
        });
    }

    #[test]
    fn its_streets_are_lined_with_few_gaps() {
        each(|tokyo, track, terrain| {
            let lap = track.lap_length();
            for (k, street) in tokyo.streets.iter().enumerate() {
                let mut plan = Plan::default();
                tokyo.line(street, k as u32 + 1, &mut plan, track, terrain);
                let built: f32 = plan.lots.iter().map(|(lot, _)| 2.0 * lot.half.x).sum();
                let share = built / street.span.length(lap);
                let least = match street.kind {
                    Part::Avenue
                    | Part::OldQuarter
                    | Part::Bars
                    | Part::Electric
                    | Part::Stores => 0.55,
                    Part::Towers => 0.35,
                };
                assert!(share > least, "street {k}: {share}");
            }
        });
    }

    #[test]
    fn what_it_is_known_by_stands_clear_of_the_road_on_dry_ground() {
        each(|tokyo, track, terrain| {
            for landmark in tokyo.landmarks {
                let Some((at, _, out)) = landmark.place() else {
                    continue;
                };
                let near = track.distance_to_centerline(at) - track.wall();
                assert!(near > out * 0.72, "{at}: {near}");
                assert!(terrain.height(at) > terrain.water_level(at) + 1.0, "{at}");
            }
        });
    }

    #[test]
    fn nothing_over_the_road_is_low_enough_to_hit() {
        each(|tokyo, track, terrain| {
            let (mut city, mut pools) = (City::default(), Pools::default());
            for &span in tokyo.lamps {
                works::lamps(&mut city, &mut pools, track, span, 34.0);
            }
            for &span in tokyo.lanterns {
                works::lanterns(&mut city, &mut pools, track, span, 21.0);
            }
            for &(along, (left, right)) in tokyo.road_signs {
                works::road_sign(&mut city, track, along, [left, right]);
            }
            for landmark in tokyo.landmarks {
                if let Landmark::Gate { .. } = landmark {
                    let (mesh, at) = landmark.built(track, terrain);
                    city.stand(mesh, at);
                }
            }
            for railway in tokyo.railways {
                railway.build(&mut city, track, terrain);
            }
            let free = |_: Vec2, _: f32| true;
            for &along in tokyo.pierced {
                quarters::pierced(&mut city, &mut pools, track, terrain, along);
            }
            for &(along, side) in tokyo.screens {
                quarters::billboard(&mut city, track, terrain, along, side);
            }
            for &span in tokyo.arcades {
                quarters::arcade(&mut city, &mut pools, track, terrain, span);
            }
            for &span in tokyo.blossoms {
                quarters::blossoms(&mut city, &mut pools, track, terrain, span, free);
            }
            for &span in tokyo.poles {
                quarters::poles(&mut city, track, terrain, span);
            }
            for &span in tokyo.skyways {
                quarters::skyway(&mut city, &mut pools, track, terrain, span);
            }
            for mesh in city.meshes() {
                for at in corners(mesh) {
                    let nearest = track.nearest_at(at.xz(), at.y);
                    let over = at.y - track.height_beside(&nearest);
                    if nearest.distance > track.wall() || !(-3.0..5.5).contains(&over) {
                        continue;
                    }
                    panic!(
                        "{at}: {over} m over the road, {} from its middle",
                        nearest.distance
                    );
                }
            }
        });
    }

    #[test]
    fn a_great_crossing_has_its_four_corners_and_open_streets_across() {
        each(|tokyo, track, terrain| {
            let plan = tokyo.plan(track, terrain);
            assert!(!tokyo.crossings.is_empty());
            let corners = (plan.lots.iter())
                .filter(|(_, block)| matches!(block.style, Style::Corner { .. }))
                .count();
            assert_eq!(corners, 4 * tokyo.crossings.len());
            for across in tokyo.across(track) {
                for (lot, block) in &plan.lots {
                    let taken = lot.edges().any(|at| across.takes(at));
                    assert!(!taken, "{:?} on {across:?}", block.style);
                }
            }
            // The other front of each is on the street across.
            for &along in tokyo.crossings {
                let middle = track.offset_point(track.index_at(along), 0.0);
                for (lot, block) in &plan.lots {
                    let Style::Corner { right } = block.style else {
                        continue;
                    };
                    let at = lot.at.translation.xz();
                    if at.distance(middle) > 60.0 {
                        continue;
                    }
                    let way = lot.at.rotation * Vec3::X * if right { 1.0 } else { -1.0 };
                    let across = Across::of(track, along);
                    let off = (at - across.at).dot(across.ahead);
                    let nearer = off + 10.0 * way.xz().dot(across.ahead);
                    assert!(nearer.abs() < off.abs());
                }
            }
        });
    }

    #[test]
    fn it_is_the_city_s_streets_with_only_a_short_flyover() {
        each(|_, track, terrain| {
            let lap = track.lap_length();
            let steps = (lap / 10.0) as u32;
            let over = (0..steps)
                .filter(|k| {
                    let index = track.index_at(*k as f32 * 10.0);
                    let ground = terrain.height(track.offset_point(index, 30.0));
                    ground < track.surface_point(index, 0.0).y - 4.0
                })
                .count() as f32;
            assert!(over / (steps as f32) < 0.16, "{over} of {steps}");
        });
    }

    #[test]
    fn its_buildings_and_landmarks_are_cheap_enough_to_draw() {
        each(|tokyo, track, terrain| {
            let plan = tokyo.plan(track, terrain);
            let (city, pools) = tokyo.city(&plan, track, terrain);
            let mut meshes = city.meshes();
            meshes.extend(pools.meshes());
            let count = meshes.len();
            let all: usize = meshes.into_iter().map(|mesh| corners(mesh).len()).sum();
            assert!(count < 760, "{count} meshes");
            assert!(all < 1_600_000, "{all} corners");
        });
    }

    #[test]
    fn every_sign_is_in_the_picture_of_them() {
        for k in 0..kit::SIGNS {
            for said in [kit::Said::Upright(k), kit::Said::Lying(k)] {
                let (corner, size) = said.place();
                assert!(corner.min_element() >= 0.0, "{said:?}");
                assert!((corner + size).max_element() <= 1.0, "{said:?}");
                let picture = Vec2::new(2.0, 1.0);
                let shape = (size * picture).x / (size * picture).y;
                assert!((shape - 0.25).abs() < 1e-5 || (shape - 4.0).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn its_trains_go_over_the_road_and_are_only_seen_between_its_halls() {
        each(|tokyo, track, _| {
            assert!(!tokyo.railways.is_empty());
            for line in tokyo.railways {
                let (mut over, mut seen) = (false, 0);
                for car in line.cars() {
                    for second in 0..200 {
                        let at = car.at(second as f32 * 0.5);
                        if at.scale.x == 0.0 {
                            continue;
                        }
                        seen += 1;
                        assert!(line.distance(at.translation.xz()) < trains::HALF);
                        let nearest = track.nearest(at.translation.xz());
                        if nearest.distance < track.wall() {
                            over = true;
                            let road = track.height_beside(&nearest);
                            assert!(at.translation.y > road + 7.5, "{at:?}");
                        }
                    }
                }
                assert!(over && seen > 200, "{seen}");
            }
        });
    }

    #[test]
    fn the_wheel_s_cabins_go_round_with_it_and_hang_upright() {
        let hub = Transform::from_xyz(10.0, landmarks::HUB, -4.0);
        let cabin = Turning {
            hub,
            cabin: Some(1.2),
        };
        for time in [0.0, 21.0, 80.0, 151.0] {
            let at = cabin.at(time);
            let out = at.translation.distance(hub.translation);
            assert!((out - landmarks::WHEEL).abs() < 1e-3);
            assert!((at.rotation * Vec3::Y).distance(Vec3::Y) < 1e-5);
            assert!(at.translation.y > 4.0);
        }
    }
}
