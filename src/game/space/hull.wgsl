// What Space Station is built of (see src/game/space/kit.rs): the standard
// material in the colour of each vertex, and over it, on coordinates in
// metres, what its colour's alpha says it is: painted panels, seamed,
// riveted and streaked; bare metal; crinkled foil; concrete, in the boards'
// lines; rock; solar cells; or glass, dark and shining aslant.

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

    if kind > 9.5 {
        // Painted panels, laid as bricks are.
        let row = floor(on.y / 1.5);
        let panel = vec2(on.x / 2.6 + 0.5 * (row - 2.0 * floor(row / 2.0)), on.y / 1.5);
        let which = floor(panel);
        let seam = max(line(panel.x, 0.008), line(panel.y, 0.014));
        let tone = hash2(which + 3.0);
        let inside = abs(fract(panel) - 0.5);
        let rivets = near * line(on.x * 5.0, 0.22) * line(on.y * 5.0, 0.22)
            * step(0.44, max(inside.x, inside.y));
        // Dirt: broad, and in streaks down from the seams.
        let broad = noise2(on * 0.35 + 5.0);
        let streak = noise2(vec2(on.x * 6.0, on.y * 0.35)) * noise2(vec2(on.x * 1.3 + 9.0, on.y * 0.9));
        color *= 0.95 + 0.08 * tone;
        color *= 1.0 - 0.3 * smoothstep(0.3, 0.75, streak) - 0.16 * broad;
        color = mix(color, color * vec3(0.92, 0.84, 0.74), 0.5 * smoothstep(0.35, 0.7, streak));
        color *= 1.0 - 0.34 * seam - 0.2 * rivets;
        pbr_input.material.perceptual_roughness = 0.42 + 0.2 * broad + 0.1 * tone;
        height = -0.012 * seam + 0.008 * rivets + 0.004 * noise2(on * 0.9 + tone * 40.0);
    } else if kind > 7.5 {
        // Bare metal and painted steel, worn.
        let brushed = noise2(vec2(on.x * 3.0, on.y * 45.0));
        let worn = noise3(at * 1.4);
        color *= 0.82 + 0.16 * brushed * near + 0.25 * (worn - 0.3);
        pbr_input.material.metallic = 0.45;
        pbr_input.material.perceptual_roughness = 0.36 + 0.3 * worn;
    } else if kind > 5.5 {
        // Foil, crinkled.
        let creased = abs(noise3(at * 2.6) - 0.5) + 0.5 * abs(noise3(at * 6.1 + 3.0) - 0.5);
        color *= 0.75 + 0.9 * creased;
        pbr_input.material.metallic = 0.7;
        pbr_input.material.perceptual_roughness = 0.3;
        height = 0.16 * creased;
    } else if kind > 4.5 {
        // Glass: dark, the sky on it.
        let sash = max(line(on.x / 1.4, 0.05), line(on.y / 1.4, 0.05));
        color = mix(color, vec3(0.05), 0.8 * sash);
        shine = lights.ambient_color.rgb * view.exposure * (0.1 + 0.9 * pow(aslant, 3.0)) * (1.0 - sash);
        pbr_input.material.perceptual_roughness = 0.12;
    } else if kind > 3.5 {
        // Concrete: the boards it was cast in, stains and pits.
        let boards = max(line(on.x / 2.4, 0.01), line(on.y / 1.2, 0.02));
        let stain = noise2(on * 0.22) * 0.6 + 0.4 * noise2(vec2(on.x * 1.7, on.y * 0.25));
        let grain = noise2(on * 11.0);
        color *= 0.68 + 0.42 * stain + 0.16 * (grain - 0.5) * near;
        color *= 1.0 - 0.2 * boards;
        pbr_input.material.perceptual_roughness = 0.94;
        height = -0.01 * boards + 0.012 * grain;
    } else if kind > 1.5 {
        // Rock: pits, and dust lying on its top.
        let broad = noise3(at * 0.6);
        let middle = noise3(at * 1.9 + 4.0);
        let fine = noise3(at * 6.5);
        color *= 0.6 + 0.45 * broad + 0.3 * middle + 0.2 * (fine - 0.5);
        let dust = smoothstep(0.45, 0.9, normal.y + 0.35 * (middle - 0.5));
        color = mix(color, vec3(0.2, 0.2, 0.205), 0.6 * dust);
        pbr_input.material.perceptual_roughness = 0.97;
        height = 0.16 * middle + 0.07 * fine - 0.12 * smoothstep(0.62, 0.8, noise3(at * 1.3 + 11.0));
    } else {
        // Solar cells, in their silver lines.
        let cells = max(line(on.x / 0.42, 0.06), line(on.y / 0.42, 0.06));
        let wires = near * line(on.x / 0.14, 0.07);
        let sheets = max(line(on.x / 1.68, 0.03), line(on.y / 1.68, 0.03));
        let tone = hash2(floor(on / 0.42));
        color *= 0.75 + 0.5 * tone;
        color = mix(color, vec3(0.32, 0.36, 0.42), 0.6 * cells + 0.2 * wires);
        color = mix(color, vec3(0.6), sheets);
        shine = lights.ambient_color.rgb * view.exposure * 0.6 * pow(aslant, 4.0);
        pbr_input.material.perceptual_roughness = 0.22;
    }
    pbr_input.material.base_color = vec4(max(color, vec3(0.0)), 1.0);
    pbr_input.N = normalize(mix(normal, bumped(at, normal, height), near));

    var lit = apply_pbr_lighting(pbr_input);
    lit = vec4(lit.rgb + shine, lit.a);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
