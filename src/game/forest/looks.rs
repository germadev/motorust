//! What a forest's plants are drawn with: its solid parts with one material
//! ([`Crowns`], `crowns.wgsl`), which cuts nothing out, so that what stands
//! behind a tree costs nothing; and the leaves that stand out of them with
//! another ([`Cut`], `leaves.wgsl`). Both take their detail from pictures
//! painted here once, as the first of them comes into the world: worked out
//! at each pixel, as the city's stones are (`jungle/jungle.wgsl`), a wood of
//! leaves over leaves was the dearest thing in the game.

use std::f32::consts::{PI, TAU};

use bevy::asset::{Asset, RenderAssetUsages, embedded_asset};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor,
    TextureViewDimension,
};
use bevy::shader::ShaderRef;

use motorust_engine::geometry::{random01, smoothstep};
use motorust_engine::world::textures::generate_mipmaps;
use motorust_engine::world::{ALPHA_CUTOFF, keep_coverage};

/// What a piece of a plant is drawn with.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Solid,
    Cut,
}

type Solid = ExtendedMaterial<StandardMaterial, Crowns>;
type Leafy = ExtendedMaterial<StandardMaterial, Cut>;

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct Crowns {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    painted: Handle<Image>,
}

impl MaterialExtension for Crowns {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/forest/crowns.wgsl".into()
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct Cut {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    painted: Handle<Image>,
}

impl MaterialExtension for Cut {
    fn fragment_shader() -> ShaderRef {
        "embedded://motorust/game/forest/leaves.wgsl".into()
    }

    // (They cast no shadows of their own: what they stand out of does.)
    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }
}

pub(in crate::game) fn plugin(app: &mut App) {
    embedded_asset!(app, "crowns.wgsl");
    embedded_asset!(app, "leaves.wgsl");
    app.add_plugins((
        MaterialPlugin::<Solid>::default(),
        MaterialPlugin::<Leafy>::default(),
    ))
    .add_systems(Update, dress);
}

/// Gives the pieces their material as they come into the world.
fn dress(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut solids: ResMut<Assets<Solid>>,
    mut leaves: ResMut<Assets<Leafy>>,
    mut made: Local<Option<(Handle<Solid>, Handle<Leafy>)>>,
    pieces: Query<(Entity, &Look), Added<Look>>,
) {
    for (entity, look) in &pieces {
        let (solid, leafy) = made.get_or_insert_with(|| {
            let painted = images.add(paint());
            let solid = solids.add(Solid {
                base: StandardMaterial {
                    reflectance: 0.2,
                    ..default()
                },
                extension: Crowns {
                    painted: painted.clone(),
                },
            });
            let leafy = leaves.add(Leafy {
                base: StandardMaterial {
                    reflectance: 0.25,
                    // Seen from either side, and lit alike on both: as what
                    // they stand out of.
                    cull_mode: None,
                    // Drawn after what has no gaps.
                    alpha_mode: AlphaMode::Mask(ALPHA_CUTOFF),
                    ..default()
                },
                extension: Cut { painted },
            });
            (solid, leafy)
        });
        let mut piece = commands.entity(entity);
        match look {
            Look::Solid => piece.insert(MeshMaterial3d(solid.clone())),
            Look::Cut => piece.insert(MeshMaterial3d(leafy.clone())),
        };
    }
}

/// How big each picture is (px).
const SIZE: u32 = 256;

/// What a picture has at a point: how light it is (1 as the plant's own
/// colour says) in red, green and blue, and whether there is anything there.
type Dab = (Vec3, bool);

/// The pictures, in the order the shaders know them by. Those of the first
/// three, and of the last two, repeat, and those of a frond and a blade along
/// their length.
const PICTURES: [fn(Vec2) -> Dab; 11] = [
    mass,
    bark,
    cane,
    |on| spray(on),
    needles,
    stars,
    lances,
    frond,
    blade,
    ribs,
    stone,
];

/// All of them, with their mipmaps, one after another; each painted on a
/// thread of its own (but on the web, where there is only one).
fn paint() -> Image {
    let one = |(layer, picture): (usize, &fn(Vec2) -> Dab)| painted(*picture, layer >= 3);
    let pictures: Vec<Image> = if cfg!(target_arch = "wasm32") {
        PICTURES.iter().enumerate().map(one).collect()
    } else {
        std::thread::scope(|scope| {
            let painting: Vec<_> = (PICTURES.iter().enumerate())
                .map(|picture| scope.spawn(move || one(picture)))
                .collect();
            (painting.into_iter())
                .map(|one| one.join().expect("a picture is painted"))
                .collect()
        })
    };
    let levels = pictures[0].texture_descriptor.mip_level_count;
    let data = (pictures.iter())
        .flat_map(|picture| picture.data.clone().unwrap_or_default())
        .collect();
    let mut image = Image::new_uninit(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: PICTURES.len() as u32,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..default()
    });
    image
}

/// One picture: each of its pixels from four points of it. Half as light as
/// told, for there to be room over it.
fn painted(picture: fn(Vec2) -> Dab, cut: bool) -> Image {
    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (mut color, mut there) = (Vec3::ZERO, 0.0);
            let mut bare = Vec3::ZERO;
            for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let on = Vec2::new(x as f32 + dx, y as f32 + dy) / SIZE as f32;
                let (shade, on_it) = picture(on);
                bare += shade / 4.0;
                if on_it {
                    color += shade;
                    there += 1.0;
                }
            }
            // (Between the leaves, their colour still: it shows as they get
            // smaller.)
            let color = if there > 0.0 { color / there } else { bare };
            let half = (0.5 * color).clamp(Vec3::ZERO, Vec3::ONE);
            let [red, green, blue, _] = Color::linear_rgb(half.x, half.y, half.z)
                .to_srgba()
                .to_u8_array();
            data.extend([red, green, blue, (there * 63.75) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD,
    );
    generate_mipmaps(&mut image);
    if cut {
        keep_coverage(&mut image, ALPHA_CUTOFF);
    }
    image
}

/// How far into a leaf `at` is, that starts at `from` and points `way`, so
/// `long` and so `wide` at its widest: 1 along its rib, nought at its edge;
/// and how far along it.
fn leaf(at: Vec2, from: Vec2, way: Vec2, long: f32, wide: f32) -> Option<(f32, f32)> {
    let off = at - from;
    let along = off.dot(way) / long;
    if !(0.0..1.0).contains(&along) {
        return None;
    }
    // Widest a third of the way, pointed at its end.
    let half = 0.5 * wide * (4.0 * along * (1.0 - along)).powf(0.8) * (1.25 - 0.5 * along);
    let across = off.dot(way.perp()).abs();
    (across < half).then_some((1.0 - across / half, along))
}

/// The shade of a leaf: its rib light, one half of it darker, darker where
/// it grows from.
fn shaded(tone: f32, rib: f32, along: f32) -> Vec3 {
    let shade = (0.7 + 0.62 * tone) * (0.78 + 0.3 * along);
    let rib = 0.22 * smoothstep(0.82, 0.95, rib);
    Vec3::new(1.05, 1.0, 0.85) * (shade + rib)
}

/// A tree's leaves, one over another, dark between them. It repeats.
fn mass(on: Vec2) -> Dab {
    const CELLS: i32 = 13;
    let mut color = Vec3::splat(0.34);
    // Three layers of them, the one on top the lightest.
    for layer in 0..3 {
        let grid = on * CELLS as f32 + 0.37 * layer as f32;
        let cell = grid.floor();
        let mut top = -1.0;
        for (dx, dy) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))) {
            let own = cell + Vec2::new(dx as f32, dy as f32);
            let wrapped = own.as_ivec2().rem_euclid(IVec2::splat(CELLS));
            let seed = (wrapped.x + 41 * wrapped.y + 5003 * layer) as u32;
            let random = |n: u32| random01(seed * 7 + n);
            let from = own + Vec2::new(random(0), random(1));
            let way = Vec2::from_angle(TAU * random(2));
            if random(3) < top || random(5) < 0.25 {
                continue;
            }
            if let Some((rib, along)) = leaf(grid, from - 0.6 * way, way, 1.25, 0.72) {
                top = random(3);
                let tone = 0.2 + 0.32 * layer as f32 + 0.28 * random(4);
                color = shaded(tone, rib, along) * (0.62 + 0.19 * layer as f32);
            }
        }
    }
    (color, true)
}

/// A value between those of the points of a grid, that repeats after `every`.
fn wavy(at: Vec2, every: IVec2, seed: u32) -> f32 {
    let (cell, share) = (at.floor(), at - at.floor());
    let share = share * share * (3.0 - 2.0 * share);
    let value = |dx: i32, dy: i32| {
        let on = (cell.as_ivec2() + IVec2::new(dx, dy)).rem_euclid(every);
        random01((on.x + 131 * on.y) as u32 + seed)
    };
    let row = |dy: i32| value(0, dy).lerp(value(1, dy), share.x);
    row(0).lerp(row(1), share.y)
}

/// Furrows up it, and moss.
fn bark(on: Vec2) -> Dab {
    let furrow = wavy(on * Vec2::new(16.0, 3.0), IVec2::new(16, 3), 11);
    let fine = wavy(on * Vec2::new(48.0, 12.0), IVec2::new(48, 12), 71);
    let moss = smoothstep(0.55, 0.8, wavy(on * 4.0, IVec2::splat(4), 171));
    let shade = 0.5 + 0.6 * furrow + 0.28 * fine;
    (
        (Vec3::splat(shade)).lerp(Vec3::new(0.5, 0.78, 0.4) * shade, 0.6 * moss),
        true,
    )
}

/// A cane of bamboo, from one joint to the next: pale under it.
fn cane(on: Vec2) -> Dab {
    let streak = wavy(on * Vec2::new(24.0, 2.0), IVec2::new(24, 2), 31);
    let pale = smoothstep(0.82, 0.94, on.y);
    let ring = 1.0 - smoothstep(0.0, 0.035, on.y.min(1.0 - on.y));
    let shade = (0.85 + 0.3 * streak + 0.7 * pale) * (1.0 - 0.6 * ring);
    (Vec3::splat(shade), true)
}

/// The nearest to the eye of the leaves `each` tells: where it grows from,
/// which way, how long and how wide.
fn topmost(on: Vec2, count: u32, each: impl Fn(u32) -> (Vec2, Vec2, f32, f32), seed: u32) -> Dab {
    for k in (0..count).rev() {
        let (from, way, long, wide) = each(k);
        if let Some((rib, along)) = leaf(on, from, way, long, wide) {
            // The later, the lighter: they lie over the others.
            let tone = 0.55 * k as f32 / count as f32 + 0.45 * random01(seed + k);
            return (shaded(tone, rib, along), true);
        }
    }
    (Vec3::splat(0.8), false)
}

/// From the middle of a card, -1 to 1 each way.
fn from_middle(on: Vec2) -> Vec2 {
    2.0 * on - 1.0
}

/// Twigs out of the middle, with leaves either side of each and one at its
/// end.
fn spray(on: Vec2) -> Dab {
    topmost(
        from_middle(on),
        42,
        |k| {
            let random = |n: u32| random01(9000 + 7 * k + n);
            let (twig, step) = (k % 6, k / 6);
            let turn = TAU * (twig as f32 + 0.5 * random01(77 + twig)) / 6.0;
            let out = Vec2::from_angle(turn);
            if step == 6 {
                return (0.55 * out, out, 0.42, 0.19);
            }
            let side = if step % 2 == 0 { 1.0 } else { -1.0 };
            let from = out * (0.04 + 0.095 * step as f32);
            let way = Vec2::from_angle(turn + side * (0.75 + 0.35 * random(0)));
            (from, way, 0.36 + 0.09 * random(1), 0.17 + 0.03 * random(2))
        },
        400,
    )
}

/// Long narrow leaves hanging round a twig, as bamboo's.
fn lances(on: Vec2) -> Dab {
    topmost(
        from_middle(on),
        20,
        |k| {
            let random = |n: u32| random01(5000 + 7 * k + n);
            let way = Vec2::from_angle(TAU * (0.382 * k as f32 + 0.12 * random(0)));
            let from = way * (0.02 + 0.32 * random(1));
            (from, way, 0.56 + 0.1 * random(2), 0.15)
        },
        500,
    )
}

/// A maple's leaves: five points each, no two turned as far.
fn stars(on: Vec2) -> Dab {
    let on = from_middle(on);
    for k in (0..24_u32).rev() {
        let random = |n: u32| random01(3000 + 7 * k + n);
        let middle =
            Vec2::from_angle(2.4 * k as f32 + 0.8 * random(0)) * 0.78 * (k as f32 / 23.0).sqrt();
        let turn = TAU * random(1);
        for lobe in 0..5 {
            let bent = [0.0, 0.85, -0.85, 1.75, -1.75][lobe];
            let long = [0.24, 0.215, 0.215, 0.15, 0.15][lobe];
            let way = Vec2::from_angle(turn + bent);
            if let Some((rib, along)) = leaf(on, middle - 0.03 * way, way, long, 0.122) {
                let tone = random(2);
                let turned = Vec3::new(0.8, 0.68, 0.75).lerp(Vec3::new(1.25, 1.35, 1.0), tone);
                return (turned * shaded(0.55, rib, along), true);
            }
        }
    }
    (Vec3::splat(0.85), false)
}

/// Tufts of needles.
fn needles(on: Vec2) -> Dab {
    let on = from_middle(on);
    for tuft in (0..9_u32).rev() {
        let random = |n: u32| random01(1500 + 13 * tuft + n);
        let out = Vec2::from_angle(TAU * tuft as f32 / 8.0 + 0.5 * random(0));
        let middle = if tuft == 8 {
            Vec2::ZERO
        } else {
            out * (0.4 + 0.18 * random(1))
        };
        let off = on - middle;
        let far = off.length();
        if far > 0.42 {
            continue;
        }
        let turn = off.to_angle() / TAU * 34.0 + 0.5 * random(2);
        let which = turn.floor();
        let own = random01((which.rem_euclid(34.0)) as u32 + 40 * tuft);
        let wide = 0.32 - 0.26 * far;
        if far < 0.26 + 0.16 * own && ((turn - which - 0.5).abs() < wide || far < 0.06) {
            let shade = 0.55 + 1.1 * far + 0.35 * own;
            return (Vec3::new(1.05, 1.0, 0.85) * shade, true);
        }
    }
    (Vec3::splat(0.8), false)
}

/// A metre of a frond: its leaflets either side of its rib, cut apart towards
/// their ends.
fn frond(on: Vec2) -> Dab {
    let out = (2.0 * on.y - 1.0).abs();
    let comb = ((on.x * 7.0 - 1.1 * out).rem_euclid(1.0) - 0.5).abs() * 2.0;
    let there = out < 0.07 || comb > 0.1 + 0.62 * smoothstep(0.1, 1.0, out);
    let rib = 1.0 - smoothstep(0.03, 0.08, out);
    let shade = 0.68 + 0.4 * comb + 0.25 * out;
    (
        Vec3::splat(shade).lerp(Vec3::new(1.6, 1.3, 1.1), 0.7 * rib),
        there,
    )
}

/// A metre of a broad leaf: its rib and its veins.
fn blade(on: Vec2) -> Dab {
    let out = (2.0 * on.y - 1.0).abs();
    let vein = ((on.x * 5.0 - 1.3 * out).rem_euclid(1.0) - 0.5).abs() * 2.0;
    let rib = 1.0 - smoothstep(0.03, 0.08, out);
    let light = (0.3 * smoothstep(0.86, 0.97, vein)).max(0.7 * rib);
    let shade = 0.86 + 0.2 * wavy(on * Vec2::new(6.0, 8.0), IVec2::new(6, 8), 61);
    (Vec3::splat(shade * (1.0 + 0.7 * light)), true)
}

/// The skin of a cactus: its ribs, eight to a tile, with their tufts of
/// spines along them.
fn ribs(on: Vec2) -> Dab {
    let across = (on.x * 8.0).rem_euclid(1.0);
    let ridge = (PI * across).sin();
    let own = (on.x * 8.0).rem_euclid(8.0).floor();
    let along = (on.y * 14.0 + 0.5 * (own % 2.0)).rem_euclid(1.0);
    let spine = Vec2::new((across - 0.5) * 2.2, along - 0.5).length();
    let tone = 0.12 * wavy(on * 6.0, IVec2::splat(6), 91);
    let shade = 0.5 + 0.55 * ridge.powf(0.7) + tone;
    let spines = 1.0 - smoothstep(0.1, 0.24, spine);
    (
        Vec3::splat(shade).lerp(Vec3::new(1.9, 1.6, 1.5), 0.55 * spines),
        true,
    )
}

/// Bare rock: its grain, coarse and fine, worn a little into lying beds, and
/// cracks that wander through it.
fn stone(on: Vec2) -> Dab {
    let noise = |every: i32, seed: u32| wavy(on * every as f32, IVec2::splat(every), seed);
    let bent =
        Vec2::new(noise(4, 211), noise(4, 223)) + 0.4 * Vec2::new(noise(9, 227), noise(9, 229));
    let beds = wavy(
        Vec2::new(on.x * 3.0, on.y * 17.0) + Vec2::new(0.0, 1.6 * bent.x),
        IVec2::new(3, 17),
        241,
    );
    let grain = 0.45 * noise(7, 251) + 0.33 * noise(19, 257) + 0.22 * noise(47, 263);
    let fine = noise(90, 269);
    // (Where a slow noise crosses its middle, thin, and not everywhere.)
    let crack = |every: IVec2, seed: u32, thin: f32| {
        let at = on * every.as_vec2() + 1.3 * bent;
        let line = (wavy(at, every, seed) - 0.5).abs();
        (1.0 - smoothstep(0.0, thin, line)) * smoothstep(0.4, 0.62, noise(5, seed + 9))
    };
    let cracks = crack(IVec2::new(6, 4), 271, 0.035).max(0.7 * crack(IVec2::new(13, 8), 277, 0.05));
    let shade = (0.08 + 0.62 * beds + 1.02 * grain + 0.22 * fine).max(0.12) * (1.0 - 0.6 * cracks);
    let warm = noise(6, 307) - 0.5;
    (
        Vec3::new(1.0 + 0.2 * warm, 1.0, 1.0 - 0.18 * warm) * shade * 1.02,
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_leaves_are_there_and_so_are_the_gaps_between_them() {
        for (layer, picture) in PICTURES.iter().enumerate() {
            let count = 64;
            let points = (0..count * count)
                .map(|k| (Vec2::new((k % count) as f32, (k / count) as f32) + 0.5) / count as f32);
            let there = points.clone().filter(|&on| picture(on).1).count();
            let share = there as f32 / (count * count) as f32;
            match layer {
                0..=2 | 8..=10 => assert_eq!(share, 1.0, "{layer}"),
                _ => assert!((0.25..0.8).contains(&share), "{layer}: {share}"),
            }
            // As light as the plant's colour says, more or less.
            let lit: Vec3 = points
                .filter(|&on| picture(on).1)
                .map(|on| picture(on).0)
                .sum();
            let mean = lit.element_sum() / 3.0 / there as f32;
            assert!((0.65..1.25).contains(&mean), "{layer}: {mean}");
        }
    }

    #[test]
    fn what_repeats_has_no_seams() {
        let repeating = PICTURES[..2].iter().chain(&PICTURES[9..]);
        for (layer, picture) in repeating.enumerate() {
            for k in 0..200 {
                let on = k as f32 / 200.0;
                for (a, b) in [
                    (Vec2::new(0.0, on), Vec2::new(0.99999, on)),
                    (Vec2::new(on, 0.0), Vec2::new(on, 0.99999)),
                ] {
                    let apart = (picture(a).0 - picture(b).0).abs().max_element();
                    assert!(apart < 0.02, "{layer}: {apart} at {on}");
                }
            }
        }
    }
}
