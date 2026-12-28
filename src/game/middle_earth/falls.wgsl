// The falls between Rivendell's courts (see src/game/middle_earth/rivendell.rs):
// white water in threads running down, thinner towards its sides.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::globals,
    pbr_functions::main_pass_post_lighting_processing,
    pbr_types,
}

// How light it is (linear).
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> light: vec4<f32>;

fn hash1(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(41.3, 289.1))) * 15731.743);
}

fn noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash1(cell), hash1(cell + vec2(1.0, 0.0)), u.x),
        mix(hash1(cell + vec2(0.0, 1.0)), hash1(cell + vec2(1.0, 1.0)), u.x),
        u.y,
    );
}

// uv: x, across it, from 0 to 1; y, how far down it (m). The spray at its
// foot: x from 2 to 3 across, y from 0 to 1 up.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if in.uv.x > 1.5 {
        let at = vec2(in.uv.x - 2.0, in.uv.y);
        let drift = noise(vec2(at.x * 5.0, at.y * 3.0 - 0.5 * globals.time)
            + in.world_position.xz * 0.2);
        let out = length((at - vec2(0.5, 0.15)) * vec2(2.0, 1.2));
        return veil(in, light.rgb, 0.6 * smoothstep(1.0, 0.1, out) * smoothstep(0.1, 0.8, drift));
    }
    let down = in.uv.y - 5.0 * globals.time;
    let threads = 0.6 * noise(vec2(in.uv.x * 14.0, down * 0.35))
        + 0.4 * noise(vec2(in.uv.x * 31.0, down * 0.8));
    let side = smoothstep(0.0, 0.25, min(in.uv.x, 1.0 - in.uv.x) + 0.12 * (threads - 0.5));
    let color = light.rgb * mix(vec3(0.6, 0.74, 0.8), vec3(1.0), smoothstep(0.3, 0.65, threads));
    return veil(in, color, side * mix(0.55, 0.95, threads));
}

fn veil(in: VertexOutput, color: vec3<f32>, alpha: f32) -> vec4<f32> {
    var pbr_input = pbr_types::pbr_input_new();
    pbr_input.frag_coord = in.position;
    pbr_input.world_position = in.world_position;
    pbr_input.material.flags = pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT
        | pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT
        | pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND;
    return main_pass_post_lighting_processing(pbr_input, vec4(color, alpha));
}
