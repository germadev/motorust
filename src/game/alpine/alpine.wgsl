// What Puerto Alpino's village, its railway and its gallery are built of (see
// src/game/alpine/kit.rs): the standard material in the colour of each
// vertex, and over it, on coordinates in metres, what its colour's alpha says
// it is: lime plaster; logs; shingles; masonry; glass; cast concrete; paint
// on steel; a railway's bed, with its sleepers; or a cow's hide.

#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{lights, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}

// How far off its finest detail is seen (m).
const SEEN: vec2<f32> = vec2(25.0, 110.0);

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2(0.0, 1.0);
    return mix(
        mix(hash2(i), hash2(i + e.yx), u.x),
        mix(hash2(i + e.xy), hash2(i + e.yy), u.x),
        u.y,
    );
}

fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2(0.0, 1.0);
    return mix(
        mix(mix(hash3(i), hash3(i + e.yxx), u.x), mix(hash3(i + e.xyx), hash3(i + e.yyx), u.x), u.y),
        mix(mix(hash3(i + e.xxy), hash3(i + e.yxy), u.x), mix(hash3(i + e.xyy), hash3(i + e.yyy), u.x), u.y),
        u.z,
    );
}

// A line `wide` round every whole number of `x`, as sharp as a pixel lets it
// be, and gone where it would be much thinner than one.
fn line(x: f32, wide: f32) -> f32 {
    let pixel = max(fwidth(x), 1e-5);
    let off = abs(fract(x - 0.5) - 0.5);
    let drawn = 1.0 - smoothstep(0.5 * wide, 0.5 * wide + pixel, off);
    return drawn * clamp(3.0 * wide / pixel, 0.0, 1.0);
}

// A normal leaning as a surface `height` metres over this one would.
fn bumped(at: vec3<f32>, normal: vec3<f32>, height: f32) -> vec3<f32> {
    let dx = dpdx(at);
    let dy = dpdy(at);
    let across = cross(dy, normal);
    let down = cross(normal, dx);
    let area = dot(dx, across);
    let lean = sign(area) * (dpdx(height) * across + dpdy(height) * down);
    return normalize(max(abs(area), 1e-6) * normal - lean);
}

// Where two coordinates lie in rows `size` big, each other one shifted by
// half, as bricks are laid: which piece it is, and how far across it.
fn laid(on: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let row = floor(on.y / size.y);
    let piece = vec2(on.x / size.x + 0.5 * (row - 2.0 * floor(row / 2.0)), on.y / size.y);
    return vec4(floor(piece), fract(piece));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let at = in.world_position.xyz;
    let to_eye = view.world_position.xyz - at;
    let far = length(to_eye);
    let look = to_eye / max(far, 1e-3);
    let near = 1.0 - smoothstep(SEEN.x, SEEN.y, far);
    let kind = round(in.color.a * 10.0);
    let on = in.uv;
    let normal = pbr_input.N;
    let aslant = 1.0 - clamp(dot(normal, look), 0.0, 1.0);
    var color = pbr_input.material.base_color.rgb;
    var height = 0.0;
    var shine = vec3(0.0);
    var rough = 0.9;

    if kind > 9.5 {
        // Lime plaster, laid by hand: broad stains, damp at its foot.
        let broad = noise2(on * 0.5 + 7.0);
        let grain = noise2(on * 9.0);
        color *= 0.86 + 0.16 * broad + 0.06 * (grain - 0.5) * near;
        height = 0.012 * grain + 0.02 * broad;
    } else if kind > 7.5 {
        // Logs, one on another, their grain along them, some paler.
        let log = on.y / 0.26;
        let which = floor(log);
        let off = abs(fract(log) - 0.5) * 2.0;
        let grain = noise2(vec2(on.x * 1.6 + which * 17.0, on.y * 34.0));
        let tone = hash2(vec2(which, floor(on.x / 5.0) + 3.0));
        let gap = line(log, 0.12);
        color *= 0.74 + 0.3 * tone + 0.3 * (grain - 0.4) * near;
        color *= 1.0 - 0.55 * gap;
        height = 0.05 * sqrt(max(1.0 - off * off, 0.0)) + 0.006 * grain;
        rough = 0.82;
    } else if kind > 6.5 {
        // Grass and earth on top of a roof, here and there under snow.
        let broad = noise3(at * 0.32);
        let fine = noise3(at * 3.2);
        color *= 0.7 + 0.4 * fine + 0.2 * broad;
        let snow = smoothstep(0.5, 0.56, broad + 0.12 * (fine - 0.5)) * step(0.6, normal.y);
        color = mix(color, vec3(0.78, 0.82, 0.88), snow);
        height = 0.05 * fine + 0.08 * snow;
    } else if kind > 5.5 {
        // Shingles, in rows, each its own weathered shade.
        let piece = laid(on, vec2(0.3, 0.36));
        let tone = hash2(piece.xy + 11.0);
        let edge = max(line(on.y / 0.36, 0.1), near * line(piece.z, 0.06));
        let moss = smoothstep(0.55, 0.8, noise2(on * 0.4 + 2.0));
        color *= 0.7 + 0.5 * tone;
        color = mix(color, color * vec3(0.8, 0.95, 0.6), 0.5 * moss);
        color *= 1.0 - 0.45 * edge;
        height = 0.03 * (1.0 - piece.w) + 0.01 * tone;
    } else if kind > 4.5 {
        // Glass: dark, the sky on it, in its sashes.
        shine = lights.ambient_color.rgb * view.exposure * (0.08 + 0.7 * pow(aslant, 3.0));
        rough = 0.12;
    } else if kind > 3.5 {
        // Masonry: rough stones in courses, their joints paler.
        let piece = laid(on, vec2(0.95, 0.46));
        let tone = hash2(piece.xy + 5.0);
        let joint = max(line(piece.z, 0.05), line(on.y / 0.46, 0.1));
        let grain = noise2(on * 6.0);
        let stain = noise2(vec2(on.x * 0.7, on.y * 0.16));
        color *= 0.62 + 0.42 * tone + 0.25 * (grain - 0.5) * near;
        color = mix(color, color * vec3(1.06, 0.98, 0.86), hash2(piece.xy + 29.0));
        color *= 1.0 - 0.3 * smoothstep(0.45, 0.85, stain);
        color = mix(color, vec3(0.34, 0.33, 0.3), 0.5 * joint);
        height = -0.03 * joint + 0.02 * grain;
    } else if kind > 2.5 {
        // Concrete: the boards it was cast in, and water's stains down it.
        let boards = max(line(on.x / 2.4, 0.01), line(on.y / 0.6, 0.03));
        let stain = noise2(on * 0.22) * 0.5 + 0.5 * noise2(vec2(on.x * 1.7, on.y * 0.2));
        let grain = noise2(on * 11.0);
        color *= 0.66 + 0.46 * stain + 0.14 * (grain - 0.5) * near;
        color *= 1.0 - 0.22 * boards;
        height = -0.01 * boards + 0.01 * grain;
    } else if kind > 1.5 {
        // Paint on steel or wood, a little worn.
        let worn = noise3(at * 1.1);
        color *= 0.92 + 0.12 * worn;
        rough = 0.38 + 0.2 * worn;
    } else if kind > 0.5 {
        // A railway's bed: broken stone, the sleepers across it.
        let stones = noise2(on * 7.0);
        color *= 0.6 + 0.7 * stones * near + 0.35 * (1.0 - near);
        let sleeper = line(on.y / 0.65, 0.4) * (1.0 - smoothstep(0.95, 1.0, abs(on.x)));
        color = mix(color, vec3(0.12, 0.09, 0.07), sleeper);
        height = 0.05 * stones * (1.0 - sleeper) + 0.05 * sleeper;
    } else {
        // Hide: white, in big patches of its colour.
        let patches = noise2(on * 1.9) + 0.35 * noise2(on * 5.0) - 0.17;
        color = mix(vec3(0.72, 0.68, 0.6), color, smoothstep(0.42, 0.47, patches));
        rough = 0.75;
    }
    pbr_input.material.perceptual_roughness = rough;
    pbr_input.material.base_color = vec4(max(color, vec3(0.0)), 1.0);
    pbr_input.N = normalize(mix(normal, bumped(at, normal, height), near));

    var lit = apply_pbr_lighting(pbr_input);
    lit = vec4(lit.rgb + shine, lit.a);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
