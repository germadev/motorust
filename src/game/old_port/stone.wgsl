// What the old city on the bay is built of (see src/game/old_port/kit.rs): the
// standard material in the colour of each vertex, and over it, on coordinates
// in metres, what its colour's alpha says it is: limestone in courses; the
// same laid as a street and walked smooth; dressed stone, plain; roof tiles;
// louvered shutters; glass; sheets of lead; paint; or a rough rock.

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
        // Limestone in courses, no two blocks of one shade, stained by the
        // rain down from the top of the wall, its joints fine and dark.
        let course = 0.42 + 0.12 * hash2(vec2(floor(on.y / 2.6), 3.0));
        let piece = laid(on, vec2(0.92, course));
        let tone = hash2(piece.xy + 5.0);
        let joint = max(line(piece.z, 0.035), line(on.y / course, 0.07));
        let grain = noise2(on * 7.0);
        let broad = noise2(on * 0.11 + 4.0);
        let runs = noise2(vec2(on.x * 0.8, on.y * 0.09));
        color *= 0.74 + 0.24 * tone + 0.16 * broad + 0.2 * (grain - 0.5) * near;
        color = mix(color, color * vec3(1.05, 0.97, 0.84), hash2(piece.xy + 29.0));
        color *= 1.0 - 0.24 * smoothstep(0.5, 0.85, runs);
        color *= 1.0 - 0.42 * joint;
        height = -0.025 * joint + 0.015 * grain;
    } else if kind > 8.5 {
        // A street of the same stone, worn smooth: it shines a little.
        let piece = laid(on, vec2(1.15, 0.62));
        let tone = hash2(piece.xy + 11.0);
        let joint = max(line(piece.z, 0.025), line(on.y / 0.62, 0.05));
        let broad = noise2(on * 0.16);
        let grain = noise2(on * 5.0);
        color *= 0.8 + 0.16 * tone + 0.14 * broad + 0.08 * (grain - 0.5) * near;
        color *= 1.0 - 0.34 * joint;
        height = -0.01 * joint;
        rough = 0.42 + 0.25 * grain + 0.2 * joint;
    } else if kind > 7.5 {
        // Curved tiles in rows down the roof, each row lapping the next, from
        // fresh orange to a bleached, lichened brown.
        let across = on.x / 0.24;
        let row = on.y / 0.36;
        let which = vec2(floor(across), floor(row));
        let tone = hash2(which + 17.0);
        let patches = noise2(on * 0.33 + 9.0);
        let round = abs(sin(3.14159 * across));
        let lap = line(row, 0.14);
        color = mix(color, color * vec3(0.8, 0.84, 0.86), smoothstep(0.45, 0.8, patches));
        color *= mix(0.88, 0.62 + 0.5 * tone, near);
        color *= mix(1.0, 0.55 + 0.5 * sqrt(round), near);
        color *= 1.0 - 0.3 * lap * near;
        height = 0.05 * round + 0.02 * fract(row);
    } else if kind > 6.5 {
        // Dressed stone, plain: frames, ledges, statues.
        let grain = noise3(at * 6.0);
        let broad = noise3(at * 0.6);
        color *= 0.82 + 0.2 * broad + 0.12 * (grain - 0.5) * near;
        height = 0.006 * grain;
        rough = 0.75;
    } else if kind > 5.5 {
        // Shutters: slats, in a frame.
        let slats = line(on.y / 0.075, 0.45) * near;
        color *= 0.92 - 0.4 * slats;
        rough = 0.6;
    } else if kind > 4.5 {
        // Glass: dark, the sky on it, in small panes.
        let bars = max(line(on.x / 0.5, 0.1), line(on.y / 0.55, 0.09));
        color = mix(color, vec3(0.5, 0.48, 0.42), bars * near);
        shine = (1.0 - bars) * lights.ambient_color.rgb * view.exposure * (0.06 + 0.6 * pow(aslant, 3.0));
        rough = 0.14 + 0.5 * bars;
    } else if kind > 3.5 {
        // Lead, in sheets with standing seams.
        let seam = line(on.x / 0.65, 0.08);
        let stain = noise2(vec2(on.x * 0.8, on.y * 0.3));
        color *= 0.72 + 0.4 * stain;
        color *= 1.0 + 0.25 * seam;
        height = 0.03 * seam;
        rough = 0.55;
    } else if kind > 2.5 {
        // Rough rock, in strata.
        let strata = noise2(vec2(on.x * 0.12, on.y * 1.3));
        let grain = noise3(at * 1.4);
        color *= 0.55 + 0.4 * strata + 0.35 * grain;
        height = 0.25 * grain + 0.12 * strata;
    } else {
        // Paint on wood, iron or cloth, a little worn.
        let worn = noise3(at * 1.1);
        color *= 0.92 + 0.12 * worn;
        rough = 0.6 + 0.2 * worn;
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
