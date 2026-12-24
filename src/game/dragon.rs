//! What stands round Lomo del Dragón ([`Dragon`]), a motocross circuit from
//! a tournament of martial arts to a dragon's back: the dragon itself, whose
//! back is the track where the lap is up in the air
//! ([`BridgeStyle::Aloft`]), the tournament's gate, hall and drums, the
//! peaks of limestone, and seven orbs of light by the track.
//!
//! Its models are Meshy's (`docs/dragons-back-props.md`), in the pack
//! `dragon` (`tools/import_dragon.py`), as they come. Made here, in code: the
//! dragon, whose body follows the lap, whatever its line (its head and its
//! crest until their models come), and the orbs, on stands of their own till
//! then.
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"dragon": (...)`.
//!
//! [`BridgeStyle::Aloft`]: motorust_engine::world::scenery::BridgeStyle::Aloft

use std::f32::consts::{PI, TAU};

use bevy::light::NotShadowCaster;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::stands::{Model, Scattered, placed, scattered};
use motorust_engine::geometry::{random01, smoothstep};
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Prop, Scenery, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;

/// The folder of its models (`assets/models/dragon/`).
const PACK: &str = "dragon";

/// A dragon the lap runs along, and what is round it.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dragon {
    /// Where the lap is on its back, from its tail to its muzzle: a bridge
    /// aloft.
    pub body: Span,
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
    /// How far out it goes (m), and how long a round takes it (s).
    pub radius: f32,
    pub every: f32,
}

impl Round {
    /// Where it is `now` seconds on, its nose ahead, leaning into its turn.
    fn at(&self, now: f32) -> Transform {
        let turn = TAU * now / self.every;
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let ahead = Vec3::Y.cross(out);
        Transform::from_translation(
            self.center + self.radius * out + (3.0 * turn).sin() * 1.5 * Vec3::Y,
        )
        // (Its nose, as made, to its left: -X.)
        .looking_to(ahead.cross(Vec3::Y), Vec3::Y - 0.12 * out)
    }
}

/// What flies its round.
#[derive(Component)]
struct Flying(Round);

/// Flies what flies.
pub struct DragonPlugin;

impl Plugin for DragonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, fly);
    }
}

fn fly(time: Res<Time>, mut flying: Query<(&Flying, &mut Transform)>) {
    for (flying, mut transform) in &mut flying {
        *transform = flying.0.at(time.elapsed_secs());
    }
}

/// Its scales, two shades of them, its back's and its belly's, as its head
/// has them, and its whiskers'.
const SCALES: [Color; 2] = [Color::srgb(0.17, 0.36, 0.23), Color::srgb(0.23, 0.44, 0.28)];
const BACK: [Color; 2] = [Color::srgb(0.22, 0.42, 0.27), Color::srgb(0.33, 0.54, 0.34)];
const BELLY: [Color; 2] = [Color::srgb(0.76, 0.68, 0.48), Color::srgb(0.68, 0.59, 0.4)];
const WHISKER: Color = Color::srgb(0.72, 0.55, 0.28);
/// A ramp's lip, pale, to be seen coming.
const LIP: Color = Color::srgb(0.85, 0.78, 0.55);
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
const DEPTH: f32 = 9.0;
const TAIL: f32 = 130.0;
/// Its neck: how deep it is where its head begins (m), and from how far back
/// it grows so.
const NECK: (f32, f32) = (14.5, 80.0);
/// Its head, as made, along it: from the middle of it back to where the neck
/// ends in it, and on to the tip of its muzzle (m).
const NAPE: f32 = 8.0;
const MUZZLE: f32 = 17.2;
/// The top of its head along its middle, as made: how far ahead of its
/// middle, and how high (m).
const CROWN: [(f32, f32); 7] = [
    (-5.2, 8.0),
    (0.4, 7.1),
    (4.1, 5.4),
    (7.9, 3.3),
    (11.6, -0.7),
    (15.4, -3.7),
    (17.2, -4.5),
];
/// How far under its crown its face is pressed flat under the road (m), and
/// how far under the road its top is, not to come through it.
const PRESSED: f32 = 6.0;
const UNDER: f32 = 0.12;
/// How far down its neck goes as made (m under its middle), cut there: the
/// body comes to it from behind.
const THROAT: f32 = -11.0;
/// How deep its jaw is, as a share of how it was made, and how much higher
/// the tip of its muzzle is held (m).
const JAW: f32 = 0.7;
const RAISED: f32 = 1.0;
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

/// The dragon, along its lap.
struct Body<'a> {
    track: &'a Track,
    from: f32,
    length: f32,
}

impl<'a> Body<'a> {
    fn new(track: &'a Track, dragon: &Dragon) -> Self {
        let lap = track.lap_length();
        Self {
            track,
            from: dragon.body.from,
            length: dragon.body.length(lap),
        }
    }

    /// The points of the lap's centre line on it, from its tail on.
    fn indices(&self) -> Vec<usize> {
        let first = self.track.index_at(self.from);
        let count = (self.length / self.track.step_length()).round() as usize;
        (0..=count)
            .map(|k| (first + k) % self.track.sample_count())
            .collect()
    }

    /// Where the middle of its head is, and where its neck ends in it (m
    /// along it).
    fn head_at(&self) -> f32 {
        self.length + 1.0 - MUZZLE
    }

    /// Where its brow is, the bikes' lip off it: the last of its back they
    /// ride on at speed, its face hanging ahead of it.
    fn lip(&self) -> f32 {
        let step = self.track.step_length();
        let near = (NAPE / step) as usize + 1;
        let rows = self.indices();
        let from = (self.head_at() / step) as usize - near;
        let highest = (from..rows.len()).max_by(|&a, &b| {
            let jump = |row: usize| self.track.jump_at(rows[row]);
            jump(a).total_cmp(&jump(b))
        });
        highest.map_or(self.head_at(), |row| row as f32 * step)
    }

    fn nape(&self) -> f32 {
        self.head_at() - NAPE
    }

    /// How deep it is `at` metres along it: its tail thin, its neck deep.
    fn depth(&self, at: f32) -> f32 {
        let (neck, from) = NECK;
        let tail = 1.0.lerp(DEPTH, smoothstep(0.0, TAIL, at));
        tail + (neck - DEPTH) * smoothstep(self.nape() - from, self.nape(), at)
    }

    /// How far out its brim is from the middle (m).
    fn brim(&self) -> f32 {
        self.track.wall() + BRIM
    }

    /// A point of its section at point `index` of the lap, `at` metres along
    /// it, on the left (`side` 1) or the right, and which way it faces there.
    fn section(&self, index: usize, at: f32, side: f32, ring: usize) -> (Vec3, Vec3) {
        let (brim, depth) = (self.brim(), self.depth(at));
        let edge = self.track.surface_point(index, side * self.track.wall());
        let middle = self.track.surface_point(index, 0.0);
        let away = (edge - middle).with_y(0.0).normalize_or_zero();
        let place = |ring: usize| {
            let (out, down) = SECTION[ring];
            // From its brim, tilted as the road, to level at its belly.
            let top = middle.y + (edge.y - middle.y) * (1.0 - down);
            middle.with_y(top - depth * down) + away * brim * out
        };
        let before = place(ring.saturating_sub(1));
        let after = place((ring + 1).min(SECTION.len() - 1));
        let down = after - before;
        // Square to it: outwards and up.
        let facing = away * -down.y + Vec3::Y * down.dot(away);
        (place(ring), facing.normalize_or(Vec3::NEG_Y))
    }

    /// Its flanks and its belly; over its head, the brim of its back alone.
    fn flanks(&self, mesh: &mut MeshBuilder) {
        let step = self.track.step_length();
        let ridden = (self.lip() / step).round() as usize;
        for (row, pair) in self.indices().windows(2).take(ridden).enumerate() {
            let at = [row as f32 * step, (row + 1) as f32 * step];
            let rings = match at[1] < self.nape() + 2.0 {
                true => SECTION.len() - 1,
                false => 1,
            };
            for side in [1.0, -1.0] {
                for ring in 0..rings {
                    let corner = |end: usize, ring: usize| {
                        let (point, facing) = self.section(pair[end], at[end], side, ring);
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

    /// Which way the lap goes at point `index`, on the flat.
    fn ahead(&self, index: usize) -> Vec3 {
        let next = (index + 1) % self.track.sample_count();
        let way = self.track.offset_point(next, 0.0) - self.track.offset_point(index, 0.0);
        Vec3::new(way.x, 0.0, way.y).normalize_or_zero()
    }

    /// Its back, which the bikes ride on, its jumps and all.
    fn back(&self, mesh: &mut MeshBuilder) {
        let step = self.track.step_length();
        let ridden = (self.lip() / step).round() as usize;
        for (row, pair) in self.indices().windows(2).take(ridden).enumerate() {
            let at = [row as f32 * step, (row + 1) as f32 * step];
            let climbs = self.track.jump_at(pair[1]) - self.track.jump_at(pair[0]);
            let next = self
                .track
                .jump_at((pair[1] + 1) % self.track.sample_count());
            let lip = climbs > 0.03 && next - self.track.jump_at(pair[1]) < 0.03;
            let across = |end: usize, k: usize| match k {
                // (Its brim as its section has it, just past the walls.)
                0 => self.section(pair[end], at[end], -1.0, 0).0,
                ACROSS => self.section(pair[end], at[end], 1.0, 0).0,
                _ => {
                    let share = 2.0 * k as f32 / ACROSS as f32 - 1.0;
                    let lateral = share * self.track.wall() * 1.1;
                    self.track.surface_point(pair[end], lateral)
                }
            };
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
                        let color = match lip {
                            true => LIP,
                            false => BACK[0].mix(&BACK[1], shade),
                        };
                        mesh.triangle(
                            [middle, left, right].map(|(along, k)| (corner(along, k), Vec2::ZERO)),
                            Vec3::Y,
                            color,
                        );
                    }
                }
            }
        }
    }

    /// The plates of its crest, along both edges of its back, leaning to its
    /// tail, small at either end; none on its head, but its horns.
    fn crest(&self) -> Vec<Transform> {
        let indices = self.indices();
        let step = self.track.step_length();
        let every = (PLATES / step).round().max(1.0) as usize;
        let mut plates = Vec::new();
        for (number, row) in (every..indices.len()).step_by(every).enumerate() {
            let at = row as f32 * step;
            if at > self.nape() - 4.0 {
                break;
            }
            let size = (0.5 + 0.65 * smoothstep(0.0, TAIL, at))
                * if number % 2 == 0 { 1.0 } else { 0.72 }
                * 1.0.lerp(1.4, smoothstep(self.nape() - 60.0, self.nape() - 10.0, at));
            let ahead = self.ahead(indices[row]);
            for side in [1.0, -1.0] {
                let brim = self.section(indices[row], at, side, 0).0;
                let out = self.section(indices[row], at, side, 1).0;
                let away = (out - brim).with_y(0.0).normalize_or_zero();
                let up = (Vec3::Y + 0.25 * away).normalize();
                plates.push(Transform {
                    translation: brim.lerp(out, 0.55) - 0.25 * size * up,
                    // (Its tip curls to its +X.)
                    rotation: Quat::from_mat3(&Mat3::from_cols(-ahead, up, up.cross(ahead))),
                    scale: Vec3::splat(size),
                });
            }
        }
        plates
    }

    /// Its legs, hanging under it, a pair at each of `pairs` (m along the
    /// lap).
    fn legs(&self, pairs: &[f32]) -> Vec<Transform> {
        let lap = self.track.lap_length();
        (pairs.iter())
            .flat_map(|along| {
                let index = self.track.index_at(*along);
                let at = (along - self.from).rem_euclid(lap);
                let ahead = self.ahead(index);
                [1.0, -1.0].map(|side| {
                    let hip = self.section(index, at, side, 3).0;
                    let away = side * Vec3::Y.cross(ahead);
                    let back = (ahead + 0.35 * away).normalize();
                    // (Its hip is at its top, behind; its toes ahead.)
                    let turned = Transform::IDENTITY.looking_to(-back, Vec3::Y).rotation;
                    Transform::from_translation(hip + 1.2 * ahead - LEG * Vec3::Y - 1.8 * away)
                        .with_rotation(turned)
                })
            })
            .collect()
    }

    /// Its head, from the piece `made` of the pack: up to its brow, its crown
    /// is the road itself, flat under it from wall to wall, its horns either
    /// side; past it its face is as made, hanging ahead over the ground.
    fn head(&self, made: &Mesh) -> Mesh {
        let mut mesh = made.clone();
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        else {
            return mesh;
        };
        // (A piece stands on its lowest point; here, round its middle.)
        let low = points.iter().fold(f32::MAX, |low, p| low.min(p[1]));
        let high = points.iter().fold(f32::MIN, |high, p| high.max(p[1]));
        let middle = (low + high) / 2.0;
        for point in points.iter_mut() {
            let [x, y, z] = *point;
            *point = self.on_head(x, y - middle, z).into();
        }
        mesh.compute_normals();
        mesh
    }

    /// Where the point `x`, `y`, `z` of its head as made, from its middle, is.
    fn on_head(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let wall = self.track.wall();
        let brow = self.lip() - self.head_at();
        let y = match y < THROAT {
            true => THROAT + 0.3 * (y - THROAT),
            false => y,
        };
        let mut under = crown(z) - y;
        // (Its horns, past the walls.)
        let x = match under < 0.0 && x.abs() > 0.6 * wall {
            true => x.signum() * x.abs().max(wall + 0.6),
            false => x,
        };
        // Pressed flat where it is ridden; not its face.
        let ridden = 1.0 - smoothstep(brow, brow + 3.0, z);
        if x.abs() < wall + 1.0 && under < PRESSED {
            under = under
                .max(0.0)
                .lerp(under.max(0.0).powi(2) / PRESSED, ridden);
        }
        // Its jaw a little shallower, clear of the ground.
        let jaw = smoothstep(6.0, 11.0, z) * (under - 3.0).max(0.0);
        under -= (1.0 - JAW) * jaw;
        let mut at = self.over(self.head_at() + z, x);
        if z > brow {
            let own = self.over(self.lip(), 0.0).y + crown(z) - crown(brow)
                + RAISED * smoothstep(8.0, MUZZLE, z);
            // (Nor over the road down it, for who rides it slowly; its very
            // tip is past the ledge.)
            at.y = if z < MUZZLE - 3.0 {
                own.min(at.y + 0.1)
            } else {
                own
            };
        }
        at - (under + UNDER) * Vec3::Y
    }

    /// The point of the road `at` metres along it and `lateral` to the left,
    /// as high as its middle is there.
    fn over(&self, at: f32, lateral: f32) -> Vec3 {
        let step = self.track.step_length();
        let along = (self.from + at).rem_euclid(self.track.lap_length()) / step;
        let first = along.floor() as usize % self.track.sample_count();
        let next = (first + 1) % self.track.sample_count();
        let point = |index: usize| {
            let flat = self.track.offset_point(index, lateral);
            flat.extend(self.track.surface_point(index, 0.0).y).xzy()
        };
        point(first).lerp(point(next), along.fract())
    }

    /// Its whiskers, from either side of its muzzle, back past its cheeks.
    fn whiskers(&self, mesh: &mut MeshBuilder) {
        let at = self.head_at() + 13.5;
        let ahead = self.ahead(self.track.index_at(self.from + at));
        for side in [1.0, -1.0] {
            let from = self.on_head(side * 3.4, crown(13.5) - 2.6, 13.5);
            let away = side * Vec3::Y.cross(ahead);
            let whisker: Vec<Vec3> = (0..=10)
                .map(|k| {
                    let t = k as f32 / 10.0;
                    from + away * (13.0 * t) + Vec3::Y * (1.1 * (1.5 * PI * t).sin() - 0.8 * t)
                        - ahead * (15.0 * t * t)
                })
                .collect();
            tube(mesh, &whisker, 0.42, 0.08, WHISKER);
        }
    }
}

/// How high the top of its head is as made, `z` metres ahead of its middle.
fn crown(z: f32) -> f32 {
    let after = CROWN.iter().position(|&(at, _)| at > z);
    match after {
        Some(0) => CROWN[0].1,
        Some(k) => {
            let ((a, low), (b, high)) = (CROWN[k - 1], CROWN[k]);
            low.lerp(high, (z - a) / (b - a))
        }
        None => CROWN[CROWN.len() - 1].1,
    }
}

/// A tube through `points`, from `thick` to `thin` metres of radius.
fn tube(mesh: &mut MeshBuilder, points: &[Vec3], thick: f32, thin: f32, color: Color) {
    const ROUND: usize = 7;
    let last = points.len() - 1;
    let ring = |k: usize| {
        let way = (points[(k + 1).min(last)] - points[k.saturating_sub(1)]).normalize_or_zero();
        let across = way.any_orthonormal_vector();
        let up = way.cross(across);
        let radius = thick.lerp(thin, k as f32 / last as f32);
        (0..=ROUND).map(move |n| {
            let round = TAU * n as f32 / ROUND as f32;
            let facing = across * round.cos() + up * round.sin();
            (points[k] + radius * facing, facing, Vec2::ZERO)
        })
    };
    for k in 0..last {
        let near: Vec<_> = ring(k).collect();
        // (From one ring to the next, the corners closest together.)
        let far: Vec<_> = ring(k + 1).collect();
        let turn = (0..ROUND)
            .min_by(|&a, &b| {
                let apart = |turn: usize| (far[turn].1 - near[0].1).length();
                apart(a).total_cmp(&apart(b))
            })
            .unwrap_or(0);
        let same = far[(turn + 1) % ROUND].1.dot(near[1].1)
            >= far[(turn + ROUND - 1) % ROUND].1.dot(near[1].1);
        let of = |n: usize| match same {
            true => far[(turn + n) % ROUND],
            false => far[(turn + ROUND * 2 - n) % ROUND],
        };
        for n in 0..ROUND {
            mesh.smooth_quad([near[n], near[n + 1], of(n + 1), of(n)], color);
        }
    }
}

/// What stands round it, and where.
fn stood(track: &Track, terrain: &Terrain, dragon: &Dragon) -> Vec<(DragonModel, Transform)> {
    (dragon.props.iter())
        .map(|prop| (prop.model, placed(track, terrain, prop)))
        .chain((dragon.rows.iter()).flat_map(|row| scattered(track, terrain, row)))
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
        body.flanks(&mut skin);
        body.back(&mut skin);
        body.whiskers(&mut skin);
        // (No tree before its face.)
        let mut taken = Vec::new();
        for (ahead, clear) in [(-6.0, 26.0), (22.0, 28.0), (46.0, 26.0), (70.0, 22.0)] {
            taken.push((body.over(body.head_at() + ahead, 0.0).xz(), clear));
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
        for (piece, frames) in [
            (PLATE_PIECE, body.crest()),
            (LEG_PIECE, body.legs(self.legs)),
        ] {
            for frame in frames {
                world.spawn((pack.piece(piece).drawn(), lit.clone(), frame));
            }
        }
        for bus in self.buses {
            let drawn = pack.piece(BUS_PIECE).drawn();
            world.spawn((drawn, lit.clone(), bus.at(0.0), Flying(*bus)));
        }
        let made = &pack.piece(HEAD_PIECE).mesh;
        if let Some(head) = assets.meshes.get(made).map(|made| body.head(made)) {
            world.spawn((Mesh3d(assets.meshes.add(head)), lit.clone()));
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
        world.spawn((
            Mesh3d(assets.meshes.add(skin.build())),
            MeshMaterial3d(assets.materials.add(StandardMaterial {
                perceptual_roughness: 0.62,
                reflectance: 0.3,
                ..default()
            })),
        ));
        taken
    }
}

#[cfg(test)]
mod tests {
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
            assert_eq!(
                (aloft[0].span.from, aloft[0].span.to),
                (dragon.body.from, dragon.body.to)
            );
            // Its back is the road itself, out to the walls and past them.
            let body = Body::new(track, dragon);
            let mut back = MeshBuilder::default();
            body.back(&mut back);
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
            body.flanks(&mut mesh);
            body.whiskers(&mut mesh);
            let mut all = points(mesh);
            all.extend(of(&body.head(&piece(HEAD_PIECE))));
            for (name, frames) in [
                (PLATE_PIECE, body.crest()),
                (LEG_PIECE, body.legs(dragon.legs)),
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
                    // (Its muzzle's tip is over the road's foot, that begins
                    // under the ledge the bikes come off.)
                    let tip = track.index_at(dragon.body.to);
                    if index.abs_diff(tip) < 6 && point.y < track.elevations()[tip - 2] {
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
    fn the_ground_lies_low_under_the_dragon_but_at_its_ends() {
        each(|dragon, _, track, terrain| {
            let body = Body::new(track, dragon);
            let step = track.step_length();
            let mut high: f32 = 0.0;
            for (row, index) in body.indices().into_iter().enumerate() {
                let at = row as f32 * step;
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
    fn its_head_is_under_the_road_from_wall_to_wall() {
        each(|dragon, _, track, _| {
            let body = Body::new(track, dragon);
            let head = of(&body.head(&piece(HEAD_PIECE)));
            let mut near = 0;
            for point in &head {
                let on = track.nearest_at(point.xz(), point.y);
                if on.distance < track.wall() {
                    let under = track.height_beside(&on) - point.y;
                    // (Its brow and its muzzle, flown over, about it.)
                    let lip = track.index_at(body.from + body.lip());
                    let over = if on.index < lip { 0.1 } else { 0.6 };
                    assert!(under > -over, "{point}: {under}");
                    near += (under < 0.6) as usize;
                }
            }
            // Much of it just under it: its crown and its muzzle.
            assert!(near > 60, "{near}");
        });
    }

    #[test]
    fn its_buses_fly_nose_ahead_over_everything() {
        each(|dragon, _, track, terrain| {
            assert!(!dragon.buses.is_empty());
            for bus in dragon.buses {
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
