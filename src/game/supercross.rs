//! The stadium round a supercross track ([`Supercross`]): a bowl of two
//! stands under a ring of roof, full of people, by night. Built here, from
//! the shape of its floor: the boards round it, the steps, the ribbon of
//! light along the upper stand, the roof, the beams of its floodlights, the
//! screens' pictures and the flames. Of Meshy's models (the pack
//! `supercross`, prepared by `tools/import_supercross.py`, see
//! `docs/supercross-props.md`), the fans nearest the floor, the trusses with
//! the lamps, the boxes, the screens and what stands on the floor; the rest
//! of the fans are cards with a picture of the same ones
//! (`tools/make_supercross_pictures.py`).
//!
//! The track, the earth it is on and its heaps are the engine's
//! ([`Soil::Arena`]); foam blocks line it ([`Blocks`]).
//!
//! A theme of the game's (see [`motorust_engine::world::themes`]): a
//! circuit's file writes it in its `themes` as `"supercross": (...)`.
//!
//! [`Soil::Arena`]: motorust_engine::world::scenery::Soil::Arena

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler,
    ImageSamplerDescriptor, ImageType,
};
use bevy::light::NotShadowCaster;
use bevy::math::Affine2;
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;

use crate::game::motocross::SPONSORS;
use crate::game::stands::{Model, placed};
use motorust_engine::geometry::{forward, random01};
use motorust_engine::sound::Watching;
use motorust_engine::track::Track;
use motorust_engine::world::lettering::sign_image;
use motorust_engine::world::prop_pack::{PropPack, facing};
use motorust_engine::world::props::Footprint;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Prop, Scenery, Side, Span};
use motorust_engine::world::terrain::Terrain;
use motorust_engine::world::themes::Theme;
use motorust_engine::world::{Assets3d, generate_mipmaps};

/// The pack of its models, in `assets/models/`, and its pictures.
const PACK: &str = "supercross";
const FANS: &str = "models/supercross/fans.png";
const SCREENS: &str = "models/supercross/screens.jpg";

/// A supercross track's stadium.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Supercross {
    pub floor: Floor,
    /// What stands on the floor, or over the track.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub props: &'static [Prop<SxModel>],
    /// Where foam blocks line the track.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub blocks: &'static [Blocks],
    /// Pairs of cannons that throw flames, either side of the track.
    #[serde(deserialize_with = "motorust_engine::circuits::data::leak", default)]
    pub flames: &'static [Flames],
    /// How far along the lap the track passes over itself, if it does: the
    /// deck there is held up by the bridge's model.
    #[serde(default)]
    pub bridge: Option<f32>,
}

/// The floor: a rectangle with its corners rounded, up to the boards round
/// it.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Floor {
    pub center: Vec2,
    /// Half of how wide (x) and how long (z) it is (m).
    pub half: Vec2,
    /// How far round its corners go (m).
    pub corner: f32,
}

/// Foam blocks end to end along a side of a stretch of the track.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blocks {
    pub span: Span,
    pub side: Side,
}

/// Flames either side of the track, `lateral` metres from its middle, each
/// time one of them begins `after` that many seconds.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flames {
    pub along: f32,
    pub lateral: f32,
    #[serde(default)]
    pub after: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
pub enum SxModel {
    TuffBlock,
    CrowdCheer,
    CrowdSeated,
    FinishArch,
    BigScreen,
    RoofTruss,
    Tunnel,
    Bridge,
    Scoreboard,
    LightMast,
    SkyBoxes,
    FlameCannon,
    Speakers,
    CameraCrane,
    Podium,
    Loader,
    MedicCart,
    Photographers,
    Trophy,
}

use SxModel::*;

impl SxModel {
    #[cfg(test)]
    const ALL: [SxModel; 19] = [
        TuffBlock,
        CrowdCheer,
        CrowdSeated,
        FinishArch,
        BigScreen,
        RoofTruss,
        Tunnel,
        Bridge,
        Scoreboard,
        LightMast,
        SkyBoxes,
        FlameCannon,
        Speakers,
        CameraCrane,
        Podium,
        Loader,
        MedicCart,
        Photographers,
        Trophy,
    ];
}

impl Model for SxModel {
    fn piece(self) -> &'static str {
        match self {
            TuffBlock => "sx_tuff_block",
            CrowdCheer => "sx_crowd_cheer",
            CrowdSeated => "sx_crowd_seated",
            FinishArch => "sx_finish_arch",
            BigScreen => "sx_big_screen",
            RoofTruss => "sx_roof_truss",
            Tunnel => "sx_tunnel",
            Bridge => "sx_bridge",
            Scoreboard => "sx_scoreboard",
            LightMast => "sx_light_mast",
            SkyBoxes => "sx_sky_boxes",
            FlameCannon => "sx_flame_cannon",
            Speakers => "sx_speakers",
            CameraCrane => "sx_camera_crane",
            Podium => "sx_podium",
            Loader => "sx_loader",
            MedicCart => "sx_medic_cart",
            Photographers => "sx_photographers",
            Trophy => "sx_trophy",
        }
    }

    fn sunk(self) -> f32 {
        match self {
            // On the podium's highest step.
            Trophy => -1.2,
            Tunnel => 0.05,
            _ => 0.03,
        }
    }

    fn reach(self) -> f32 {
        match self {
            FinishArch | Bridge | Trophy => 0.0,
            Tunnel => 6.0,
            BigScreen => 7.5,
            LightMast => 1.4,
            CameraCrane => 4.0,
            Podium => 4.0,
            Loader => 2.6,
            MedicCart => 1.7,
            Photographers => 1.0,
            _ => 1.0,
        }
    }
}

/// The lower stand: how high the boards before it are, how far behind them
/// its first row begins, how many rows it has, how deep and how high each is
/// (m).
const BOARDS: f32 = 2.4;
const LOWER: Stand = Stand {
    from: 1.6,
    foot: BOARDS,
    rows: 20,
    deep: 0.95,
    rise: 0.42,
};
/// The upper stand, over the boxes and the way round behind the lower one.
const UPPER: Stand = Stand {
    from: 19.2,
    foot: 20.2,
    rows: 22,
    deep: 0.9,
    rise: 0.62,
};
/// The front of the upper stand, a band of light along it: from how much
/// lower than its first row to how much higher (m).
const RIBBON: (f32, f32) = (-1.5, 0.9);
/// The roof: a ring from this far behind the boards, on the wall behind the
/// upper stand, to this near over the floor, and how high at each (m); and
/// how thick.
const ROOF_BACK: (f32, f32) = (41.0, 42.0);
const ROOF_FRONT: (f32, f32) = (7.0, 47.0);
const ROOF_THICK: f32 = 1.4;
/// How far apart the points round the bowl are, about (m), on its sides, and
/// how many each corner has.
const BAY: f32 = 7.5;
const CORNER_BAYS: usize = 9;

/// A stand: rows of steps.
#[derive(Clone, Copy)]
struct Stand {
    from: f32,
    foot: f32,
    rows: usize,
    deep: f32,
    rise: f32,
}

impl Stand {
    /// How far behind the boards row `k` begins, and how high its step is
    /// (m).
    fn row(&self, k: usize) -> (f32, f32) {
        let k = k as f32;
        (self.from + k * self.deep, self.foot + k * self.rise)
    }
}

/// A point round the floor's edge, and which way is out from there.
#[derive(Clone, Copy, Debug)]
struct Edge {
    at: Vec2,
    out: Vec2,
}

impl Edge {
    /// The point `back` metres behind the boards here, `high` up from the
    /// floor at `ground`.
    fn point(&self, back: f32, high: f32) -> Vec3 {
        let at = self.at + self.out * back;
        Vec3::new(at.x, high, at.y)
    }
}

impl Floor {
    /// The points round its edge, all the way round, the last where the
    /// first is: its sides cut at the points `cuts` too (x, z of each).
    fn edges(&self, cuts: &[Vec2]) -> Vec<Edge> {
        let straight = self.half - self.corner;
        let mut edges = Vec::new();
        // Each side and the corner after it: out of the floor to +X, +Z, -X
        // and -Z.
        for side in 0..4 {
            let out = Vec2::from_angle(side as f32 * FRAC_PI_2).round();
            let along = out.perp();
            let (far, long) = match side % 2 {
                0 => (self.half.x, straight.y),
                _ => (self.half.y, straight.x),
            };
            let middle = self.center + out * far;
            let count = (2.0 * long / BAY).ceil() as usize;
            let mut at: Vec<f32> = (0..=count)
                .map(|k| (2.0 * k as f32 / count as f32 - 1.0) * long)
                .collect();
            at.extend((cuts.iter()).filter_map(|cut| {
                let from = *cut - middle;
                let s = from.dot(along);
                (from.dot(out).abs() < 0.5 && s.abs() < long).then_some(s)
            }));
            at.sort_by(f32::total_cmp);
            at.dedup_by(|a, b| (*a - *b).abs() < 0.01);
            edges.extend(at.into_iter().map(|s| Edge {
                at: middle + along * s,
                out,
            }));
            let pivot = middle - out * self.corner + along * long;
            edges.extend((1..CORNER_BAYS).map(|k| {
                let out = out.rotate(Vec2::from_angle(FRAC_PI_2 * k as f32 / CORNER_BAYS as f32));
                Edge {
                    at: pivot + out * self.corner,
                    out,
                }
            }));
        }
        edges.push(edges[0]);
        edges
    }

    /// Whether `point` is on it, `margin` metres from its edge or more.
    #[cfg(test)]
    fn holds(&self, point: Vec2, margin: f32) -> bool {
        let straight = self.half - self.corner;
        let past = ((point - self.center).abs() - straight).max(Vec2::ZERO);
        past.length() < self.corner - margin
    }
}

/// Places every `every` metres round the floor, `back` metres behind its
/// boards: where each is, and which way is out.
fn round(edges: &[Edge], back: f32, every: f32) -> Vec<Edge> {
    let points: Vec<Vec2> = edges.iter().map(|edge| edge.at + edge.out * back).collect();
    let lap: f32 = points.windows(2).map(|w| w[0].distance(w[1])).sum();
    let count = (lap / every).floor().max(1.0);
    let step = lap / count;
    let mut places = Vec::with_capacity(count as usize);
    let (mut gone, mut next) = (0.0, 0.5 * step);
    for (k, pair) in points.windows(2).enumerate() {
        let long = pair[0].distance(pair[1]);
        while next <= gone + long && places.len() < count as usize {
            let share = (next - gone) / long.max(1e-6);
            places.push(Edge {
                at: pair[0].lerp(pair[1], share),
                out: edges[k].out.lerp(edges[k + 1].out, share).normalize(),
            });
            next += step;
        }
        gone += long;
    }
    places
}

/// Where something opens the stand, as a tunnel does: nothing of the stand's
/// is there.
#[derive(Clone, Copy)]
struct Opening {
    at: Vec2,
    /// Which way out of the floor it goes.
    out: Vec2,
    /// How far either side of its middle it reaches, and how far back (m).
    half: f32,
    back: f32,
}

impl Opening {
    fn holds(&self, point: Vec2, margin: f32) -> bool {
        let from = point - self.at;
        from.dot(self.out.perp()).abs() < self.half + margin
            && from.dot(self.out) < self.back + margin
            && from.dot(self.out) > -20.0
    }

    /// Where its sides cross the floor's edge.
    fn cuts(&self, floor: &Floor) -> [Vec2; 2] {
        [-1.0, 1.0].map(|side| {
            let point = self.at + side * self.half * self.out.perp();
            // Out to the edge of the side it is in.
            let far = (floor.half * self.out.abs()).element_sum();
            let on = (point - floor.center).dot(self.out);
            point + self.out * (far - on)
        })
    }
}

/// The tunnels through the lower stand.
fn openings(props: &[Prop<SxModel>], place: impl Fn(&Prop<SxModel>) -> Transform) -> Vec<Opening> {
    (props.iter())
        .filter(|prop| prop.model == Tunnel)
        .map(|prop| {
            let frame = place(prop);
            // It faces the floor.
            let out = -(frame.rotation * Vec3::Z).xz().normalize();
            Opening {
                at: frame.translation.xz(),
                out,
                half: 5.0,
                back: 6.3,
            }
        })
        .collect()
}

const CONCRETE: Color = Color::srgb(0.3, 0.31, 0.34);
const DARK: Color = Color::srgb(0.09, 0.095, 0.115);
/// The seats, by blocks round the stands: seen where nobody sits, and
/// between the fans.
const SEATS: [Color; 3] = [
    Color::srgb(0.12, 0.17, 0.34),
    Color::srgb(0.13, 0.14, 0.17),
    Color::srgb(0.42, 0.18, 0.06),
];

/// The bowl round `edges`, `ground` high at the floor: the steps of both
/// stands, the wall between them, the one behind and the roof.
fn bowl(edges: &[Edge], ground: f32, openings: &[Opening]) -> Mesh {
    let mut mesh = MeshBuilder::default();
    for (k, pair) in edges.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let middle = (a.at + b.at) / 2.0;
        let out = (a.out + b.out).normalize();
        let out = Vec3::new(out.x, 0.0, out.y);
        let mut strip = |(back, high): (f32, f32), to: (f32, f32), facing: Vec3, color: Color| {
            let at = middle + out.xz() * ((back + to.0) / 2.0);
            if high < 15.0 && openings.iter().any(|opening| opening.holds(at, 0.0)) {
                return;
            }
            mesh.quad(
                [
                    a.point(back, ground + high),
                    b.point(back, ground + high),
                    b.point(to.0, ground + to.1),
                    a.point(to.0, ground + to.1),
                ]
                .map(|p| (p, Vec2::ZERO)),
                facing,
                color,
            );
        };
        // (Behind the boards, up to the first row.)
        strip((0.0, -0.5), (0.0, BOARDS), -out, DARK);
        strip((0.0, BOARDS), (LOWER.from, BOARDS), Vec3::Y, CONCRETE);
        let seats = SEATS[(k / 3) % SEATS.len()];
        for stand in [LOWER, UPPER] {
            for row in 0..stand.rows {
                let (from, high) = stand.row(row);
                let (to, over) = (from + stand.deep, high + stand.rise);
                strip((from, high), (to, high), Vec3::Y, CONCRETE);
                strip((to, high), (to, over), -out, seats);
            }
        }
        // Between them, the way round, and the upper one's underside.
        let (behind, high) = LOWER.row(LOWER.rows);
        strip((behind, high), (behind + 6.0, high), Vec3::Y, CONCRETE);
        let under = UPPER.foot + RIBBON.0;
        strip((behind + 6.0, high), (behind + 6.0, under), -out, DARK);
        strip(
            (UPPER.from, under),
            (behind + 6.0, under),
            Vec3::NEG_Y,
            DARK,
        );
        // The wall behind it all, and the roof: its underside, its front.
        let (last, top) = UPPER.row(UPPER.rows);
        strip((last, top), (ROOF_BACK.0, top), Vec3::Y, CONCRETE);
        strip((ROOF_BACK.0, top), ROOF_BACK, -out, DARK);
        strip(ROOF_BACK, ROOF_FRONT, Vec3::NEG_Y, DARK);
        let over = (ROOF_FRONT.0, ROOF_FRONT.1 + ROOF_THICK);
        strip(ROOF_FRONT, over, -out, CONCRETE);
        // (Its top, for whoever flies over it.)
        strip(over, (ROOF_BACK.0, ROOF_BACK.1 + ROOF_THICK), Vec3::Y, DARK);
        // The ribs under it.
        let rib = |back: f32, down: f32| {
            let share = (back - ROOF_BACK.0) / (ROOF_FRONT.0 - ROOF_BACK.0);
            a.point(back, ground + ROOF_BACK.1.lerp(ROOF_FRONT.1, share) - down)
        };
        mesh.beam(
            rib(ROOF_BACK.0, 0.5),
            rib(ROOF_FRONT.0, 0.5),
            0.5,
            1.0,
            Color::srgb(0.2, 0.21, 0.25),
        );
    }
    mesh.build()
}

/// The boards round the floor: each sponsor's.
fn boards(edges: &[Edge], ground: f32, openings: &[Opening]) -> [MeshBuilder; 5] {
    let mut faces: [MeshBuilder; 5] = Default::default();
    for (k, pair) in edges.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let middle = (a.at + b.at) / 2.0;
        if (openings.iter()).any(|opening| opening.holds(middle, 0.0)) {
            continue;
        }
        let out = Vec3::new(a.out.x + b.out.x, 0.0, a.out.y + b.out.y);
        // Read from the floor, going round it.
        let left = (b.at - a.at).perp_dot(a.out) > 0.0;
        let (from, to) = if left { (1.0, 0.0) } else { (0.0, 1.0) };
        let point = |edge: &Edge, high: f32| edge.point(-0.06, ground + high);
        faces[k % SPONSORS.len()].quad(
            [
                (point(&a, 0.25), Vec2::new(from, 1.0)),
                (point(&b, 0.25), Vec2::new(to, 1.0)),
                (point(&b, BOARDS - 0.25), Vec2::new(to, 0.0)),
                (point(&a, BOARDS - 0.25), Vec2::new(from, 0.0)),
            ],
            -out,
            Color::WHITE,
        );
    }
    faces
}

/// The band of light along the front of the upper stand: its words over and
/// over.
fn ribbon(edges: &[Edge], ground: f32) -> Mesh {
    const EVERY: f32 = 31.0;
    let mut mesh = MeshBuilder::default();
    let front = UPPER.from - 0.05;
    let mut gone = 0.0;
    for pair in edges.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let long = (a.at + a.out * front).distance(b.at + b.out * front);
        let out = Vec3::new(a.out.x + b.out.x, 0.0, a.out.y + b.out.y);
        let left = (b.at - a.at).perp_dot(a.out) > 0.0;
        let sign = if left { -1.0 } else { 1.0 };
        let (u, v) = (sign * gone / EVERY, sign * (gone + long) / EVERY);
        let point = |edge: &Edge, high: f32| edge.point(front, ground + UPPER.foot + high);
        mesh.quad(
            [
                (point(&a, RIBBON.0), Vec2::new(u, 1.0)),
                (point(&b, RIBBON.0), Vec2::new(v, 1.0)),
                (point(&b, RIBBON.1), Vec2::new(v, 0.0)),
                (point(&a, RIBBON.1), Vec2::new(u, 0.0)),
            ],
            -out,
            Color::WHITE,
        );
        gone += long;
    }
    mesh.build()
}

/// A card of ten fans (m), two rows of steps of them, and how far apart
/// they are along a row.
const CARD: Vec2 = Vec2::new(3.7, 3.0);
const CARD_EVERY: f32 = 3.72;
/// How the picture of the fans is cut (see
/// `tools/make_supercross_pictures.py`): sets of clothes across, and those
/// sitting over those on their feet.
const FAN_CLOTHES: u32 = 4;
/// How many cards' width of steps is left between blocks of seats, to walk
/// up: one in so many; and how many of the others are empty.
const AISLE_EVERY: usize = 9;
const EMPTY: f32 = 0.05;
/// How many of them are on their feet.
const CHEERING: f32 = 0.42;
/// In how many stretches each stand's fans are drawn, and in how many
/// groups those on their feet jump.
const STRETCHES: usize = 14;
const GROUPS: usize = 2;

/// The fans in the stands but the first rows', by stretches of each stand:
/// those sitting, and each group of those on their feet.
fn fans(edges: &[Edge], ground: f32, openings: &[Opening]) -> Vec<(Option<usize>, Mesh)> {
    let mut meshes = Vec::new();
    for (s, stand) in [LOWER, UPPER].into_iter().enumerate() {
        let mut parts: Vec<[MeshBuilder; GROUPS + 1]> =
            (0..STRETCHES).map(|_| Default::default()).collect();
        // (The first two rows of the lower stand are the models'.)
        for row in (if s == 0 { 2 } else { 0 }..stand.rows).step_by(2) {
            let (from, high) = stand.row(row);
            let back = from + 0.35;
            let places = round(edges, back, CARD_EVERY);
            let count = places.len();
            for (k, place) in places.into_iter().enumerate() {
                let random = |n: usize| random01((k * 131 + row * 17 + s * 7919 + n * 53) as u32);
                // The aisles run straight up: by where round the bowl.
                let turn = k as f32 / count as f32;
                let blocks = (stand.rows * 14 / AISLE_EVERY) as f32;
                let aisle = (turn * blocks).fract() < 0.9 / AISLE_EVERY as f32;
                if aisle
                    || random(0) < EMPTY
                    || openings.iter().any(|opening| opening.holds(place.at, 2.2))
                {
                    continue;
                }
                let cheering = random(1) < CHEERING;
                let column = (random(2) * FAN_CLOTHES as f32) as u32 % FAN_CLOTHES;
                let cell = Vec2::new(1.0 / FAN_CLOTHES as f32, 0.5);
                let (u, v) = (column as f32 * cell.x, if cheering { 0.5 } else { 0.0 });
                let (u, to) = match random(3) < 0.5 {
                    true => (u, u + cell.x),
                    false => (u + cell.x, u),
                };
                let across = place.out.perp() * CARD.x / 2.0;
                let foot = |side: f32| {
                    let at = place.at + side * across;
                    Vec3::new(at.x, ground + high, at.y)
                };
                let up = Vec3::Y * CARD.y;
                // Leaning back as the steps do, and lit from over the floor;
                // in the shade under the roof, higher up.
                let lean = Vec3::new(place.out.x, 0.0, place.out.y) * 0.9;
                let deep = row as f32 / stand.rows as f32;
                let shade = (0.98 - 0.4 * deep) * (0.82 + 0.3 * random(4));
                let color = Color::linear_rgb(shade, shade, shade * 1.04);
                let part = &mut parts[(turn * STRETCHES as f32) as usize % STRETCHES];
                let group = match cheering {
                    true => 1 + (random(5) * GROUPS as f32) as usize % GROUPS,
                    false => 0,
                };
                part[group].quad(
                    [
                        (foot(-1.0), Vec2::new(u, v + cell.y)),
                        (foot(1.0), Vec2::new(to, v + cell.y)),
                        (foot(1.0) + up + lean, Vec2::new(to, v)),
                        (foot(-1.0) + up + lean, Vec2::new(u, v)),
                    ],
                    -Vec3::new(place.out.x, 0.0, place.out.y),
                    color,
                );
            }
        }
        for part in parts {
            for (group, mesh) in part.into_iter().enumerate() {
                if !mesh.is_empty() {
                    meshes.push((group.checked_sub(1), mesh.build()));
                }
            }
        }
    }
    meshes
}

/// Where the models of fans in the lower stand's first two rows are: two
/// groups in three, sitting; the rest on their feet.
fn front_fans(edges: &[Edge], ground: f32, openings: &[Opening]) -> Vec<(SxModel, Transform)> {
    let (from, high) = LOWER.row(0);
    round(edges, from + 0.95, 3.9)
        .into_iter()
        .enumerate()
        .filter(|(k, place)| {
            k % 9 != 4 && !openings.iter().any(|opening| opening.holds(place.at, 2.2))
        })
        .map(|(k, place)| {
            let model = match random01(k as u32 * 37 + 5) < 0.4 {
                true => CrowdCheer,
                false => CrowdSeated,
            };
            let at = Vec3::new(place.at.x, ground + high, place.at.y);
            (
                model,
                Transform::from_translation(at).with_rotation(facing(-place.out)),
            )
        })
        .collect()
}

/// A row of models along the straight sides of the bowl, `back` metres
/// behind the boards and `high` up, each `long` metres long, their fronts to
/// the floor.
fn along_sides(floor: &Floor, back: f32, high: f32, long: f32, ground: f32) -> Vec<Transform> {
    let straight = floor.half - floor.corner;
    (0..4)
        .flat_map(|side| {
            let out = Vec2::from_angle(side as f32 * FRAC_PI_2).round();
            let (far, room) = match side % 2 {
                0 => (floor.half.x, straight.y),
                _ => (floor.half.y, straight.x),
            };
            let count = (2.0 * room / long).round().max(1.0) as usize;
            (0..count).map(move |k| {
                let along = (k as f32 + 0.5 - count as f32 / 2.0) * long;
                let at = floor.center + out * (far + back) + out.perp() * along;
                Transform::from_xyz(at.x, ground + high, at.y).with_rotation(facing(-out))
            })
        })
        .collect()
}

/// The lamps under a truss (as it is made): how many, how far apart, how
/// high over its lowest point and how far to its front (m).
const LAMPS: usize = 8;
const LAMPS_APART: f32 = 5.0;
const LAMP_HIGH: f32 = 1.3;
/// How far down a lamp's beam is seen, how wide it is at its lamp and at its
/// end (m), and how bright it is at the lamp.
const BEAM: f32 = 34.0;
const BEAM_WIDE: (f32, f32) = (0.7, 5.5);
const BEAM_LIGHT: f32 = 0.036;

/// The light of the lamps of the trusses at `trusses`: the lamps' glass, and
/// their beams in the air, down onto the floor and fading.
fn lights(trusses: &[Transform]) -> (Mesh, Mesh) {
    const ROUND: usize = 7;
    let (mut glass, mut beams) = (MeshBuilder::default(), MeshBuilder::default());
    for truss in trusses {
        let front = truss.rotation * Vec3::Z;
        let aim = (front * 0.75 - Vec3::Y).normalize();
        let right = truss.rotation * Vec3::X;
        let up = right.cross(aim);
        for k in 0..LAMPS {
            let x = (k as f32 + 0.5 - LAMPS as f32 / 2.0) * LAMPS_APART;
            // (It sags a little in its middle.)
            let sag = 2.2 * (x / 20.0).powi(2);
            let lamp =
                truss.translation + truss.rotation * Vec3::new(x, LAMP_HIGH + sag, 1.2) + aim * 0.6;
            let ring = |k: usize, wide: f32, down: f32| {
                let (sin, cos) = (TAU * k as f32 / ROUND as f32).sin_cos();
                lamp + aim * down + (right * cos + up * sin) * wide
            };
            for j in 0..ROUND {
                glass.triangle(
                    [lamp, ring(j, 1.15, 0.0), ring(j + 1, 1.15, 0.0)].map(|p| (p, Vec2::ZERO)),
                    aim,
                    Color::WHITE,
                );
                if k % 2 == 1 {
                    continue;
                }
                let (lit, dark) = (
                    Color::linear_rgb(0.9 * BEAM_LIGHT, 0.95 * BEAM_LIGHT, 1.1 * BEAM_LIGHT),
                    Color::BLACK,
                );
                beams.shaded_quad(
                    [
                        (ring(j, BEAM_WIDE.0, 0.0), Vec2::ZERO, lit),
                        (ring(j + 1, BEAM_WIDE.0, 0.0), Vec2::ZERO, lit),
                        (ring(j + 1, BEAM_WIDE.1, BEAM), Vec2::ZERO, dark),
                        (ring(j, BEAM_WIDE.1, BEAM), Vec2::ZERO, dark),
                    ],
                    ring(j, 1.0, 0.0) - lamp,
                );
            }
        }
    }
    (glass.build(), beams.build())
}

/// The screens of a model (as it is made): the middle of each, which way
/// round it faces (rad, from its front), and its size (m).
fn screens_of(model: SxModel) -> Vec<(Vec3, f32, Vec2)> {
    match model {
        BigScreen => vec![(Vec3::new(0.0, 9.83, 1.02), 0.0, Vec2::new(14.6, 7.3))],
        Scoreboard => (0..4)
            .map(|k| {
                let turn = k as f32 * FRAC_PI_2;
                let middle = Quat::from_rotation_y(turn) * Vec3::new(0.0, 5.9, 5.2);
                (middle, turn, Vec2::new(7.6, 3.8))
            })
            .collect(),
        Podium => vec![(Vec3::new(0.0, 3.3, -2.25), 0.0, Vec2::new(3.8, 1.9))],
        _ => Vec::new(),
    }
}

/// How many pictures the screens' has, one over another, and how long each
/// is shown (s).
const PICTURES: usize = 4;
const SHOWN: f32 = 3.2;

/// The face of a screen, over the first picture.
fn screen_mesh(screens: &[(Transform, Vec3, f32, Vec2)]) -> Mesh {
    let mut mesh = MeshBuilder::default();
    for &(frame, middle, turn, size) in screens {
        let around = frame.rotation * Quat::from_rotation_y(turn);
        let middle = frame.transform_point(middle);
        let (right, half) = (around * Vec3::X, frame.scale.x * size / 2.0);
        let corner = |x: f32, y: f32| {
            (
                middle + right * x * half.x + Vec3::Y * y * half.y,
                Vec2::new((x + 1.0) / 2.0, (1.0 - y) / 2.0 / PICTURES as f32),
            )
        };
        mesh.quad(
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
            around * Vec3::Z,
            Color::WHITE,
        );
    }
    mesh.build()
}

/// A block of foam is this long, with this much between two, and stands
/// this far past where the bikes go (m).
const BLOCK: f32 = 2.4;
const BLOCK_GAP: f32 = 0.12;
const BLOCK_OUT: f32 = 0.38;
/// How deep in the earth it is (m): down to the ground the track lies on.
const BLOCK_SUNK: f32 = 0.15;
/// How many of them are one mesh.
const BLOCKS_TOGETHER: usize = 36;

/// Where the blocks of `run` lie: on the track's own earth, up and down over
/// its jumps with it.
fn blocks(track: &Track, run: &Blocks) -> Vec<Transform> {
    let side = run.side.sign();
    let lap = track.lap_length();
    let step = track.step_length();
    let edge = |along: f32| {
        // Between a point of the lap and the next.
        let before = (along / step).floor() * step;
        let at = |along: f32| {
            let index = track.index_at(along);
            track.surface_point(index, side * (track.wall_at(index) + BLOCK_OUT))
        };
        at(before).lerp(at(before + step), (along - before) / step)
    };
    let mut placed = Vec::new();
    let (mut along, end) = (run.span.from, run.span.from + run.span.length(lap));
    while along < end {
        // As far along the lap as takes it its own length along the edge:
        // more round the inside of a bend.
        let from = edge(along);
        let mut to = along + 0.5;
        while edge(to).distance(from) < BLOCK + BLOCK_GAP && to < along + 8.0 {
            to += 0.05;
        }
        let next = edge(to);
        let ahead = (next - from).normalize_or(Vec3::NEG_Z);
        let middle = (from + next) / 2.0;
        // Its front, long side, to the track.
        let across = track.offset_point(track.index_at(along.rem_euclid(lap)), 0.0) - middle.xz();
        let front = Vec3::new(across.x, 0.0, across.y).reject_from(ahead);
        let front = front.normalize_or(Vec3::X);
        let up = front.cross(ahead);
        let (x, y) = if up.y > 0.0 {
            (ahead, up)
        } else {
            (-ahead, -up)
        };
        placed.push(Transform {
            translation: middle - y * BLOCK_SUNK,
            rotation: Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))),
            scale: Vec3::ONE,
        });
        along = to;
    }
    placed
}

/// `mesh` at each of `placed`, as one.
fn together(mesh: &Mesh, placed: &[Transform]) -> Option<Mesh> {
    let read = |attribute| match mesh.attribute(attribute) {
        Some(VertexAttributeValues::Float32x3(values)) => Some(values.clone()),
        _ => None,
    };
    let positions = read(Mesh::ATTRIBUTE_POSITION)?;
    let normals = read(Mesh::ATTRIBUTE_NORMAL)?;
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
        return None;
    };
    let indices: Vec<u32> = mesh.indices()?.iter().map(|index| index as u32).collect();
    let count = positions.len() as u32;
    let mut all = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (k, frame) in placed.iter().enumerate() {
        all.0
            .extend((positions.iter()).map(|&p| frame.transform_point(Vec3::from(p)).to_array()));
        (all.1).extend((normals.iter()).map(|&n| (frame.rotation * Vec3::from(n)).to_array()));
        all.2.extend_from_slice(uvs);
        all.3
            .extend(indices.iter().map(|index| index + k as u32 * count));
    }
    Some(
        Mesh::new(mesh.primitive_topology(), RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, all.0)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, all.1)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, all.2)
            .with_inserted_indices(Indices::U32(all.3)),
    )
}

/// The bridge's supports, under the deck where the lap passes over itself
/// `along` it: three deep, side by side across the deck, over the stretch
/// under it, their tops just under the road.
fn bridges(track: &Track, along: f32, ground: f32, pack: &PropPack) -> Vec<Transform> {
    const DEEP: f32 = 5.5;
    /// How far under the road their tops are (m): within the deck.
    const UNDER: f32 = 0.35;
    let index = track.index_at(along);
    let high = pack.piece(Bridge.piece()).high.y;
    let across = forward(track.pose_at(index).1).perp();
    let turned = facing(across);
    [-1.0, 0.0, 1.0]
        .map(|k| {
            let at = track.offset_point(index, 0.0) + across * k * DEEP;
            // The lowest of the road over it.
            let lowest = [-6.0, 0.0, 6.0]
                .map(|off| track.surface_point(track.index_at(along + off), 0.0).y)
                .into_iter()
                .fold(f32::MAX, f32::min);
            let foot = (lowest - UNDER - high).min(ground);
            Transform::from_xyz(at.x, foot, at.y).with_rotation(turned)
        })
        .to_vec()
}

/// How often a cannon throws its flame (s), and for how long; and how long
/// each puff of it lasts.
const FLAME_EVERY: f32 = 6.5;
const FLAME_LASTS: f32 = 1.5;
const FLICKER: f32 = 0.55;
/// How many puffs a flame is, how high it goes and how wide it gets (m).
const FLAME_PUFFS: usize = 9;
const FLAME_HIGH: f32 = 6.5;
const FLAME_WIDE: f32 = 0.7;

/// A puff of a cannon's flame, over and over while it burns.
#[derive(Component)]
struct Flame {
    mouth: Vec3,
    phase: f32,
    after: f32,
}

impl Flame {
    /// Where it is, `now` (s): up out of the mouth, wider and then gone;
    /// nothing while the cannon rests.
    fn at(&self, now: f32) -> Transform {
        let since = (now - self.after).rem_euclid(FLAME_EVERY);
        // Which puff of its burst this is, and when it left the mouth.
        let puff = (since / FLICKER - self.phase).floor();
        let left = (puff + self.phase) * FLICKER;
        let age = (since - left) / FLICKER;
        let burning = (0.0..FLAME_LASTS).contains(&left);
        let size = if burning {
            FLAME_WIDE * (PI * (0.12 + 0.88 * age)).sin().max(0.0)
        } else {
            0.0
        };
        let up = FLAME_HIGH * age * (1.4 - 0.4 * age);
        let sway = 0.35 * age * (TAU * (self.phase * 3.0 + puff * 0.37)).sin();
        Transform::from_translation(self.mouth + Vec3::new(sway, up, 0.6 * sway))
            .with_rotation(Quat::from_rotation_y(TAU * (self.phase + 0.31 * puff)))
            .with_scale(Vec3::new(size, 1.7 * size, size).max(Vec3::splat(1e-3)))
    }
}

/// A tongue of flame, a metre round: a drop, pointed at the top.
fn tongue() -> Mesh {
    const ROUND: usize = 6;
    const PROFILE: [(f32, f32); 5] = [
        (0.0, -0.9),
        (0.75, -0.45),
        (0.9, 0.1),
        (0.45, 0.8),
        (0.0, 1.5),
    ];
    let mut mesh = MeshBuilder::default();
    for pair in PROFILE.windows(2) {
        for k in 0..ROUND {
            let point = |(out, up): (f32, f32), k: usize| {
                let (sin, cos) = (TAU * k as f32 / ROUND as f32).sin_cos();
                (Vec3::new(out * cos, up, out * sin), Vec2::ZERO)
            };
            let corners = [
                point(pair[0], k),
                point(pair[0], k + 1),
                point(pair[1], k + 1),
                point(pair[1], k),
            ];
            let middle = corners.iter().map(|(p, _)| *p).sum::<Vec3>() / 4.0;
            if pair[0].0 == 0.0 {
                mesh.triangle([corners[0], corners[2], corners[3]], middle, Color::WHITE);
            } else {
                mesh.triangle([corners[0], corners[1], corners[2]], middle, Color::WHITE);
                if pair[1].0 > 0.0 {
                    mesh.triangle([corners[0], corners[2], corners[3]], middle, Color::WHITE);
                }
            }
        }
    }
    mesh.build()
}

/// Rockets over the stadium: how often each place sends one (s), how long
/// one is seen, how far its sparks go (m), and how many it has.
const ROCKET_EVERY: f32 = 9.0;
const ROCKET_LASTS: f32 = 2.2;
const ROCKET_WIDE: f32 = 17.0;
const SPARKS: usize = 70;

/// A rocket's sparks: out all ways from its middle and down, fading.
#[derive(Component)]
struct Rocket {
    over: Vec3,
    after: f32,
    material: Handle<StandardMaterial>,
    light: LinearRgba,
}

impl Rocket {
    /// How far into its burst it is, `now` (s), from 0 to 1, and which burst.
    fn age(&self, now: f32) -> (f32, u32) {
        let since = now - self.after;
        let age = since.rem_euclid(ROCKET_EVERY) / ROCKET_LASTS;
        (age, since.div_euclid(ROCKET_EVERY) as u32)
    }
}

/// The sparks of a rocket, a metre from its middle.
fn sparks() -> Mesh {
    let mut mesh = MeshBuilder::default();
    for k in 0..SPARKS {
        // Spread evenly over a ball.
        let y = 1.0 - 2.0 * (k as f32 + 0.5) / SPARKS as f32;
        let turn = k as f32 * 2.399_963;
        let flat = (1.0 - y * y).sqrt();
        let out = Vec3::new(flat * turn.cos(), y, flat * turn.sin());
        let far = 0.8 + 0.2 * random01(k as u32 * 7);
        let side = out.any_orthonormal_vector() * 0.011;
        for side in [side, side.cross(out)] {
            let (tail, tip) = (out * far * 0.72, out * far);
            for facing in [1.0, -1.0] {
                mesh.triangle(
                    [tail, tip - side, tip + side].map(|p| (p, Vec2::ZERO)),
                    side.cross(out) * facing,
                    Color::WHITE,
                );
            }
        }
    }
    mesh.build()
}

/// The fans of a group on their feet, jumping.
#[derive(Component)]
struct Jumping {
    phase: f32,
}

/// How far apart round the stands the places they are heard from are (m).
const HEARD_EVERY: f32 = 32.0;

/// How high they jump, and how often (s).
const JUMP: f32 = 0.22;
const JUMP_EVERY: f32 = 0.62;

/// A photographer's flash in the stands, now and then.
#[derive(Component)]
struct Flash {
    seed: u32,
}

/// How many there are, how long each lasts (s) and in how many of those
/// moments it goes off.
const FLASHES: usize = 90;
const FLASH_LASTS: f32 = 0.07;
const FLASH_ONCE_IN: f32 = 55.0;

/// The screens' pictures, one after another.
#[derive(Component)]
struct Showing(Handle<StandardMaterial>);

/// The ribbon's words, on and on round the stand.
#[derive(Component)]
struct Scrolling(Handle<StandardMaterial>);

/// Moves what moves in the stadium.
pub struct SupercrossPlugin;

impl Plugin for SupercrossPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (burn, burst, jump, flash, show, scroll));
    }
}

fn burn(time: Res<Time>, mut flames: Query<(&Flame, &mut Transform)>) {
    for (flame, mut transform) in &mut flames {
        *transform = flame.at(time.elapsed_secs());
    }
}

fn burst(
    time: Res<Time>,
    mut rockets: Query<(&Rocket, &mut Transform, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (rocket, mut transform, mut visibility) in &mut rockets {
        let (age, which) = rocket.age(time.elapsed_secs());
        let seen = match age < 1.0 {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        };
        visibility.set_if_neq(seen);
        if age >= 1.0 {
            continue;
        }
        let aside = |n: u32| 24.0 * (random01(which * 97 + n) - 0.5);
        let out = 1.0 - (1.0 - age).powi(3);
        let fallen = 9.0 * age * age;
        *transform = Transform::from_translation(
            rocket.over + Vec3::new(aside(1), 0.5 * aside(2) - fallen, aside(3)),
        )
        .with_rotation(Quat::from_rotation_y(TAU * random01(which)))
        .with_scale(Vec3::splat(ROCKET_WIDE * out.max(0.01)));
        if let Some(mut material) = materials.get_mut(&rocket.material) {
            material.emissive = rocket.light * (1.0 - age).powi(2);
        }
    }
}

fn jump(time: Res<Time>, mut fans: Query<(&Jumping, &mut Transform)>) {
    for (fans, mut transform) in &mut fans {
        let turn = (time.elapsed_secs() / JUMP_EVERY + fans.phase).fract();
        transform.translation.y = JUMP * 4.0 * turn * (1.0 - turn);
    }
}

fn flash(time: Res<Time>, mut flashes: Query<(&Flash, &mut Visibility)>) {
    let moment = (time.elapsed_secs() / FLASH_LASTS) as u32;
    for (flash, mut visibility) in &mut flashes {
        let goes =
            random01(flash.seed.wrapping_mul(7919).wrapping_add(moment)) < 1.0 / FLASH_ONCE_IN;
        visibility.set_if_neq(match goes {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
    }
}

fn show(
    time: Res<Time>,
    showing: Query<&Showing>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shown: Local<Option<usize>>,
) {
    let picture = (time.elapsed_secs() / SHOWN) as usize % PICTURES;
    if showing.is_empty() || *shown == Some(picture) && !showing.is_empty() {
        if showing.is_empty() {
            *shown = None;
        }
        return;
    }
    *shown = Some(picture);
    for Showing(material) in &showing {
        if let Some(mut material) = materials.get_mut(material) {
            let down = Vec2::Y * picture as f32 / PICTURES as f32;
            material.uv_transform = Affine2::from_translation(down);
        }
    }
}

fn scroll(
    time: Res<Time>,
    scrolling: Query<&Scrolling>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for Scrolling(material) in &scrolling {
        if let Some(mut material) = materials.get_mut(material) {
            let on = (time.elapsed_secs() * 0.055).fract();
            material.uv_transform = Affine2::from_translation(Vec2::X * on);
        }
    }
}

/// A picture of the pack's, smoothed far off, over and over if it `repeats`.
fn picture(mut image: Image, repeats: bool) -> Image {
    let mode = match repeats {
        true => ImageAddressMode::Repeat,
        false => ImageAddressMode::ClampToEdge,
    };
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..default()
    });
    generate_mipmaps(&mut image);
    image
}

fn read_picture(path: &str) -> Image {
    let kind = if path.ends_with(".png") { "png" } else { "jpg" };
    let image = Image::from_buffer(
        motorust_engine::content::file(path),
        ImageType::Extension(kind),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    )
    .unwrap_or_else(|error| panic!("{path}: {error}"));
    picture(image, false)
}

/// What shines of itself: `light` over its picture, if it has one.
fn shining(light: LinearRgba, image: Option<Handle<Image>>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        emissive: light,
        emissive_texture: image,
        perceptual_roughness: 0.6,
        reflectance: 0.2,
        fog_enabled: false,
        ..default()
    }
}

/// How bright what shines is.
const LAMP_LIGHT: LinearRgba = LinearRgba::rgb(13.0, 14.0, 16.0);
const SCREEN_LIGHT: LinearRgba = LinearRgba::rgb(1.5, 1.5, 1.6);
const RIBBON_LIGHT: LinearRgba = LinearRgba::rgb(1.7, 1.7, 1.7);
const BOARD_LIGHT: LinearRgba = LinearRgba::rgb(0.5, 0.5, 0.5);
const FLAME_LIGHTS: [LinearRgba; 3] = [
    LinearRgba::rgb(3.4, 1.7, 0.28),
    LinearRgba::rgb(3.0, 0.85, 0.06),
    LinearRgba::rgb(2.0, 0.3, 0.02),
];
const ROCKET_LIGHTS: [LinearRgba; 3] = [
    LinearRgba::rgb(6.0, 3.2, 0.6),
    LinearRgba::rgb(0.8, 2.6, 7.0),
    LinearRgba::rgb(6.0, 0.7, 0.4),
];

/// How high the trusses hang, how far behind the boards, and how long each
/// is (m); and the boxes over the lower stand.
const TRUSSES: (f32, f32, f32) = (33.5, 6.4, 45.0);
const BOXES: (f32, f32, f32) = (11.0, 25.0, 30.0);
/// How high the scoreboard hangs over the middle of the floor, as many times
/// its size as made, and the speakers under the roof (m).
const SCOREBOARD: (f32, f32) = (25.0, 1.5);
const SPEAKERS: f32 = 36.0;

impl Supercross {
    /// Every model that stands on the floor, as its file says.
    fn stood(&self, track: &Track, terrain: &Terrain) -> Vec<(SxModel, Transform)> {
        (self.props.iter())
            .map(|prop| (prop.model, placed(track, terrain, prop)))
            .collect()
    }

    /// Every model of the bowl's own.
    fn hung(&self, edges: &[Edge], ground: f32, openings: &[Opening]) -> Vec<(SxModel, Transform)> {
        let floor = &self.floor;
        let mut hung = front_fans(edges, ground, openings);
        let (high, back, long) = TRUSSES;
        let trusses = along_sides(floor, back, high, long, ground);
        // Between a truss and the next, the speakers, two and two.
        hung.extend(trusses.iter().flat_map(|truss| {
            [-1.0, 1.0].map(|side| {
                let at = truss.transform_point(Vec3::new(side * 23.0, 0.0, -1.0));
                let speakers = Transform::from_xyz(at.x, ground + SPEAKERS, at.z)
                    .with_rotation(truss.rotation * Quat::from_rotation_x(0.2));
                (Speakers, speakers)
            })
        }));
        hung.extend(trusses.into_iter().map(|truss| (RoofTruss, truss)));
        let (high, back, long) = BOXES;
        let boxes = along_sides(floor, back, high, long, ground);
        hung.extend(boxes.into_iter().map(|at| (SkyBoxes, at)));
        let (high, scale) = SCOREBOARD;
        let over = Transform::from_xyz(floor.center.x, ground + high, floor.center.y)
            .with_scale(Vec3::splat(scale));
        hung.push((Scoreboard, over));
        hung
    }

    /// The cannons, each side of the track, and what each throws.
    fn cannons(&self, track: &Track, terrain: &Terrain) -> Vec<(Transform, f32)> {
        (self.flames.iter())
            .flat_map(|flames| {
                [-1.0, 1.0].map(|side| {
                    let index = track.index_at(flames.along);
                    let at = track.offset_point(index, side * flames.lateral);
                    let looks = track.offset_point(index, 0.0) - at;
                    let frame = Transform::from_xyz(at.x, terrain.height(at) - 0.03, at.y)
                        .with_rotation(facing(looks));
                    (frame, flames.after)
                })
            })
            .collect()
    }
}

/// The wires the scoreboard hangs by, from the roof's front.
fn wires(edges: &[Edge], floor: &Floor, ground: f32) -> Mesh {
    let mut mesh = MeshBuilder::default();
    let top = Vec3::new(
        floor.center.x,
        ground + SCOREBOARD.0 + 11.0 * SCOREBOARD.1,
        floor.center.y,
    );
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let towards = Vec2::new(x, z) * Vec2::new(1.0, 0.45);
        let far = (edges.iter())
            .max_by(|a, b| {
                let along = |edge: &Edge| (edge.at - floor.center).normalize().dot(towards);
                along(a).total_cmp(&along(b))
            })
            .expect("the floor has an edge")
            .point(ROOF_FRONT.0, ground + ROOF_FRONT.1);
        let near = top + 5.0 * Vec3::new(x, 0.0, z);
        mesh.beam(near, far, 0.14, 0.14, Color::srgb(0.12, 0.12, 0.14));
    }
    mesh.build()
}

impl Theme for Supercross {
    fn packs() -> &'static [&'static str] {
        &[PACK]
    }

    fn spawn(
        &self,
        world: &mut ChildSpawnerCommands,
        track: &Track,
        terrain: &Terrain,
        _scenery: &Scenery,
        assets: &mut Assets3d,
    ) -> Vec<Footprint> {
        let pack = assets.packs.get(PACK);
        let floor = &self.floor;
        let ground = terrain.height(floor.center + floor.half - floor.corner * 0.4);
        let openings = openings(self.props, |prop| placed(track, terrain, prop));
        let cuts: Vec<Vec2> = openings.iter().flat_map(|open| open.cuts(floor)).collect();
        let edges = floor.edges(&cuts);
        let edges = &edges[..];

        // The bowl, lit from the floor side: no light of its own, nor any
        // shade thrown on the floor, whose lamps are on its roof.
        let plain = StandardMaterial {
            perceptual_roughness: 0.9,
            reflectance: 0.2,
            ..default()
        };
        let concrete = assets.materials.add(plain.clone());
        for mesh in [bowl(edges, ground, &openings), wires(edges, floor, ground)] {
            world.spawn((
                Mesh3d(assets.meshes.add(mesh)),
                MeshMaterial3d(concrete.clone()),
                NotShadowCaster,
            ));
        }
        let faces = boards(edges, ground, &openings);
        for (face, (name, ink, paper)) in faces.into_iter().zip(SPONSORS) {
            if face.is_empty() {
                continue;
            }
            let print = assets
                .images
                .add(sign_image(name, ink, None, paper, None, 3.9));
            let material = StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(print.clone()),
                ..shining(BOARD_LIGHT, Some(print))
            };
            world.spawn((
                Mesh3d(assets.meshes.add(face.build())),
                MeshMaterial3d(assets.materials.add(material)),
                NotShadowCaster,
            ));
        }
        let words = sign_image(
            "SUPERCROSS   -   MOTORUST   -   A FONDO!   -   ",
            Color::srgb(1.0, 0.5, 0.1),
            None,
            Color::srgb(0.02, 0.02, 0.05),
            None,
            13.0,
        );
        let words = assets.images.add(picture(words, true));
        let words = (assets.materials).add(shining(RIBBON_LIGHT, Some(words)));
        world.spawn((
            Mesh3d(assets.meshes.add(ribbon(edges, ground))),
            MeshMaterial3d(words.clone()),
            Scrolling(words),
            NotShadowCaster,
        ));

        // The fans.
        let people = assets.images.add(read_picture(FANS));
        let people = assets.materials.add(StandardMaterial {
            base_color_texture: Some(people),
            alpha_mode: AlphaMode::Mask(0.45),
            cull_mode: None,
            ..plain
        });
        for (k, (group, mesh)) in fans(edges, ground, &openings).into_iter().enumerate() {
            let mut stretch = world.spawn((
                Mesh3d(assets.meshes.add(mesh)),
                MeshMaterial3d(people.clone()),
                Transform::default(),
                NotShadowCaster,
            ));
            if group.is_some() {
                let phase = random01(k as u32 * 41);
                stretch.insert(Jumping { phase });
            }
        }
        // They are heard from all round the bowl.
        for stand in [LOWER, UPPER] {
            let (back, high) = stand.row(stand.rows / 2);
            for place in round(edges, back, HEARD_EVERY) {
                world.spawn((
                    Transform::from_xyz(place.at.x, ground + high, place.at.y),
                    Watching::new(stand.rows as f32 * HEARD_EVERY / 0.75),
                ));
            }
        }
        let bulb = Mesh3d(assets.meshes.add(Sphere::new(0.16).mesh().ico(1).unwrap()));
        let bright = MeshMaterial3d((assets.materials).add(shining(LAMP_LIGHT * 4.0, None)));
        for k in 0..FLASHES {
            let random = |n: u32| random01(k as u32 * 613 + n);
            let stand = if random(0) < 0.5 { LOWER } else { UPPER };
            let (back, high) = stand.row((random(1) * stand.rows as f32) as usize);
            let places = round(edges, back, 2.0);
            let place = places[(random(2) * places.len() as f32) as usize % places.len()];
            world.spawn((
                bulb.clone(),
                bright.clone(),
                Transform::from_xyz(place.at.x, ground + high + 1.7, place.at.y),
                Visibility::Hidden,
                Flash { seed: k as u32 },
                NotShadowCaster,
            ));
        }

        // The models: on the floor, and the bowl's.
        let mut taken = Vec::new();
        let mut stood = self.stood(track, terrain);
        for (model, frame) in &stood {
            if model.reach() > 0.0 {
                taken.push((frame.translation.xz(), model.reach() * frame.scale.x + 1.0));
            }
        }
        if let Some(along) = self.bridge {
            let bridges = bridges(track, along, ground, pack);
            stood.extend(bridges.into_iter().map(|frame| (Bridge, frame)));
        }
        let hung = self.hung(edges, ground, &openings);
        let cannons = self.cannons(track, terrain);
        stood.extend(cannons.iter().map(|(frame, _)| (FlameCannon, *frame)));
        let paint = MeshMaterial3d(pack.material.clone());
        for (model, frame) in &stood {
            world.spawn((pack.piece(model.piece()).drawn(), paint.clone(), *frame));
        }
        for (model, frame) in &hung {
            let piece = pack.piece(model.piece()).drawn();
            world.spawn((piece, paint.clone(), *frame, NotShadowCaster));
        }

        // The foam blocks, many to a mesh.
        let block = pack.piece(TuffBlock.piece()).mesh.clone();
        for run in self.blocks {
            for some in blocks(track, run).chunks(BLOCKS_TOGETHER) {
                let made = assets
                    .meshes
                    .get(&block)
                    .and_then(|mesh| together(mesh, some));
                if let Some(mesh) = made {
                    world.spawn((Mesh3d(assets.meshes.add(mesh)), paint.clone()));
                }
            }
        }

        // The lamps and their beams.
        let trusses: Vec<Transform> = (hung.iter())
            .filter(|(model, _)| *model == RoofTruss)
            .map(|(_, frame)| *frame)
            .collect();
        let (glass, beams) = lights(&trusses);
        world.spawn((
            Mesh3d(assets.meshes.add(glass)),
            MeshMaterial3d(assets.materials.add(shining(LAMP_LIGHT, None))),
            NotShadowCaster,
        ));
        world.spawn((
            Mesh3d(assets.meshes.add(beams)),
            MeshMaterial3d(assets.materials.add(StandardMaterial {
                unlit: true,
                alpha_mode: AlphaMode::Add,
                cull_mode: None,
                double_sided: true,
                fog_enabled: false,
                ..default()
            })),
            NotShadowCaster,
        ));

        // What the screens show.
        let screens: Vec<_> = (stood.iter().chain(&hung))
            .flat_map(|(model, frame)| {
                (screens_of(*model).into_iter())
                    .map(|(middle, turn, size)| (*frame, middle, turn, size))
            })
            .collect();
        if !screens.is_empty() {
            let shown = assets.images.add(read_picture(SCREENS));
            let shown = assets.materials.add(shining(SCREEN_LIGHT, Some(shown)));
            world.spawn((
                Mesh3d(assets.meshes.add(screen_mesh(&screens))),
                MeshMaterial3d(shown.clone()),
                Showing(shown),
                NotShadowCaster,
            ));
        }

        // The flames and the rockets.
        let tongue = Mesh3d(assets.meshes.add(tongue()));
        let fires = FLAME_LIGHTS.map(|light| assets.materials.add(shining(light, None)));
        for (frame, after) in &cannons {
            for k in 0..FLAME_PUFFS {
                let flame = Flame {
                    mouth: frame.translation + Vec3::Y * 1.5,
                    phase: k as f32 / FLAME_PUFFS as f32,
                    after: *after,
                };
                world.spawn((
                    tongue.clone(),
                    MeshMaterial3d(fires[k % fires.len()].clone()),
                    flame.at(0.0),
                    flame,
                    NotShadowCaster,
                ));
            }
        }
        let sparks = Mesh3d(assets.meshes.add(sparks()));
        for (k, light) in ROCKET_LIGHTS.into_iter().enumerate() {
            let material = assets.materials.add(shining(light, None));
            let along = (k as f32 - 1.0) * 0.6 * floor.half.y;
            let over = floor.center + Vec2::new(0.0, along);
            world.spawn((
                sparks.clone(),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Hidden,
                Rocket {
                    over: Vec3::new(over.x, ground + 66.0, over.y),
                    after: k as f32 * ROCKET_EVERY / 3.0,
                    material,
                    light,
                },
                NotShadowCaster,
            ));
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::CIRCUITS;

    /// The circuit, its terrain and its stadium.
    fn stadium() -> (Track, Terrain, &'static Supercross) {
        let circuit = CIRCUITS
            .iter()
            .find(|circuit| circuit.scenery.themes.get::<Supercross>().is_some())
            .expect("a circuit has it");
        let track = Track::new(&circuit.layout);
        let terrain = Terrain::new(&track, &circuit.scenery);
        let stadium = circuit.scenery.themes.get::<Supercross>().unwrap();
        (track, terrain, stadium)
    }

    #[test]
    fn the_track_is_on_the_floor_clear_of_the_boards() {
        let (track, _, stadium) = stadium();
        for index in 0..track.sample_count() {
            for side in [-1.0, 1.0] {
                let edge = track.offset_point(index, side * track.wall());
                assert!(stadium.floor.holds(edge, 8.0), "{index}: {edge}");
            }
        }
    }

    #[test]
    fn nothing_stands_on_the_track_nor_in_the_stands() {
        let (track, terrain, stadium) = stadium();
        for (model, frame) in stadium.stood(&track, &terrain) {
            if model.reach() == 0.0 {
                continue;
            }
            let at = frame.translation.xz();
            let clear = track.nearest(at).distance - track.wall() - 0.8 * model.reach();
            assert!(clear > 0.0, "{model:?} at {at}: {clear} m");
            // (The way in goes under the stand, and the screens stand over
            // the boards.)
            if !matches!(model, Tunnel | BigScreen) {
                assert!(stadium.floor.holds(at, 0.5 * model.reach()), "{model:?}");
            }
        }
        for (frame, _) in stadium.cannons(&track, &terrain) {
            let at = frame.translation.xz();
            assert!(track.nearest(at).distance > track.wall() + 1.5, "{at}");
        }
    }

    #[test]
    fn the_floor_is_level_but_for_the_earth_that_carries_the_track() {
        let (track, terrain, stadium) = stadium();
        let floor = &stadium.floor;
        let level = terrain.height(floor.center + floor.half - floor.corner * 0.4);
        // All round, by the boards.
        for edge in floor.edges(&[]) {
            let high = terrain.height(edge.at) - level;
            assert!(high.abs() < 0.3, "{high} m at {}", edge.at);
        }
        // Up under the way to the bridge, and level where it is crossed.
        let along = stadium.bridge.expect("it passes over itself");
        let earth = |along: f32| terrain.height(track.offset_point(track.index_at(along), 0.0));
        assert!(earth(along - 24.0) > level + 6.0 && earth(along + 24.0) > level + 6.0);
        assert!((earth(along) - level).abs() < 0.3, "{}", earth(along));
        let deck = track.surface_point(track.index_at(along), 0.0).y;
        assert!(deck > level + 8.0, "{deck}");
    }

    #[test]
    fn the_ground_does_not_show_through_the_track() {
        let (track, terrain, _) = stadium();
        for index in 0..track.sample_count() {
            for k in -6..=6 {
                let lateral = k as f32 / 6.0 * track.wall();
                let road = track.surface_point(index, lateral);
                let over = terrain.height(road.xz()) - road.y;
                assert!(over < 0.01, "{over} m at {index}, {lateral} m across");
            }
        }
    }

    #[test]
    fn every_model_of_its_pack_is_used() {
        let (track, terrain, stadium) = stadium();
        let edges = stadium.floor.edges(&[]);
        let used: Vec<SxModel> = (stadium.stood(&track, &terrain).into_iter())
            .chain(stadium.hung(&edges, 0.0, &[]))
            .map(|(model, _)| model)
            .collect();
        for model in SxModel::ALL {
            // (Laid along the track, under its bridge and by its flames.)
            let laid = match model {
                TuffBlock => !stadium.blocks.is_empty(),
                Bridge => stadium.bridge.is_some(),
                FlameCannon => !stadium.flames.is_empty(),
                _ => used.contains(&model),
            };
            assert!(laid, "{model:?}");
        }
    }

    #[test]
    fn the_bowl_goes_all_the_way_round() {
        let (track, terrain, stadium) = stadium();
        let openings = openings(stadium.props, |prop| placed(&track, &terrain, prop));
        assert_eq!(openings.len(), 1);
        let cuts: Vec<Vec2> = (openings.iter())
            .flat_map(|open| open.cuts(&stadium.floor))
            .collect();
        let edges = stadium.floor.edges(&cuts);
        assert_eq!(edges[0].at, edges.last().unwrap().at);
        for pair in edges.windows(2) {
            let long = pair[0].at.distance(pair[1].at);
            assert!(
                (0.005..=BAY + 0.5).contains(&long),
                "{long} m at {:?}",
                pair[0]
            );
            // Always the same way round, and never far from straight on.
            assert!((pair[1].at - pair[0].at).perp_dot(pair[0].out) < 0.0);
            assert!(pair[0].out.dot(pair[1].out) > 0.95);
        }
        // The stand is cut right at the sides of the way in.
        for cut in cuts {
            assert!(
                edges.iter().any(|edge| edge.at.distance(cut) < 0.05),
                "{cut}"
            );
        }
    }

    #[test]
    fn the_stands_are_full_but_over_the_way_in() {
        let (_, _, stadium) = stadium();
        let edges = stadium.floor.edges(&[]);
        let people = |openings: &[Opening]| -> usize {
            (fans(&edges, 0.0, openings).iter())
                .map(|(_, mesh)| mesh.count_vertices() / 4 * 10)
                .sum()
        };
        let full = people(&[]);
        assert!((25_000..60_000).contains(&full), "{full} fans");
        let way_in = Opening {
            at: stadium.floor.center + Vec2::Y * stadium.floor.half.y,
            out: Vec2::Y,
            half: 5.0,
            back: 6.0,
        };
        assert!(people(&[way_in]) < full);
    }

    #[test]
    fn foam_blocks_line_the_track_just_past_where_the_bikes_go() {
        let (track, _, stadium) = stadium();
        for run in stadium.blocks {
            let placed = blocks(&track, run);
            assert!(placed.len() > 400, "{}", placed.len());
            for pair in placed.windows(2) {
                let apart = pair[0].translation.distance(pair[1].translation);
                assert!((2.2..2.8).contains(&apart), "{apart} m apart");
            }
            for block in placed {
                let at = block.translation;
                let nearest = track.nearest_at(at.xz(), at.y);
                let past = nearest.distance - track.wall_at(nearest.index);
                assert!((-0.1..0.8).contains(&past), "{past} m past at {at}");
                assert!((block.rotation * Vec3::Y).y > 0.75, "on its side at {at}");
            }
        }
    }

    #[test]
    fn flames_burn_for_a_while_and_go_out() {
        let flame = Flame {
            mouth: Vec3::ZERO,
            phase: 0.4,
            after: 1.0,
        };
        let size = |now: f32| flame.at(now).scale.x;
        assert!((0..100).any(|k| size(1.0 + k as f32 * 0.02) > 0.5 * FLAME_WIDE));
        for k in 0..100 {
            let resting = 1.0 + FLAME_LASTS + FLICKER + k as f32 * 0.04;
            assert!(size(resting) < 0.01, "at {resting} s");
        }
    }

    #[test]
    fn the_screens_and_the_fans_have_their_pictures() {
        let shown = read_picture(SCREENS);
        assert_eq!(shown.height() as usize % PICTURES, 0);
        let people = read_picture(FANS);
        let cell = Vec2::new(
            people.width() as f32 / FAN_CLOTHES as f32,
            people.height() as f32 / 2.0,
        );
        assert!((cell.x / cell.y - CARD.x / CARD.y).abs() < 0.01, "{cell}");
    }
}
