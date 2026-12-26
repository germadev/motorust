// What of Atlantis is only light (see src/game/atlantis/looks.rs), added to
// what is behind it: the glass of its bubbles, seen where it is looked at
// aslant, and the shafts of light down from the surface, soft at their
// edges and their ends.

#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::{fog, globals, view},
}

// 0, glass; 1, shafts.
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> kind: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let at = in.world_position.xyz;
    let to_eye = view.world_position.xyz - at;
    let far = length(to_eye);
    let look = to_eye / max(far, 1e-3);
    // As much of it as the haze leaves.
    let left = clamp((fog.be.y - far) / max(fog.be.y - fog.be.x, 1.0), 0.0, 1.0);
    var light = 0.0;
    if kind.x < 0.5 {
        let aslant = 1.0 - abs(dot(normalize(in.world_normal), look));
        // (A film of colours, and a slow gleam over it.)
        let gleam = sin(at.x * 0.13 + at.y * 0.21 + globals.time * 0.5)
            * sin(at.z * 0.17 - at.y * 0.09 - globals.time * 0.33);
        light = 0.32 + 3.6 * pow(aslant, 3.0) + 0.35 * max(gleam, 0.0);
        let film = 0.8 + 0.3 * cos(6.2831853 * (1.4 * aslant + 0.02 * at.y + vec3(0.0, 0.3, 0.6)));
        return vec4(in.color.rgb * film * light * left, 0.0);
    }
    let across = 1.0 - in.uv.x * in.uv.x;
    let along = smoothstep(0.0, 0.16, in.uv.y) * (1.0 - smoothstep(0.35, 1.0, in.uv.y));
    let slow = 0.7 + 0.3 * sin(globals.time * 0.45 + at.x * 0.07 + at.z * 0.05);
    light = across * across * along * slow * smoothstep(1.0, 16.0, far);
    return vec4(in.color.rgb * light * left, 0.0);
}
