//! Rock faces by the road with their relief ([`Crag`]): the ground's own are
//! as smooth as its grid is coarse, three metres and a half from one point to
//! the next, and look like card. Over them, a face of rock worked out metre
//! by metre: buttresses and gullies down it, its beds one over another with
//! the harder ones standing out, and boulders at its foot.

use bevy::mesh::VertexAttributeValues;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use crate::game::forest::looks::Look;
use crate::game::jungle::kit::stone_of;
use motorust_engine::geometry::{fbm, random01, smoothstep};
use motorust_engine::track::Track;
use motorust_engine::world::Assets3d;
use motorust_engine::world::quads::MeshBuilder;
use motorust_engine::world::scenery::{Side, Span};
use motorust_engine::world::terrain::Terrain;

/// A stretch of rock face on one side of the road, wherever the ground
/// climbs steeply there: its colour, and how thick its beds are (m).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crag {
    pub span: Span,
    pub side: Side,
    /// Its rock, and that of its harder beds.
    pub stone: (f32, f32, f32),
    pub hard: (f32, f32, f32),
    pub bed: f32,
}

/// How far apart the points of a face are, along the road and up it (m).
const ALONG: f32 = 0.9;
const UP: f32 = 0.75;
/// How long the pieces it is drawn in are (points along it).
const PIECE: usize = 48;
/// How far from the road's wall a face stays (m), and how far out from the
/// road it is looked for.
const CLEAR: f32 = 0.7;
const REACH: f32 = 46.0;
/// The lowest worth a face (m), and how much higher again it has all its
/// relief.
const LOWEST: f32 = 2.2;
const EASE: f32 = 4.0;
/// How steep the ground is where a face goes on up (m up for each across).
const STEEP: f32 = 0.55;

/// How far out from the ground a face stands at least (m): the ground's grid
/// cuts corners, and comes out from where it should be by nearly as much as
/// its points are apart. (There is room for it, and for the relief, where a
/// cutting leaves a ledge at its foot: see
/// [`motorust_engine::world::scenery::Cutting`].)
const OFF: f32 = 2.7;

/// The profile of the ground out from the road at one point along it.
struct Section {
    /// Where the road's wall is, and out from the road from there.
    foot: Vec2,
    out: Vec2,
    /// The heights, every [`SAMPLE`] metres out.
    heights: Vec<f32>,
    /// How high its face goes, over its foot (m).
    high: f32,
    along: f32,
}

const SAMPLE: f32 = 0.6;

impl Section {
    fn new(track: &Track, terrain: &Terrain, side: Side, along: f32) -> Self {
        // (Between the track's own points, which are two metres apart.)
        let step = track.step_length();
        let index = (along / step).floor() as usize;
        let share = along / step - index as f32;
        let sign = side.sign();
        let wall = track.wall_at(index) + CLEAR;
        let at = |lateral: f32| {
            let a = track.offset_point(index, sign * lateral);
            a.lerp(track.offset_point(index + 1, sign * lateral), share)
        };
        let foot = at(wall);
        let out = (at(wall + 10.0) - foot).normalize_or(Vec2::X);
        let count = (REACH / SAMPLE) as usize;
        let heights: Vec<f32> = (0..=count)
            .map(|k| terrain.height(foot + out * k as f32 * SAMPLE))
            .collect();
        // Up from the first steep place to where it is steep no more.
        let steep = |k: usize| (heights[k + 3] - heights[k]) / (3.0 * SAMPLE) > STEEP;
        let high = (0..count - 3)
            .find(|&k| steep(k))
            .filter(|&k| k as f32 * SAMPLE < 16.0)
            .map_or(0.0, |first| {
                let mut last = first;
                let mut level = 0;
                for k in first..count - 3 {
                    if steep(k) {
                        (last, level) = (k + 3, 0);
                    } else {
                        level += 1;
                        if level > 5 {
                            break;
                        }
                    }
                }
                heights[last] - heights[0]
            });
        Self {
            foot,
            out,
            heights,
            high: high.max(0.0),
            along,
        }
    }

    /// How far out the ground is first as high as `up` metres over the foot.
    fn reached(&self, up: f32) -> f32 {
        let level = self.heights[0] + up;
        let after = (self.heights.iter()).position(|&height| height >= level);
        match after {
            None => REACH,
            Some(0) => 0.0,
            Some(k) => {
                let (a, b) = (self.heights[k - 1], self.heights[k]);
                (k as f32 - 1.0 + (level - a) / (b - a).max(1e-3)) * SAMPLE
            }
        }
    }
}

impl Crag {
    /// How far a face stands out `along` the road and `up` it (m): great
    /// blocks of it, broken into smaller ones, on beds that stand out or
    /// have worn back.
    fn relief(&self, along: f32, up: f32, high: f32) -> f32 {
        let salt = self.span.from as u32 + 7 * (self.side == Side::Left) as u32;
        // (Taller than wide: rock breaks down its face.)
        let great = blocks(Vec2::new(along / 7.5, up / 11.0), salt);
        let mean = blocks(Vec2::new(along / 2.9 + 0.13 * up, up / 3.4), salt + 1000);
        let (_, within, own) = self.layer(along, up);
        let lying = smoothstep(0.0, 0.2, within) * (1.0 - 0.7 * smoothstep(0.8, 1.0, within));
        let broken = fbm(Vec2::new(along / 1.7, up / 1.2), 2) - 0.5;
        // Its foot in what has come down from it, its top worn back.
        let low = 1.0 - smoothstep(0.0, 2.4, up);
        let worn = smoothstep(0.7, 1.0, up / high.max(0.1));
        1.7 * great + 0.6 * mean + 0.7 * lying * (0.2 + 0.8 * own) + 0.3 * broken + 0.5 * low
            - 1.3 * worn
    }

    /// Which of its beds is at a point of a face, how far up in it (0 to 1),
    /// and how hard it is (0 to 1). They dip a little along the road.
    fn layer(&self, along: f32, up: f32) -> (i32, f32, f32) {
        let dip = 0.045 * along + 1.3 * fbm(Vec2::new(along / 23.0, 3.7), 2);
        let on = (up + dip) / self.bed;
        let bed = on.floor();
        (bed as i32, on - bed, random01((bed as i32 + 4000) as u32))
    }

    fn color(&self, along: f32, up: f32, out: f32) -> Color {
        let (.., own) = self.layer(along, up);
        let (stone, hard) = (Vec3::from(self.stone), Vec3::from(self.hard));
        let patch = fbm(Vec2::new(along / 9.0, up / 5.0) + 31.0, 3);
        // Dark in its gullies, and where rain runs down it.
        let run = smoothstep(0.55, 0.75, fbm(Vec2::new(along / 1.7, up / 19.0) + 11.0, 2));
        let shade =
            (0.72 + 0.4 * smoothstep(-0.2, 2.2, out)) * (0.8 + 0.4 * patch) * (1.0 - 0.28 * run);
        let color = stone.lerp(hard, smoothstep(0.45, 0.9, own)) * shade;
        let [red, green, blue] = color.clamp(Vec3::ZERO, Vec3::ONE).to_array();
        stone_of(red, green, blue)
    }

    /// Its faces, in pieces: each round a point on its foot.
    pub fn faces(&self, track: &Track, terrain: &Terrain) -> Vec<(MeshBuilder, Vec3)> {
        let long = self.span.length(track.lap_length());
        let count = (long / ALONG) as usize;
        let sections: Vec<Section> = (0..=count)
            .map(|k| {
                let along = self.span.from + k as f32 * ALONG;
                Section::new(track, terrain, self.side, along)
            })
            .collect();
        // (How high it goes evened out, and down to nothing at its ends.)
        let highs: Vec<f32> = (0..=count)
            .map(|k| {
                let near = &sections[k.saturating_sub(3)..=(k + 3).min(count)];
                let mean = near.iter().map(|one| one.high).sum::<f32>() / near.len() as f32;
                let end = k.min(count - k) as f32 * ALONG;
                mean.min(sections[k].high.max(0.6 * mean)) * smoothstep(0.0, 5.0, end).max(0.2)
            })
            .collect();
        let mut faces = Vec::new();
        for first in (0..count).step_by(PIECE) {
            let across = PIECE.min(count - first);
            let here = &highs[first..=first + across];
            let highest = here.iter().copied().fold(0.0, f32::max);
            if highest < LOWEST {
                continue;
            }
            let rows = ((highest / UP).ceil() as usize).clamp(4, 44);
            let ground = &sections[first + across / 2];
            let middle = ground.foot.extend(ground.heights[0]).xzy();
            let point = |column: usize, row: usize| {
                let k = first + column;
                let (section, high) = (&sections[k], highs[k]);
                let v = row as f32 / rows as f32;
                // (Not in rows and columns, or its faces are a chequerboard;
                // but at its edges, where the next piece goes on.)
                let inner = column > 0 && column < across && row > 0 && row < rows;
                let off = |n: u32| {
                    let seed = (k as u32 * 97 + row as u32 * 13 + n) * 3 + 1;
                    if inner { random01(seed) - 0.5 } else { 0.0 }
                };
                let (by, up) = (0.55 * ALONG * off(0), v * high + 0.55 * UP * off(1));
                let along = section.along + by;
                let much = smoothstep(LOWEST, LOWEST + EASE, high);
                let relief = self.relief(along, up, high);
                // The last row goes into the ground over the edge, and the
                // first into that at its foot; where there is no face, it
                // lies under it.
                let (last, sunk) = (row == rows, row == 0);
                let mut out = section.reached(up) - (OFF + relief) * much;
                let mut height = section.heights[0] + up;
                if last {
                    out = section.reached(high) + 1.6;
                    height -= 0.5;
                }
                if sunk {
                    height -= 0.8;
                }
                height -= 1.6 * (1.0 - much);
                let next = &sections[(k + 1).min(count)];
                let to = (next.foot - section.foot).normalize_or_zero();
                let at = section.foot + section.out * out.max(0.0) + to * by;
                (
                    Vec3::new(at.x, height, at.y) - middle,
                    Vec2::new(along, up),
                    self.color(along, up, relief),
                )
            };
            // Flat faces with edges between them, as rock breaks (and the
            // edges then worn: see [`worn`]).
            let mut mesh = MeshBuilder::default();
            for column in 0..across {
                let towards = -sections[first + column].out.extend(0.0).xzy() + 0.2 * Vec3::Y;
                for row in 0..rows {
                    let [a, b, c, d] = [(0, 0), (1, 0), (1, 1), (0, 1)]
                        .map(|(over, up)| point(column + over, row + up));
                    let halves = if (column + row) % 2 == 0 {
                        [[a, b, c], [a, c, d]]
                    } else {
                        [[a, b, d], [b, c, d]]
                    };
                    for half in halves {
                        mesh.shaded_triangle(half, towards);
                    }
                }
            }
            faces.push((mesh, middle));
        }
        faces
    }
}

/// How far out (0 to 1, more or less) a face broken into blocks a unit big
/// stands at `on`: each block its own plane, a little tilted, up to where
/// the next one comes out further; so that there are edges between them.
fn blocks(on: Vec2, salt: u32) -> f32 {
    let cell = on.floor();
    let mut most = 0.0_f32;
    for (dx, dy) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))) {
        let own = cell + Vec2::new(dx as f32, dy as f32);
        let seed = (own.x as i32 + 4096) as u32 * 31 + (own.y as i32 + 512) as u32 * 7877 + salt;
        let random = |n: u32| random01(seed * 5 + n);
        let off = on - own - Vec2::new(random(0), random(1));
        let tilt = 0.75 * Vec2::new(random(2) - 0.5, 0.8 * random(3) - 0.5);
        let edge = (0.85 * off.x.abs().max(0.9 * off.y.abs())).powi(2);
        most = most.max(0.3 + 0.7 * random(4) + tilt.dot(off) - edge);
    }
    most
}

/// How round the edges of a face are worn: flat faces alone look like
/// crumpled paper, and none at all like clay.
const WORN: f32 = 0.68;

/// The rock `mesh` lit as if its edges were worn: each corner of its faces
/// turned some of the way ([`WORN`]) to how all those that meet there face,
/// on the average.
fn worn(mut mesh: Mesh) -> Mesh {
    let corners = |attribute| match mesh.attribute(attribute) {
        Some(VertexAttributeValues::Float32x3(values)) => values.clone(),
        _ => panic!("a mesh has positions and normals"),
    };
    let points = corners(Mesh::ATTRIBUTE_POSITION);
    let mut normals = corners(Mesh::ATTRIBUTE_NORMAL);
    let place = |point: &[f32; 3]| point.map(|value| (value * 64.0).round() as i32);
    let mut met: HashMap<[i32; 3], Vec3> = HashMap::default();
    for (point, normal) in points.iter().zip(&normals) {
        *met.entry(place(point)).or_default() += Vec3::from(*normal);
    }
    for (point, normal) in points.iter().zip(&mut normals) {
        let mean = met[&place(point)].normalize_or(Vec3::from(*normal));
        let turned = Vec3::from(*normal).lerp(mean, WORN);
        *normal = turned.normalize_or(mean).to_array();
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh
}

/// Puts `crags` in the world.
pub fn spawn(
    world: &mut ChildSpawnerCommands,
    track: &Track,
    terrain: &Terrain,
    crags: &[Crag],
    assets: &mut Assets3d,
) {
    for crag in crags {
        for (mesh, at) in crag.faces(track, terrain) {
            let mesh = Mesh3d(assets.meshes.add(worn(mesh.build())));
            world.spawn((mesh, Look::Solid, Transform::from_translation(at)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::woods::Woods;

    #[test]
    fn the_faces_are_there_and_keep_off_the_road() {
        let mut some = false;
        for circuit in crate::game::CIRCUITS.iter() {
            let Some(woods) = circuit.scenery.themes.get::<Woods>() else {
                continue;
            };
            let name = circuit.name;
            let track = Track::new(&circuit.layout);
            let terrain = Terrain::new(&track, &circuit.scenery);
            for crag in woods.crags {
                some = true;
                let from = crag.span.from;
                let faces = crag.faces(&track, &terrain);
                assert!(!faces.is_empty(), "{name}: no rock at {from}");
                for (mesh, middle) in faces {
                    let mesh = mesh.build();
                    let Some(VertexAttributeValues::Float32x3(points)) =
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                    else {
                        panic!("a mesh has positions");
                    };
                    for point in points {
                        let at = Vec3::from(*point) + middle;
                        assert!(at.is_finite(), "{name}: {from}");
                        let nearest = track.nearest(at.xz());
                        let wall = track.road(nearest.road).wall_at(nearest.index);
                        // (Where it is over the road's, not under it.)
                        if at.y > track.height_beside(&nearest) + 0.2 {
                            assert!(
                                nearest.distance > wall + 0.3,
                                "{name}: {at} is {} from the road, at {from}",
                                nearest.distance
                            );
                        }
                    }
                }
            }
        }
        assert!(some, "no circuit has any");
    }
}
