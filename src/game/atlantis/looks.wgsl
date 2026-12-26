// What Atlantis is built of (see src/game/atlantis/looks.rs): the standard
// material in the colour of each vertex, and over it what its first
// coordinate says it is: mother-of-pearl, in growth lines and with the
// colours of a shell where it is seen aslant; gold gone green; stone, worn
// and grown over; or coral, in pores.

#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}

// How far off its detail is seen (m).
const SEEN: vec2<f32> = vec2(50.0, 190.0);

fn hash(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2(0.0, 1.0);
    return mix(
        mix(mix(hash(i), hash(i + e.yxx), u.x), mix(hash(i + e.xyx), hash(i + e.yyx), u.x), u.y),
        mix(mix(hash(i + e.xxy), hash(i + e.yxy), u.x), mix(hash(i + e.xyy), hash(i + e.yyy), u.x), u.y),
        u.z,
    );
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
    let kind = in.uv.x;
    let normal = pbr_input.N;
    var color = pbr_input.material.base_color.rgb;

    let broad = noise(at * 0.21);
    let middle = noise(at * 0.9 + 7.0);
    let fine = noise(at * 4.3);
    let aslant = 1.0 - clamp(dot(normal, look), 0.0, 1.0);
    var grown = smoothstep(0.52, 0.8, 0.65 * broad + 0.35 * middle) * (0.3 + 0.7 * clamp(normal.y, 0.0, 1.0));
    var height = 0.0;

    if kind < 0.5 {
        // Mother-of-pearl. (Its lines, only while they are wider than a pixel.)
        let line = at.y * 1.7 + 1.6 * middle + 0.6 * broad;
        let lines = sin(line * 6.2831853) * (1.0 - smoothstep(0.15, 0.6, fwidth(line)));
        color *= 0.84 + 0.2 * broad + 0.1 * middle + 0.05 * lines;
        let hue = 0.5 + 0.5 * cos(6.2831853 * (1.3 * aslant + 0.5 * broad + vec3(0.0, 0.33, 0.67)));
        color = mix(color, color * (0.75 + 0.6 * hue), 0.2 + 0.6 * aslant);
        pbr_input.material.perceptual_roughness = 0.34 + 0.2 * middle;
        height = 0.03 * lines + 0.05 * middle;
        grown *= 0.55;
    } else if kind < 1.5 {
        // Gold, green where the sea has got to it.
        let green = smoothstep(0.6, 0.88, 0.5 * middle + 0.5 * broad + 0.15 * (fine - 0.5));
        color = mix(color * (0.85 + 0.3 * fine), vec3(0.09, 0.33, 0.28), 0.75 * green);
        pbr_input.material.metallic = 0.55 * (1.0 - green);
        pbr_input.material.perceptual_roughness = mix(0.3, 0.8, green);
        height = 0.03 * fine;
        grown *= 0.3;
    } else if kind < 2.5 {
        // Stone, and old wood and iron: worn, and grown over.
        color *= 0.62 + 0.4 * broad + 0.28 * middle + 0.16 * fine;
        pbr_input.material.perceptual_roughness = 0.92;
        height = 0.12 * middle + 0.07 * fine;
        grown = min(1.4 * grown + 0.12, 1.0);
    } else {
        // Coral: pores, paler at their edges, and light through its thin parts.
        let pores = noise(at * 7.0);
        color *= 0.72 + 0.5 * pores + 0.2 * (middle - 0.5);
        color = mix(color, color * 1.7 + 0.03, 0.7 * aslant * aslant);
        pbr_input.material.perceptual_roughness = 0.85;
        height = 0.05 * pores;
        grown *= 0.15;
    }
    // What has grown over it, brown green and rusty red.
    let weed = mix(vec3(0.055, 0.12, 0.075), vec3(0.17, 0.075, 0.06), smoothstep(0.45, 0.7, noise(at * 0.33 + 19.0)));
    color = mix(color, weed * (0.6 + 0.9 * fine), 0.7 * grown);
    pbr_input.material.base_color = vec4(color, 1.0);
    pbr_input.N = normalize(mix(normal, bumped(at, normal, height), near));

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, apply_pbr_lighting(pbr_input));
    return out;
}
