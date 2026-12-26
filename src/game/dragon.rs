//! What stands round Lomo del Dragón ([`Dragon`]), a motocross circuit from
//! a tournament of martial arts to a dragon's back: the dragon itself, whose
//! back is the track where the lap is up in the air
//! ([`BridgeStyle::Aloft`]), the tournament's gate, hall and drums, the
//! peaks of limestone, and seven orbs of light by the track.
//!
//! Its models are Meshy's (`docs/dragons-back-props.md`), in the pack
//! `dragon` (`tools/import_dragon.py`), as they come. Made here, in code: the
//! round white town, by the track and across the water ([`town`]), and the
//! dragon, whose body follows the lap, whatever its line, and what moves of it
//! ([`alive`]).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"dragon": (...)`.
//!
//! [`BridgeStyle::Aloft`]: motorust_engine::world::scenery::BridgeStyle::Aloft

mod alive;
mod town;

use std::f32::consts::TAU;
use std::ops::Range;

use bevy::light::NotShadowCaster;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use alive::{Held, Limb, Rest};

use super::shapes::tube;
use super::stands::{Model, Scattered, placed, scattered};
use motorust_engine::geometry::{random01, smoothstep};
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Prop, Scenery, Side, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

/// The folder of its models (`assets/models/dragon/`).
const PACK: &str = "dragon";

/// A dragon the lap runs along, and what is round it.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dragon {
    /// Where the lap is on its back, from where the bikes come down on it to
    /// the end of its tail: a bridge aloft.
    pub body: Span,
    /// Which side of the track its neck rears up on, before that.
    pub neck: Side,
    /// The mountain the bikes leap off, up to where they come down on it: a
    /// crag, either side of the track (see [`crag`]).
    #[serde(default)]
    pub crag: Option<Span>,
    /// Where its legs hang, a pair at each (m along the lap).
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub legs: &'static [f32],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<DragonModel>],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub rows: &'static [Scattered<DragonModel>],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub orbs: &'static [Orb],
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub buses: &'static [Round],
    /// The round white town's houses, and its city across the water.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub town: &'static [town::Building],
    /// The lines of flying cars, one round of [`CARS`] of them each.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub cars: &'static [Round],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum DragonModel {
    /// The tournament's: its gate, over the track, its great hall and its
    /// drum.
    StartGate,
    Temple,
    Drum,
    StoneLantern,
    /// The peaks': a crooked pine, a tall needle of limestone, three of them
    /// grown together, and an arch of it over the track.
    Pine,
    KarstNeedle,
    KarstPeaks,
    RockArch,
    /// The desert's: a great mesa and a slender one, a stone on its top.
    GreatMesa,
    SlenderMesa,
    /// A long-necked beast out of another age, grazing.
    LongNeck,
    /// A pagoda of the peaks'.
    Pagoda,
    /// A rock afloat in the air, by the dragon.
    FloatRock,
    /// The beach's: palms on the sand, and off it junks at anchor and islets,
    /// one with a house and its palms on it.
    Palm,
    Junk,
    Islet,
    IsletHouse,
    IsletPalm,
    /// The end of the dragon's tail, out of the ground by where its back
    /// begins.
    Tail,
}

use DragonModel::*;

impl Model for DragonModel {
    fn piece(self) -> &'static str {
        match self {
            StartGate => "dr_start_gate",
            Temple => "dr_temple",
            Drum => "dr_drum",
            StoneLantern => "dr_stone_lantern",
            Pine => "dr_pine",
            KarstNeedle => "dr_karst_a",
            KarstPeaks => "dr_karst_b",
            RockArch => "dr_rock_arch",
            GreatMesa => "dr_mesa_a",
            SlenderMesa => "dr_mesa_b",
            LongNeck => "dr_long_neck",
            Pagoda => "dr_pagoda",
            FloatRock => "dr_float_rock",
            Palm | IsletPalm => "dr_palm",
            Junk => "dr_junk",
            Islet => "dr_islet",
            IsletHouse => "dr_beach_house",
            Tail => "dr_dragon_tail",
        }
    }

    fn sunk(self) -> f32 {
        match self {
            StartGate => 0.3,
            Temple => 0.4,
            Drum | StoneLantern => 0.08,
            Pine => 0.35,
            KarstNeedle | KarstPeaks => 6.0,
            RockArch => 1.4,
            GreatMesa => 1.5,
            SlenderMesa => 1.2,
            LongNeck => 0.15,
            Pagoda => 0.7,
            FloatRock | IsletHouse | IsletPalm => 0.0,
            Palm => 0.4,
            Junk => 2.2,
            Islet => 1.6,
            Tail => 5.0,
        }
    }

    fn reach(self) -> f32 {
        match self {
            StartGate | RockArch | FloatRock => 0.0,
            Temple => 28.0,
            Drum => 2.6,
            StoneLantern => 0.7,
            Pine => 2.4,
            KarstNeedle => 13.0,
            KarstPeaks => 25.0,
            GreatMesa => 27.0,
            SlenderMesa => 10.0,
            LongNeck => 11.0,
            Pagoda => 6.0,
            Palm | IsletPalm => 1.0,
            Junk => 13.0,
            Islet => 23.0,
            IsletHouse => 9.0,
            Tail => 7.0,
        }
    }

    fn floats(self) -> bool {
        matches!(self, Junk | Islet | IsletHouse | IsletPalm)
    }

    fn high(self) -> Option<f32> {
        match self {
            FloatRock => Some(16.0),
            IsletHouse => Some(4.6),
            IsletPalm => Some(1.4),
            _ => None,
        }
    }
}

/// The pieces the theme places itself: the dragon's head, its legs and the
/// plates of its crest, and an orb's stand.
const HEAD_PIECE: &str = "dr_dragon_head";
const LEG_PIECE: &str = "dr_dragon_claw";
const PLATE_PIECE: &str = "dr_dragon_crest";
const STAND_PIECE: &str = "dr_orb_stand";
const BUS_PIECE: &str = "dr_sky_bus";

/// An orb of light on its stand, by the track.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Orb {
    pub along: f32,
    pub lateral: f32,
}

/// A flying bus, on its round over the land.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Round {
    /// The middle of its round, and how high it flies (x, height, z).
    pub center: Vec3,
    /// How far out it goes (m), and how long a round takes it (s; the other
    /// way round, if negative).
    pub radius: f32,
    pub every: f32,
}

impl Round {
    /// Where it is `now` seconds on, its nose ahead, leaning into its turn.
    fn at(&self, now: f32) -> Transform {
        let turn = TAU * now / self.every;
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let ahead = Vec3::Y.cross(out) * self.every.signum();
        Transform::from_translation(
            self.center + self.radius * out + (3.0 * turn).sin() * 1.5 * Vec3::Y,
        )
        // (Its nose, as made, to its left: -X.)
        .looking_to(ahead.cross(Vec3::Y), Vec3::Y - 0.12 * out)
    }
}

/// What flies its round, so long after the first of its line (s).
#[derive(Component)]
struct Flying(Round, f32);

/// How many cars a line has, and how long after one the next flies (s).
const CARS: usize = 5;
const CAR_GAP: f32 = 1.7;

/// Flies what flies.
pub struct DragonPlugin;

impl Plugin for DragonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (fly, alive::live, alive::swing));
    }
}

fn fly(time: Res<Time>, mut flying: Query<(&Flying, &mut Transform)>) {
    for (flying, mut transform) in &mut flying {
        *transform = flying.0.at(time.elapsed_secs() - flying.1);
    }
}

/// Its scales, two shades of them, its back's and its belly's, as its head
/// has them, and its whiskers'.
const SCALES: [Color; 2] = [Color::srgb(0.17, 0.36, 0.23), Color::srgb(0.23, 0.44, 0.28)];
const BACK: [Color; 2] = [Color::srgb(0.22, 0.42, 0.27), Color::srgb(0.33, 0.54, 0.34)];
const BELLY: [Color; 2] = [Color::srgb(0.76, 0.68, 0.48), Color::srgb(0.68, 0.59, 0.4)];
const WHISKER: Color = Color::srgb(0.72, 0.55, 0.28);
/// The orbs' light, each of its own colour.
const ORBS: [Color; 7] = [
    Color::srgb(0.95, 0.3, 0.22),
    Color::srgb(1.0, 0.6, 0.18),
    Color::srgb(0.98, 0.86, 0.3),
    Color::srgb(0.4, 0.82, 0.42),
    Color::srgb(0.32, 0.8, 0.9),
    Color::srgb(0.36, 0.5, 0.96),
    Color::srgb(0.72, 0.44, 0.92),
];

/// How far past the walls its back goes before it curves down (m).
const BRIM: f32 = 0.7;
/// How deep it is along most of it (m), and how much of its tail it takes to
/// get there.
const DEPTH: f32 = 8.2;
const TAIL: f32 = 130.0;
/// Its neck, where it leaves the track to rear up: the way it goes, as
/// (towards the riders, out to its side, up), in metres from the first of its
/// back they land on; and how far out its brim is and how deep it is where
/// its head begins (m).
const NECK: [Vec3; 11] = [
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(10.0, 2.0, -1.0),
    Vec3::new(20.0, 11.0, -3.0),
    Vec3::new(23.0, 25.0, -3.0),
    Vec3::new(13.0, 36.0, -1.5),
    Vec3::new(-4.0, 39.0, 1.0),
    Vec3::new(-20.0, 36.0, 5.0),
    Vec3::new(-32.0, 30.0, 10.5),
    Vec3::new(-38.0, 24.5, 17.0),
    Vec3::new(-36.0, 21.5, 23.5),
    Vec3::new(-31.0, 21.0, 28.0),
];
const NAPE: (f32, f32) = (5.6, 10.0);
/// How far from one of its bones to the next, in its neck (m), and how much
/// its back is round there, as a share of its depth.
const BONES: f32 = 1.6;
const ROUND: f32 = 0.3;
/// Its head, whose piece has the top of its neck under it: where its middle
/// is, from the end of its neck, as (towards the riders, out, up), and how
/// far it looks down (rad).
const HEAD: Vec3 = Vec3::new(10.5, 0.0, 9.0);
const LOOKS_DOWN: f32 = 0.24;
/// Its whiskers, as its head is made: from its muzzle out, down and round,
/// up to their tips (m from the middle of it, on its left).
const WHISKERS: [Vec3; 8] = [
    Vec3::new(3.2, -5.2, 13.6),
    Vec3::new(7.5, -7.4, 15.6),
    Vec3::new(12.0, -9.6, 14.6),
    Vec3::new(16.5, -8.6, 12.0),
    Vec3::new(20.0, -4.0, 10.0),
    Vec3::new(22.4, 2.0, 9.0),
    Vec3::new(25.4, 6.4, 8.0),
    Vec3::new(30.0, 7.4, 6.4),
];
/// How many joints each has, and how many stretches of it from one to the
/// next.
const WHISKER_JOINTS: usize = 8;
const HAIRS: usize = 4;
/// Half its section, from the brim of its back down to the middle of its
/// belly: how far out, as a share of the brim's, and how far down, as one of
/// its depth.
const SECTION: [(f32, f32); 7] = [
    (1.0, 0.0),
    (1.14, 0.1),
    (1.22, 0.3),
    (1.16, 0.52),
    (0.92, 0.76),
    (0.5, 0.94),
    (0.0, 1.0),
];
/// How many of its stretches down are its flank's; the rest, its belly's.
const FLANK: usize = 4;
/// How many half scales its back is across, and how many it has along each
/// step of the lap.
const ACROSS: usize = 20;
const ALONG: usize = 3;
/// How far apart the plates of its crest are (m).
const PLATES: f32 = 6.0;
/// How far under its hip a leg's foot is (m).
const LEG: f32 = 11.8;
/// Where on its neck its arms are, as a share of it.
const ARMS: f32 = 0.6;

/// The dragon: its back is the track along its span of the lap, ridden from
/// where its neck rears up out of the way down to its tail.
struct Body<'a> {
    track: &'a Track,
    from: f32,
    length: f32,
    /// Which side of the track its neck goes out to: 1, the left.
    side: f32,
    bones: Vec<Bone>,
    /// How many of them the track goes along.
    ridden: usize,
    head: Transform,
}

/// One of its bones, from its tail on: where the middle of its back is, which
/// way is out (to the riders' left), which is up and which ahead; how high its
/// brims are over its middle, there and on the other side, how far out and how
/// deep it is (m); and how far along it.
struct Bone {
    middle: Vec3,
    out: Vec3,
    up: Vec3,
    ahead: Vec3,
    edges: [f32; 2],
    brim: f32,
    depth: f32,
    at: f32,
    /// The point of the lap it is under.
    index: Option<usize>,
}

impl Bone {
    /// A point of its section, on the riders' left (`side` 1) or their right.
    fn place(&self, side: f32, ring: usize) -> Vec3 {
        let (out, down) = SECTION[ring];
        // From its brim, tilted as the road, to level at its belly.
        let edge = self.edges[(side < 0.0) as usize];
        let high = edge * (1.0 - down) - self.depth * down;
        self.middle + self.out * side * self.brim * out + self.up * high
    }

    /// A point of its section, and which way it faces there.
    fn section(&self, side: f32, ring: usize) -> (Vec3, Vec3) {
        let before = self.place(side, ring.saturating_sub(1));
        let after = self.place(side, (ring + 1).min(SECTION.len() - 1));
        let down = after - before;
        let away = self.out * side;
        // Square to it: outwards and up.
        let facing = away * -down.dot(self.up) + self.up * down.dot(away);
        (self.place(side, ring), facing.normalize_or(-self.up))
    }

    /// A point across its back, from its right brim (0) to its left one.
    fn across(&self, track: &Track, k: usize) -> Vec3 {
        let share = 2.0 * k as f32 / ACROSS as f32 - 1.0;
        match (k, self.index) {
            // (Its brim as its section has it, just past the walls.)
            (0, _) => self.place(-1.0, 0),
            (ACROSS, _) => self.place(1.0, 0),
            (_, Some(index)) => track.surface_point(index, share * track.wall() * 1.1),
            _ => {
                self.middle + self.out * share * self.brim + self.up * self.edges[0] * share * share
            }
        }
    }
}

impl<'a> Body<'a> {
    fn new(track: &'a Track, dragon: &Dragon) -> Self {
        let lap = track.lap_length();
        let mut body = Self {
            track,
            from: dragon.body.from,
            length: dragon.body.length(lap),
            side: dragon.neck.sign(),
            bones: Vec::new(),
            ridden: 0,
            head: Transform::IDENTITY,
        };
        body.bones = body.back_bones();
        body.ridden = body.bones.len();
        body.rear_up();
        body
    }

    /// Its bones under the track, from the end of its tail to where the
    /// riders come down on it.
    fn back_bones(&self) -> Vec<Bone> {
        let track = self.track;
        let step = track.step_length();
        let first = track.index_at(self.from);
        let count = (self.length / step).round() as usize;
        (0..=count)
            .map(|k| {
                let index = (first + count - k) % track.sample_count();
                let middle = track.surface_point(index, 0.0);
                let edges = [1.0, -1.0]
                    .map(|side| track.surface_point(index, side * track.wall()).y - middle.y);
                let edge = track.surface_point(index, track.wall());
                let at = k as f32 * step;
                Bone {
                    middle,
                    out: (edge - middle).with_y(0.0).normalize_or_zero(),
                    up: Vec3::Y,
                    ahead: -self.lap_way(index),
                    edges,
                    brim: track.wall() + BRIM,
                    depth: 1.0.lerp(DEPTH, smoothstep(0.0, TAIL, at)),
                    at,
                    index: Some(index),
                }
            })
            .collect()
    }

    /// Which way the lap goes at point `index`, on the flat.
    fn lap_way(&self, index: usize) -> Vec3 {
        let next = (index + 1) % self.track.sample_count();
        let way = self.track.offset_point(next, 0.0) - self.track.offset_point(index, 0.0);
        Vec3::new(way.x, 0.0, way.y).normalize_or_zero()
    }

    /// Its neck, out from under the riders' ramp and up, and its head at the
    /// end of it, looking at them.
    fn rear_up(&mut self) {
        let Some(last) = self.bones.last() else {
            return;
        };
        let (origin, ahead, out) = (last.middle, last.ahead, last.out);
        let (from, brim) = (last.at, last.brim);
        let placed = |at: Vec3| origin + ahead * at.x + out * self.side * at.y + Vec3::Y * at.z;
        let way = CubicCardinalSpline::new_catmull_rom(NECK.map(placed))
            .to_curve()
            .expect("points enough");
        let points: Vec<Vec3> = way.iter_positions(400).collect();
        // Evenly apart, each bone's way square to it, with no more twist than
        // the way there has.
        let mut long = vec![0.0];
        for pair in points.windows(2) {
            long.push(long[long.len() - 1] + pair[0].distance(pair[1]));
        }
        let length = long[long.len() - 1];
        let point = |at: f32| {
            let next = long
                .partition_point(|&far| far < at)
                .clamp(1, points.len() - 1);
            let share = (at - long[next - 1]) / (long[next] - long[next - 1]).max(1e-4);
            points[next - 1].lerp(points[next], share.clamp(0.0, 1.0))
        };
        let count = (length / BONES).round() as usize;
        let step = length / count as f32;
        let (mut up, mut turned) = (Vec3::Y, Vec::new());
        for k in 1..=count {
            let at = k as f32 * step;
            let way = (point(at + 0.5) - point(at - 0.5)).normalize_or(ahead);
            up = (up - way * up.dot(way)).normalize_or(Vec3::Y);
            turned.push((at, way, up));
        }
        // What twist is left at its head, its face to the riders, taken up
        // little by little along it.
        let (_, way, end) = turned[count - 1];
        let wanted = (Vec3::Y * 0.2 - ahead).reject_from(way).normalize_or(end);
        let twist = end.cross(wanted).dot(way).atan2(end.dot(wanted));
        for (at, way, up) in turned {
            let share = at / length;
            let up = Quat::from_axis_angle(way, twist * smoothstep(0.1, 0.9, share)) * up;
            let slim = smoothstep(0.0, 0.8, share);
            let depth = DEPTH.lerp(NAPE.1, slim);
            self.bones.push(Bone {
                middle: point(at),
                // (The riders' left: its own right, as it goes to its head.)
                out: way.cross(up),
                up,
                ahead: way,
                edges: [-ROUND * depth * smoothstep(0.0, 0.25, share); 2],
                brim: brim.lerp(NAPE.0, slim),
                depth,
                at: from + at,
                index: None,
            });
        }
        let end = placed(NECK[NECK.len() - 1]);
        let at = end + ahead * HEAD.x + out * self.side * HEAD.y + Vec3::Y * HEAD.z;
        let looks = ahead * LOOKS_DOWN.cos() - Vec3::Y * LOOKS_DOWN.sin();
        // (As made, it looks to its +Z.)
        self.head = Transform::from_translation(at).looking_to(-looks, Vec3::Y);
    }

    /// Its flanks and its belly, between those of its bones.
    fn flanks(&self, rows: Range<usize>, mesh: &mut MeshBuilder) {
        for row in rows {
            let pair = &self.bones[row..row + 2];
            for side in [1.0, -1.0] {
                for ring in 0..SECTION.len() - 1 {
                    let corner = |end: usize, ring: usize| {
                        let (point, facing) = pair[end].section(side, ring);
                        (point, facing, Vec2::ZERO)
                    };
                    let corners = [
                        corner(0, ring),
                        corner(1, ring),
                        corner(1, ring + 1),
                        corner(0, ring + 1),
                    ];
                    if ring >= FLANK {
                        mesh.smooth_quad(corners, BELLY[row / 2 % 2]);
                        continue;
                    }
                    // Scales, as those of its back: lozenges, dark where the
                    // one ahead comes over them.
                    let [a, b, c, d] = corners;
                    let halves = match (row + ring).is_multiple_of(2) {
                        true => [([a, b, d], 0), ([c, d, b], 1)],
                        false => [([b, c, a], 1), ([d, a, c], 0)],
                    };
                    for (half, end) in halves {
                        let facing = half.iter().map(|(_, facing, _)| *facing).sum::<Vec3>();
                        mesh.triangle(
                            half.map(|(point, _, uv)| (point, uv)),
                            facing.normalize_or(Vec3::Y),
                            SCALES[end],
                        );
                    }
                }
            }
        }
    }

    /// The back of `bones`: where the track goes along it, what the bikes ride
    /// on, its jumps and all.
    fn back(&self, bones: &[Bone], mesh: &mut MeshBuilder) {
        for (row, pair) in bones.windows(2).enumerate() {
            let across = |end: usize, k: usize| pair[end].across(self.track, k);
            for part in 0..ALONG {
                let line = row * ALONG + part;
                let corner = |along: usize, k: usize| {
                    let share = (part + along) as f32 / ALONG as f32;
                    across(0, k).lerp(across(1, k), share)
                };
                for k in 0..ACROSS {
                    // A scale is a lozenge round every other corner: half of
                    // this piece is one's, half another's.
                    let own = |along: usize, k: usize| (line + along + k).is_multiple_of(2);
                    let [a, b, c, d] = [(0, k), (1, k), (1, k + 1), (0, k + 1)];
                    let halves = match own(a.0, a.1) {
                        true => [[a, b, d], [c, d, b]],
                        false => [[b, c, a], [d, a, c]],
                    };
                    for [middle, left, right] in halves {
                        // Dark where the one ahead of it comes over it,
                        // light towards its tip, back.
                        let tip = middle.0 == 1;
                        let number = (line + middle.0) * ACROSS + middle.1;
                        let shade = 0.75 * (tip as u8 as f32) + 0.25 * random01(number as u32);
                        mesh.triangle(
                            [middle, left, right].map(|(along, k)| (corner(along, k), Vec2::ZERO)),
                            pair[0].up,
                            BACK[0].mix(&BACK[1], shade),
                        );
                    }
                }
            }
        }
    }

    /// The plates of its crest, leaning to its tail: along both edges of its
    /// back where it is ridden, small at the end of its tail; and big ones up
    /// the middle of its neck. Each with the bone it is on.
    fn crest(&self) -> Vec<(usize, Transform)> {
        let mut plates = Vec::new();
        let (mut next, mut number) = (PLATES, 0);
        for (row, bone) in self.bones.iter().enumerate() {
            if bone.at < next {
                continue;
            }
            next += PLATES;
            number += 1;
            let size = (0.5 + 0.65 * smoothstep(0.0, TAIL, bone.at))
                * if number % 2 == 0 { 1.0 } else { 0.72 };
            let mut plate = |foot: Vec3, up: Vec3, size: f32| {
                let frame = Transform {
                    translation: foot - 0.25 * size * up,
                    // (Its tip curls to its +X.)
                    rotation: Quat::from_mat3(&Mat3::from_cols(
                        -bone.ahead,
                        up,
                        up.cross(bone.ahead),
                    )),
                    scale: Vec3::splat(size),
                };
                plates.push((row, frame));
            };
            if row >= self.ridden {
                plate(bone.middle, bone.up, 1.7);
                continue;
            }
            for side in [1.0, -1.0] {
                let (brim, out) = (bone.place(side, 0), bone.place(side, 1));
                let up = (bone.up + 0.25 * side * bone.out)
                    .reject_from(bone.ahead)
                    .normalize();
                plate(brim.lerp(out, 0.55), up, size);
            }
        }
        plates
    }

    /// Its legs, hanging under it, a pair at each of `pairs` (m along the
    /// lap).
    fn legs(&self, pairs: &[f32]) -> Vec<Transform> {
        let lap = self.track.lap_length();
        let mut legs = Vec::new();
        for along in pairs {
            let at = self.length - (along - self.from).rem_euclid(lap);
            let bone = &self.bones[(at / self.track.step_length()).round() as usize];
            for side in [1.0, -1.0] {
                let hip = bone.place(side, 3);
                let away = side * bone.out;
                // (Its hip is at its top, behind; its toes ahead.)
                let toes = (bone.ahead + 0.35 * away).normalize();
                legs.push(
                    Transform::from_translation(
                        hip + 1.2 * bone.ahead - LEG * Vec3::Y - 1.8 * away,
                    )
                    .with_rotation(turned(toes, Vec3::Y)),
                );
            }
        }
        legs
    }

    /// Its arms, out before its breast, and the bone they are on.
    fn arms(&self) -> (usize, [Transform; 2]) {
        let neck = self.bones.len() - self.ridden;
        let row = self.ridden + (ARMS * neck as f32) as usize;
        let bone = &self.bones[row];
        let arms = [1.0, -1.0].map(|side: f32| {
            let away = side * bone.out;
            let reach = (0.9 * away - bone.up - 0.25 * Vec3::Y).normalize();
            let toes = (Vec3::Y - 0.4 * bone.up).reject_from(reach).normalize();
            Transform::from_translation(bone.place(side, 3) + (LEG - 1.8) * reach)
                .with_rotation(turned(toes, -reach))
        });
        (row, arms)
    }

    /// Where its head is: its piece, from `low` to `high` as made.
    fn head_stands(&self, low: Vec3, high: Vec3) -> Transform {
        let middle = Vec3::Y * (low.y + high.y) / 2.0;
        self.head * Transform::from_translation(-middle)
    }

    /// The way of each of its whiskers, from either side of its muzzle.
    fn whiskers(&self) -> [Vec<Vec3>; 2] {
        [1.0, -1.0].map(|side| {
            let way = WHISKERS.map(|at| {
                self.head
                    .transform_point(Vec3::new(side * at.x, at.y, at.z))
            });
            let way = CubicCardinalSpline::new_catmull_rom(way)
                .to_curve()
                .expect("points enough");
            way.iter_positions(HAIRS * (WHISKER_JOINTS - 1)).collect()
        })
    }

    /// Its neck from the last bone the track goes along, its head and its
    /// whiskers, as they are at rest.
    fn rest(&self) -> Rest {
        let neck = (self.bones[self.ridden - 1..].iter())
            .map(|bone| {
                let ahead = bone.ahead.reject_from(bone.up).normalize();
                let axes = Mat3::from_cols(bone.up.cross(ahead), bone.up, ahead);
                Transform::from_translation(bone.middle).with_rotation(Quat::from_mat3(&axes))
            })
            .collect();
        let whiskers = (self.whiskers().iter())
            .map(|way| {
                (way.iter().step_by(HAIRS))
                    .map(|&at| Transform::from_translation(at))
                    .collect()
            })
            .collect();
        Rest {
            neck,
            head: self.head,
            whiskers,
        }
    }

    /// The skin of what moves of it, over its joints: its neck's, then each
    /// whisker's.
    fn neck_skin(&self) -> Mesh {
        let first = self.ridden - 1;
        let bones = &self.bones[first..];
        let rows = bones.len() - 1;
        let mut skin = MeshBuilder::default();
        let mut held: Vec<Held> = Vec::new();
        // (Each part made once more, alone, to see where its corners are.)
        let mut put = |part: &dyn Fn(&mut MeshBuilder), hold: &dyn Fn(usize, Vec3) -> Held| {
            let mut alone = MeshBuilder::default();
            part(&mut alone);
            let points = positions(&alone.build());
            // (As many between any two bones as between others.)
            let each = (points.len() / rows).max(1);
            let holds = points.iter().enumerate();
            held.extend(holds.map(|(k, &point)| hold(k / each, point)));
            part(&mut skin);
        };
        let between = |row: usize, point: Vec3| {
            let (a, b) = (&bones[row], &bones[row + 1]);
            let from = (point - a.middle).dot(a.ahead).max(0.0);
            let to = (b.middle - point).dot(b.ahead).max(0.0);
            (row as u16, row as u16 + 1, from / (from + to).max(1e-4))
        };
        put(&|mesh| self.flanks(first..first + rows, mesh), &between);
        put(&|mesh| self.back(bones, mesh), &between);
        for (which, way) in self.whiskers().iter().enumerate() {
            let root = bones.len() + which * WHISKER_JOINTS;
            put(&|mesh| tube(mesh, way, 0.55, 0.1, WHISKER), &|_, point| {
                let far = |k: &usize| way[*k].distance_squared(point);
                let nearest = (0..way.len())
                    .min_by(|a, b| far(a).total_cmp(&far(b)))
                    .unwrap_or(0);
                let before = (nearest / HAIRS).min(WHISKER_JOINTS - 2);
                let share = (nearest - before * HAIRS) as f32 / HAIRS as f32;
                let before = (root + before) as u16;
                (before, before + 1, share)
            });
        }
        alive::skinned(skin.build(), &held)
    }
}

/// The turn of a limb whose toes point `out` and whose top is `up`.
fn turned(out: Vec3, up: Vec3) -> Quat {
    Transform::IDENTITY.looking_to(-out, up).rotation
}

/// Where the corners of `mesh` are.
fn positions(mesh: &Mesh) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Vec::new();
    };
    points.iter().copied().map(Vec3::from).collect()
}

/// Each course of the crag, from the track's edge down: how far out it is, as
/// a share of its reach there, and how far down, as one of its height.
const COURSES: [(f32, f32); 7] = [
    (0.0, 0.0),
    (0.12, 0.08),
    (0.2, 0.32),
    (0.42, 0.41),
    (0.5, 0.68),
    (0.8, 0.79),
    (1.0, 1.0),
];
/// How far it reaches out past the walls (m), and how much further for each
/// metre it is high.
const REACH: (f32, f32) = (4.0, 0.8);
/// How far apart its corners are along the track, about (m), and how far out
/// of line they stand, as a share of how high it is there.
const BLOCKS: f32 = 5.0;
const ROUGH: f32 = 0.16;
/// How high the stones along the track's edges are, one to the next (m).
const KERB: (f32, f32) = (0.1, 1.2);
/// Past its brink, under the dragon: how far on (m), and how far under where
/// the bikes come down it is there.
const PROW: [(f32, f32); 4] = [(0.8, 1.2), (4.0, 8.0), (9.0, 16.0), (18.0, 30.0)];
/// Its rock, light and dark, the rust that streaks it, the green on its ledges,
/// and the earth of the track on it.
const ROCK: [Color; 2] = [Color::srgb(0.6, 0.57, 0.54), Color::srgb(0.41, 0.39, 0.4)];
const RUST: Color = Color::srgb(0.72, 0.5, 0.33);
const MOSS: Color = Color::srgb(0.33, 0.45, 0.2);
const EARTH: [Color; 2] = [Color::srgb(0.5, 0.36, 0.25), Color::srgb(0.43, 0.3, 0.2)];
/// The lip they leap off, pale, to be seen coming.
const LIP: Color = Color::srgb(0.85, 0.78, 0.62);

/// The crag the track goes up along `span`, to its brink: the earth on top of
/// it, from wall to wall, the stones along its edges, and its sides down to
/// the ground, course by course, and round its end.
fn crag(track: &Track, terrain: &Terrain, span: Span) -> MeshBuilder {
    let mut mesh = MeshBuilder::default();
    let length = span.length(track.lap_length());
    let count = (length / BLOCKS).round() as usize;
    // Every row across it: where, and how far under the track, past its end.
    let rows: Vec<(f32, Option<f32>)> = (0..=count)
        .map(|k| ((length - 0.6) * k as f32 / count as f32, None))
        .chain(PROW.map(|(on, under)| (length + on, Some(under))))
        .collect();
    let landing = track.surface_point(track.index_at(span.to + 2.0), 0.0).y;
    let edge = |row: usize, side: f32| {
        let (at, under) = rows[row];
        let index = track.index_at(span.from + at);
        let edge = track.surface_point(index, side * track.wall());
        match under {
            Some(under) => edge.with_y(landing - under),
            None => edge,
        }
    };
    let corner = |row: usize, side: f32, course: usize| {
        let seed = (row * 64 + course * 2) as u32 + (side > 0.0) as u32;
        let top = edge(row, side);
        let index = track.index_at(span.from + rows[row].0);
        let far = |out: f32| track.offset_point(index, side * (track.wall() + out));
        let tall = |out: f32| (top.y - terrain.height(far(out)) + 1.5).max(0.5);
        let reach = REACH.0 + REACH.1 * tall(12.0);
        let (share, down) = COURSES[course];
        if course == 0 {
            // (Out of the way, a stone on the edge.)
            let stone = match rows[row].1 {
                Some(_) => 0.0,
                None => KERB.0.lerp(KERB.1, random01(seed)),
            };
            return far(0.9).extend(top.y + stone).xzy();
        }
        let out = 1.2 + reach * share * (0.8 + 0.4 * random01(seed + 9000));
        let tall = tall(out);
        let rough = match course + 1 == COURSES.len() {
            true => 0.0,
            false => tall * ROUGH * (random01(seed) - 0.5),
        };
        far(out).extend(top.y - tall * down + rough).xzy()
    };
    let mut quad = |corners: [Vec3; 4], away: Vec3, turned: bool, color: &dyn Fn(Vec3) -> Color| {
        let [a, b, c, d] = corners;
        let halves = match turned {
            true => [[a, b, c], [a, c, d]],
            false => [[a, b, d], [b, c, d]],
        };
        for points in halves {
            let square = (points[1] - points[0]).cross(points[2] - points[0]);
            let facing = (square * square.dot(away).signum()).normalize_or(Vec3::Y);
            let shown = color(facing);
            mesh.triangle(points.map(|point| (point, Vec2::ZERO)), facing, shown);
        }
    };
    let rock = |seed: u32, facing: Vec3| {
        ROCK[0]
            .mix(&ROCK[1], random01(seed))
            .mix(&RUST, 0.7 * smoothstep(0.72, 0.95, random01(seed + 77)))
            .mix(&MOSS, 0.85 * smoothstep(0.7, 0.84, facing.y))
    };
    for side in [1.0, -1.0] {
        for row in 0..rows.len() - 1 {
            let away = (edge(row, side) - edge(row, -side)).normalize_or_zero();
            for course in 0..COURSES.len() - 1 {
                let corners = [
                    corner(row, side, course),
                    corner(row + 1, side, course),
                    corner(row + 1, side, course + 1),
                    corner(row, side, course + 1),
                ];
                let seed = (row * 97 + course * 7) as u32 + 500 * (side > 0.0) as u32;
                let color = |facing: Vec3| rock(seed + (facing.x > 0.0) as u32, facing);
                quad(
                    corners,
                    away + 0.6 * Vec3::Y,
                    (row + course) % 2 == 0,
                    &color,
                );
            }
            // From the track's edge up to the stones along it.
            let corners = [
                edge(row, side),
                edge(row + 1, side),
                corner(row + 1, side, 0),
                corner(row, side, 0),
            ];
            let seed = (row * 31) as u32 + 700;
            quad(corners, Vec3::Y - 0.5 * away, true, &|_| {
                rock(seed, Vec3::X)
            });
        }
    }
    // The end of it, under the brink.
    for row in count..rows.len() - 1 {
        let corners = [
            edge(row, 1.0),
            edge(row + 1, 1.0),
            edge(row + 1, -1.0),
            edge(row, -1.0),
        ];
        let on = edge(row + 1, 1.0) - edge(row, 1.0);
        let away = Vec3::Y + on.with_y(0.0).normalize_or_zero();
        quad(corners, away, true, &|facing| rock(row as u32, facing));
    }
    // The track on it, as it is.
    let first = track.index_at(span.from);
    let steps = ((length - 0.6) / track.step_length()) as usize;
    let index = |k: usize| (first + k) % track.sample_count();
    const LANES: usize = 9;
    for k in 0..=steps {
        let climbs = track.jump_at(index(k + 1)) > track.jump_at(index(k)) + 0.02;
        let lip = climbs && track.jump_at(index(k + 3)) < track.jump_at(index(k + 2)) + 0.02;
        for lane in 0..LANES {
            let point = |k: usize, lane: usize| {
                let share = 2.0 * lane as f32 / LANES as f32 - 1.0;
                track.surface_point(index(k), share * track.wall())
            };
            let corners = [
                point(k, lane),
                point(k + 1, lane),
                point(k + 1, lane + 1),
                point(k, lane + 1),
            ];
            let shade = 0.5 * random01((k * 16 + lane) as u32 + 4000);
            let color = match lip {
                true => LIP,
                false => EARTH[0].mix(&EARTH[1], shade),
            };
            quad(corners, Vec3::Y, true, &|_| color);
        }
    }
    mesh
}

/// Which part of the land something is in: what is drawn as one.
fn near(at: Vec2) -> IVec2 {
    (at / 220.0).round().as_ivec2()
}

/// What stands round it, and where.
fn stood(track: &Track, terrain: &Terrain, dragon: &Dragon) -> Vec<(DragonModel, Transform)> {
    (dragon.props.iter())
        .map(|prop| (prop.model, placed(track, terrain, prop)))
        .chain(
            (dragon.rows.iter())
                .flat_map(|row| scattered(track, terrain, row))
                // (No palm in a house.)
                .filter(|(model, frame)| {
                    let at = frame.translation.xz();
                    let wide = model.reach() * frame.scale.x;
                    (dragon.town.iter())
                        .all(|of| of.at.distance(at) > of.kind.reach() * of.scale + wide)
                }),
        )
        .collect()
}

/// How high an orb is held over the ground (m), and how big it is.
const HELD: f32 = 4.6;
const ORB_RADIUS: f32 = 0.85;
/// How big its stand is, in times its piece.
const STAND: f32 = 1.35;

/// Where `orb` is held, and the foot of its stand.
fn held(track: &Track, terrain: &Terrain, orb: &Orb) -> (Vec3, Vec3) {
    let index = track.index_at(orb.along);
    let at = track.offset_point(index, orb.lateral);
    let foot = Vec3::new(at.x, terrain.height(at), at.y);
    (foot + HELD * Vec3::Y, foot)
}

impl Theme for Dragon {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let body = Body::new(track, self);
        let mut skin = MeshBuilder::default();
        body.flanks(0..body.ridden - 1, &mut skin);
        body.back(&body.bones[..body.ridden], &mut skin);
        if let Some(span) = self.crag {
            let rock = assets.materials.add(StandardMaterial {
                perceptual_roughness: 0.95,
                reflectance: 0.15,
                ..default()
            });
            world.spawn((
                Mesh3d(assets.meshes.add(crag(track, terrain, span).build())),
                MeshMaterial3d(rock),
            ));
        }
        // (No tree round its neck, nor before its face.)
        let mut taken: Vec<Footprint> = (body.bones[body.ridden..].iter())
            .step_by(6)
            .map(|bone| (bone.middle.xz(), 14.0))
            .collect();
        for ahead in [0.0, 25.0, 50.0] {
            let at = body.head.transform_point(Vec3::Z * ahead);
            taken.push((at.xz(), 22.0));
        }
        let pack = assets.packs.get(PACK);
        let lit = MeshMaterial3d(pack.material.clone());
        for (model, frame) in stood(track, terrain, self) {
            world.spawn((pack.piece(model.piece()).drawn(), lit.clone(), frame));
            if model.reach() > 0.0 {
                let reach = model.reach() * frame.scale.x;
                taken.push((frame.translation.xz(), reach + 1.0));
            }
        }
        // What moves of it, and what is on its neck and its head with it.
        let hide = MeshMaterial3d(assets.materials.add(StandardMaterial {
            perceptual_roughness: 0.62,
            reflectance: 0.3,
            ..default()
        }));
        let (plate, limb) = (pack.piece(PLATE_PIECE), pack.piece(LEG_PIECE));
        let head = pack.piece(HEAD_PIECE);
        let (first, crest, arms) = (body.ridden - 1, body.crest(), body.arms());
        for (_, frame) in crest.iter().filter(|(row, _)| *row <= first) {
            world.spawn((plate.drawn(), lit.clone(), *frame));
        }
        let swinging = |rest: Transform, phase: f32| Limb {
            rest,
            hip: LEG * Vec3::Y,
            phase,
        };
        for (k, frame) in body.legs(self.legs).into_iter().enumerate() {
            let swinging = swinging(frame, 0.37 * k as f32);
            world.spawn((limb.drawn(), lit.clone(), frame, swinging));
        }
        let rest = body.rest();
        let bones = rest.neck.clone();
        let stands = body.head_stands(head.low, head.high);
        let on_its_head = Transform::from_matrix(body.head.to_matrix().inverse()) * stands;
        let neck = assets.meshes.add(body.neck_skin());
        alive::spawn(world, rest, neck, hide.clone(), |on, bone| {
            let Some(bone) = bone else {
                on.spawn((head.drawn(), lit.clone(), on_its_head));
                return;
            };
            let from = Transform::from_matrix(bones[bone].to_matrix().inverse());
            let row = first + bone;
            for (_, frame) in crest.iter().filter(|(at, _)| *at == row && bone > 0) {
                on.spawn((plate.drawn(), lit.clone(), from * *frame));
            }
            for (k, arm) in arms.1.iter().enumerate().filter(|_| arms.0 == row) {
                let frame = from * *arm;
                let swinging = swinging(frame, 0.5 * k as f32);
                on.spawn((limb.drawn(), lit.clone(), frame, swinging));
            }
        });
        for bus in self.buses {
            let drawn = pack.piece(BUS_PIECE).drawn();
            world.spawn((drawn, lit.clone(), bus.at(0.0), Flying(*bus, 0.0)));
        }
        if !self.town.is_empty() {
            let plaster = assets.materials.add(StandardMaterial {
                perceptual_roughness: 0.55,
                reflectance: 0.35,
                ..default()
            });
            for part in self.town.chunk_by(|a, b| near(a.at) == near(b.at)) {
                if part.iter().all(|of| of.modelled) {
                    continue;
                }
                let mesh = town::built(terrain, part);
                world.spawn((
                    Mesh3d(assets.meshes.add(mesh.build())),
                    MeshMaterial3d(plaster.clone()),
                ));
            }
            for of in self.town {
                if let Some(piece) = of.piece() {
                    world.spawn((pack.piece(piece).drawn(), lit.clone(), of.frame(terrain)));
                }
            }
            taken.extend((self.town.iter()).map(|of| (of.at, of.kind.reach() * of.scale + 1.0)));
            let kinds = [0, 1, 2, 3].map(|kind| assets.meshes.add(town::car(kind)));
            for (line, round) in self.cars.iter().enumerate() {
                for k in 0..CARS {
                    let flying = Flying(*round, k as f32 * CAR_GAP);
                    // (One in three, the pack's.)
                    if (k + line) % 3 == 2 {
                        let drawn = pack.piece(town::CAR_PIECE).drawn();
                        world.spawn((drawn, lit.clone(), round.at(0.0), flying));
                        continue;
                    }
                    world.spawn((
                        Mesh3d(kinds[(k + line) % kinds.len()].clone()),
                        MeshMaterial3d(plaster.clone()),
                        round.at(0.0),
                        flying,
                    ));
                }
            }
        }
        let ball = assets
            .meshes
            .add(Sphere::new(1.0).mesh().ico(4).expect("few enough"));
        let mut glowing =
            |world: &mut ChildSpawnerCommands, color: Color, glow: f32, balls: &[(Vec3, f32)]| {
                let material = assets.materials.add(StandardMaterial {
                    base_color: color,
                    emissive: color.to_linear() * glow,
                    perceptual_roughness: 0.2,
                    ..default()
                });
                for &(at, radius) in balls {
                    world.spawn((
                        Mesh3d(ball.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::from_translation(at).with_scale(Vec3::splat(radius)),
                        NotShadowCaster,
                    ));
                }
            };
        for (orb, color) in self.orbs.iter().zip(ORBS.iter().cycle()) {
            let (at, foot) = held(track, terrain, orb);
            glowing(world, *color, 2.5, &[(at, ORB_RADIUS)]);
            taken.push((foot.xz(), 2.0));
            let stand =
                Transform::from_translation(foot - 0.1 * Vec3::Y).with_scale(Vec3::splat(STAND));
            world.spawn((pack.piece(STAND_PIECE).drawn(), lit.clone(), stand));
        }
        world.spawn((Mesh3d(assets.meshes.add(skin.build())), hide));
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::alive::Pose;
    use super::*;
    use motorust_engine::bike::model::imported::read;
    use motorust_engine::world::prop_pack::bounds;
    use motorust_engine::world::scenery::BridgeStyle;

    /// Every circuit with a dragon.
    fn each(check: impl Fn(&Dragon, &Scenery, &Track, &Terrain)) {
        let mut checked = 0;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(dragon) = circuit.scenery.themes.get::<Dragon>() else {
                continue;
            };
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            check(dragon, &circuit.scenery, &track, &terrain);
            checked += 1;
        }
        assert!(checked > 0);
    }

    fn points(mesh: MeshBuilder) -> Vec<Vec3> {
        of(&mesh.build())
    }

    /// A piece of the pack.
    fn piece(name: &str) -> Mesh {
        crate::game::register();
        let path = format!("models/{PACK}/props.bin");
        let pack = read(motorust_engine::content::file(&path));
        let piece = pack.meshes.into_iter().find(|piece| piece.name == name);
        piece.unwrap_or_else(|| panic!("no {name}")).mesh
    }

    fn of(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("a mesh has positions");
        };
        points.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn the_dragon_is_under_the_lap_wherever_it_is_aloft() {
        each(|dragon, scenery, track, _| {
            let aloft: Vec<_> = (scenery.bridges.iter())
                .filter(|bridge| bridge.style == BridgeStyle::Aloft)
                .collect();
            assert_eq!(aloft.len(), 1);
            // (And the crag before it.)
            let from = dragon.crag.map_or(dragon.body.from, |crag| crag.from);
            assert_eq!(
                (aloft[0].span.from, aloft[0].span.to),
                (from, dragon.body.to)
            );
            // Its back is the road itself, out to the walls and past them.
            let body = Body::new(track, dragon);
            let mut back = MeshBuilder::default();
            body.back(&body.bones[..body.ridden], &mut back);
            let mut widest: f32 = 0.0;
            for point in points(back) {
                let on = track.nearest_at(point.xz(), point.y);
                assert!((track.height_beside(&on) - point.y).abs() < 0.35, "{point}");
                widest = widest.max(on.distance);
            }
            assert!(widest > track.wall() + 0.5, "{widest}");
        });
    }

    #[test]
    fn nothing_of_the_dragon_is_in_the_bikes_way() {
        each(|dragon, _, track, _| {
            let body = Body::new(track, dragon);
            let mut mesh = MeshBuilder::default();
            body.flanks(0..body.bones.len() - 1, &mut mesh);
            body.back(&body.bones[body.ridden - 1..], &mut mesh);
            let mut all = points(mesh);
            all.extend(body.whiskers().iter().flatten());
            let head = piece(HEAD_PIECE);
            let (low, high) = bounds(&head);
            let stands = body.head_stands(low, high);
            all.extend(of(&head).into_iter().map(|p| stands.transform_point(p)));
            for (name, frames) in [
                (
                    PLATE_PIECE,
                    body.crest().into_iter().map(|on| on.1).collect(),
                ),
                (
                    LEG_PIECE,
                    (body.legs(dragon.legs).into_iter())
                        .chain(body.arms().1)
                        .collect::<Vec<_>>(),
                ),
            ] {
                assert!(!frames.is_empty(), "{name}");
                // (The corners of the box round it.)
                let (low, high) = bounds(&piece(name));
                for frame in frames {
                    all.extend((0..8).map(|k| {
                        let far = BVec3::new(k & 1 > 0, k & 2 > 0, k & 4 > 0);
                        frame.transform_point(Vec3::select(far, high, low))
                    }));
                }
            }
            for point in all {
                // Neither on its back nor where the lap goes under it. (Under
                // the road where it is, it is, however the road falls away.)
                let on = track.nearest_at(point.xz(), point.y);
                let under = on.distance < track.wall() && point.y < track.height_beside(&on) + 0.1;
                for index in 0..track.sample_count() {
                    if under && index.abs_diff(on.index) < 6 {
                        continue;
                    }
                    let road = track.surface_point(index, 0.0);
                    let apart = road.xz().distance(point.xz());
                    let over = point.y - road.y;
                    assert!(
                        apart > track.wall() + 0.1 || !(0.6..9.0).contains(&over),
                        "{point}: {apart} m from the middle, {over} m over it"
                    );
                }
            }
        });
    }

    #[test]
    fn nor_is_it_in_their_way_however_it_moves() {
        each(|dragon, _, track, terrain| {
            let body = Body::new(track, dragon);
            let rest = body.rest();
            let bones = &body.bones[body.ridden - 1..];
            let skull = piece(HEAD_PIECE);
            let (low, high) = bounds(&skull);
            // (One corner in sixteen: it has thousands.)
            let skull: Vec<Vec3> = positions(&skull).into_iter().step_by(16).collect();
            let stands = body.head.to_matrix().inverse() * body.head_stands(low, high).to_matrix();
            // The brink of the peak: the highest jump's.
            let on_top = |index: &usize| (track.jump_at(*index) * 1e3) as i32;
            let lip = (0..track.sample_count()).max_by_key(on_top).unwrap();
            let brink = track.surface_point(lip, 0.0).y;
            let lip = lip as f32 * track.step_length();
            for k in 0..24 {
                let [yaw, pitch] = [k % 3, k / 3 % 2].map(|k| k as f32);
                let posed = rest.posed(Pose {
                    yaw: alive::TURN * (yaw - 1.0),
                    pitch: alive::NOD.0.lerp(alive::NOD.1, pitch),
                    now: 2.3 * k as f32,
                });
                let mut all: Vec<Vec3> = posed
                    .whiskers
                    .iter()
                    .flatten()
                    .map(|j| j.translation)
                    .collect();
                let head = posed.head.to_matrix() * stands;
                all.extend(skull.iter().map(|&point| head.transform_point3(point)));
                for point in &all {
                    let ground = terrain.height(point.xz());
                    assert!(point.y > ground + 6.0, "{point}, the ground at {ground}");
                }
                // (Of its neck, what is off its back.)
                for (k, joint) in posed.neck.iter().enumerate().skip(14) {
                    let moved = joint.to_matrix() * rest.neck[k].to_matrix().inverse();
                    all.extend((0..SECTION.len()).flat_map(|ring| {
                        [1.0, -1.0].map(|side| moved.transform_point3(bones[k].place(side, ring)))
                    }));
                }
                for (n, point) in all.into_iter().enumerate() {
                    let on = track.nearest_at(point.xz(), point.y);
                    let over = point.y - track.height_beside(&on);
                    // Clear over the heads of those who jump off the peak
                    // flat out (at some 47 m/s, 5 m up off its lip), too.
                    let past = (track.along(&on) - lip - 25.0) / 47.0;
                    let pull = if past > 0.0 { 10.8 } else { 7.4 };
                    let wheels = brink + 5.3 - pull * past * past;
                    let clear = 2.0 + (wheels - track.height_beside(&on)).max(5.0);
                    assert!(
                        on.distance > track.wall() + 0.1 || !(0.1..clear).contains(&over),
                        "{k}: {point}, number {n}: {} m from the middle at {}, {over} m over it",
                        on.distance,
                        track.along(&on)
                    );
                }
            }
        });
    }

    #[test]
    fn the_ground_lies_low_under_the_dragon_but_at_its_ends() {
        each(|dragon, _, track, terrain| {
            let body = Body::new(track, dragon);
            let mut high: f32 = 0.0;
            for bone in &body.bones[..body.ridden] {
                let (at, index) = (bone.at, bone.index.expect("ridden"));
                for lateral in [-track.wall(), 0.0, track.wall()] {
                    let road = track.surface_point(index, lateral);
                    let ground = terrain.height(road.xz());
                    assert!(
                        ground < road.y + 0.1,
                        "{at} m along it: {ground}, {}",
                        road.y
                    );
                    high = high.max(road.y - ground);
                }
            }
            assert!(high > 20.0, "{high}");
        });
    }

    #[test]
    fn all_stands_on_the_ground_clear_of_the_track_the_orbs_seven() {
        each(|dragon, _, track, terrain| {
            let mut many = 0;
            for (model, frame) in stood(track, terrain, dragon) {
                let at = frame.translation;
                let near = track.nearest_at(at.xz(), at.y).distance;
                let reach = model.reach() * frame.scale.x;
                if reach > 0.0 {
                    assert!(
                        near > track.wall() + 0.4 + reach,
                        "{model:?} at {at}: {near}"
                    );
                    assert!(
                        model.floats() || at.y < terrain.height(at.xz()) + 0.1,
                        "{model:?} at {at}"
                    );
                }
                many += 1;
            }
            assert!(many > 60, "{many}");
            assert_eq!(dragon.orbs.len(), 7);
            for orb in dragon.orbs {
                let (at, _) = held(track, terrain, orb);
                let near = track.nearest(at.xz()).distance;
                assert!(near > track.wall() + ORB_RADIUS, "{}: {near}", orb.along);
                assert!(near < 16.0, "{}: {near}", orb.along);
            }
        });
    }

    #[test]
    fn its_town_stands_clear_of_the_track_and_of_all_else_its_feet_in_the_ground() {
        each(|dragon, _, track, terrain| {
            let decks = |kind: town::Kind| kind == town::Kind::Deck;
            assert!(dragon.town.len() > 20);
            assert!((0..4).all(|kind| of(&town::car(kind)).iter().all(|at| at.is_finite())));
            let props = stood(track, terrain, dragon);
            for (k, of) in dragon.town.iter().enumerate() {
                let reach = of.kind.reach() * of.scale;
                let named = format!("{:?} at {}", of.kind, of.at);
                let near = track.nearest(of.at).distance;
                assert!(near > track.wall() + 1.0 + reach, "{named}: {near}");
                for (model, frame) in &props {
                    let far = frame.translation.xz().distance(of.at);
                    let theirs = model.reach() * frame.scale.x;
                    assert!(theirs == 0.0 || far > reach + theirs, "{named}: {model:?}");
                }
                for other in &dragon.town[k + 1..] {
                    let far = other.at.distance(of.at);
                    let theirs = other.kind.reach() * other.scale;
                    // (What stands on a deck, all of it on it.)
                    let clear = match decks(of.kind) && !decks(other.kind) {
                        true => far > reach + theirs || far < reach - 0.8 * theirs,
                        false => far > reach + theirs,
                    };
                    assert!(clear, "{named}: {:?} at {}", other.kind, other.at);
                }
                let mesh = points(town::built(terrain, &[*of]));
                assert!(mesh.iter().all(|at| at.is_finite()), "{named}");
                let foot = town::foot(terrain, of.at);
                for turn in 0..12 {
                    let out = Vec2::from_angle(TAU * turn as f32 / 12.0) * 0.75 * reach;
                    let ground = terrain.height(of.at + out);
                    let sea = foot.y < motorust_engine::world::terrain::SEA_LEVEL + 4.0;
                    assert!(sea || ground > foot.y - 1.6, "{named}: {ground} {}", foot.y);
                }
            }
        });
    }

    #[test]
    fn the_bikes_go_through_its_gate_and_its_arches() {
        let made = [StartGate, RockArch, FloatRock].map(|model| (model, of(&piece(model.piece()))));
        each(|dragon, _, track, terrain| {
            let mut through = 0;
            for (model, frame) in stood(track, terrain, dragon) {
                let Some((_, points)) = made.iter().find(|(of, _)| *of == model) else {
                    continue;
                };
                for point in points {
                    let at = frame.transform_point(*point);
                    let on = track.nearest_at(at.xz(), at.y);
                    let over = at.y - track.height_beside(&on);
                    assert!(
                        on.distance > track.wall() + 0.4 || !(0.0..=6.5).contains(&over),
                        "{model:?}: {} m from the middle, {over} m over it",
                        on.distance
                    );
                }
                through += 1;
            }
            assert!(through >= 3);
        });
    }

    #[test]
    fn its_crag_stands_under_the_ramp_out_of_the_bikes_way() {
        each(|dragon, _, track, terrain| {
            let span = dragon.crag.expect("a mountain to leap off");
            assert!((span.to - dragon.body.from).abs() < 0.5);
            let mut tall: f32 = 0.0;
            for point in points(crag(track, terrain, span)) {
                let on = track.nearest_at(point.xz(), point.y);
                let over = point.y - track.height_beside(&on);
                assert!(
                    on.distance > track.wall() + 0.3 || over < 0.35,
                    "{point}: {over} m over the track"
                );
                assert!(over < 1.4 || on.distance > 25.0, "{point}: {over}");
                tall = tall.max(point.y - terrain.height(point.xz()));
            }
            assert!(tall > 20.0, "{tall}");
        });
    }

    #[test]
    fn it_rears_up_by_the_ramp_and_looks_at_the_riders_coming_up_it() {
        each(|dragon, _, track, terrain| {
            let body = Body::new(track, dragon);
            // They come down on its back off a lip well over it.
            let lip = track.index_at(dragon.body.from - 22.0);
            let landing = track.index_at(dragon.body.from + 5.0);
            let high = |index: usize| track.surface_point(index, 0.0).y;
            assert!(high(lip) > high(landing) + 8.5);
            // Its head is over them, before them, and faces them.
            let coming = track.surface_point(track.index_at(dragon.body.from - 110.0), 0.0);
            let head = body.head.translation;
            assert!(head.y > high(lip) + 18.0, "{head}");
            assert!(head.y > terrain.height(head.xz()) + 40.0, "{head}");
            let to_them = (coming - head).normalize();
            let looks = body.head.rotation * Vec3::Z;
            assert!(looks.dot(to_them) > 0.85, "{looks}, {to_them}");
            // No bone of it is out of line with the next: it bends, no more.
            for pair in body.bones.windows(2) {
                assert!(pair[0].ahead.dot(pair[1].ahead) > 0.9, "{}", pair[1].at);
                assert!(pair[0].up.dot(pair[1].up) > 0.85, "{}", pair[1].at);
            }
            // Its breast to them where its head begins.
            let last = &body.bones[body.bones.len() - 1];
            assert!(-last.up.dot(looks) > 0.7, "{}", last.up);
        });
    }

    #[test]
    fn its_buses_fly_nose_ahead_over_everything() {
        each(|dragon, _, track, terrain| {
            assert!(!dragon.buses.is_empty());
            assert!(!dragon.cars.is_empty());
            for bus in dragon.buses.iter().chain(dragon.cars) {
                for k in 0..60 {
                    let now = bus.every * k as f32 / 60.0;
                    let (at, soon) = (bus.at(now), bus.at(now + 0.1));
                    let way = (soon.translation - at.translation).normalize();
                    assert!((at.rotation * Vec3::NEG_X).dot(way) > 0.95);
                    let point = at.translation.xz();
                    let on = track.nearest(point);
                    let road = track.height_beside(&on);
                    assert!(at.translation.y > terrain.height(point).max(road) + 14.0);
                }
            }
        });
    }
}
