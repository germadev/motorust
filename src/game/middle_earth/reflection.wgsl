// What stands by still water, mirrored in it (see
// src/game/middle_earth/reflection.rs): each vertex upside down under the
// water's level, drawn where that shows on the water, as near as the water
// there, so that the banks and whatever stands before the water hide it.

#import bevy_pbr::{
    forward_io::{Vertex, VertexOutput},
    mesh_functions,
    mesh_view_bindings::{globals, view},
    pbr_functions::main_pass_post_lighting_processing,
    pbr_types,
    view_transformations::position_world_to_clip,
}

// xyz: towards the sun; w: the water's level (m).
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> sun: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var colors: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var colors_sampler: sampler;

// xy: the middle of the lake it shows in (x and z); z: how far from it, at
// most (m), nought for anywhere; w: how much lighter what it mirrors is than
// the sun alone makes it.
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var<uniform> within: vec4<f32>;

// How light it is in the shade, and how much more facing the sun (as the
// engine's mirror.rs lights what it maps).
const SHADE: f32 = 0.55;
const SUN: f32 = 0.75;
// From how far to how far it fades out (m).
const FADE: vec2<f32> = vec2(230.0, 330.0);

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

// How far along the line from the eye to `p`, under the water, the water is.
fn water_at(eye: vec3<f32>, p: vec3<f32>) -> f32 {
    return (eye.y - sun.w) / max(eye.y - p.y, 1e-3);
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    let eye = view.world_position;
    p.y = 2.0 * sun.w - p.y;
    out.world_position = p;

    // The ripple sways it to and fro, the more the higher it stands.
    let away = normalize(vec2(p.x - eye.x, p.z - eye.z) + vec2(1e-4));
    let deep = max(sun.w - p.y, 0.0);
    let sway = 0.035 * min(deep, 9.0) * sin(1.7 * deep + 1.4 * globals.time + 0.15 * (p.x + p.z));
    let at = p.xyz + vec3(-away.y, 0.0, away.x) * sway;

    var clip = position_world_to_clip(at);
    // As near as the water where it shows, and a hair nearer: the more, the
    // nearer what is mirrored, for one thing to hide another.
    let on_water = position_world_to_clip(eye + (at - eye) * water_at(eye, at));
    let hair = 0.004 + 0.004 * saturate(1.0 - distance(eye, at) / 600.0);
    clip.z = on_water.z / on_water.w * (1.0 + hair) * clip.w;
    out.position = clip;
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex.instance_index);
#ifdef VERTEX_UVS_A
    out.uv = vertex.uv;
#endif
#ifdef VERTEX_COLORS
    out.color = vertex.color;
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex.instance_index;
#endif
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let eye = view.world_position;
    let p = in.world_position.xyz;
    // What is under the water itself, or seen from under it, not at all.
    if p.y > sun.w || eye.y < sun.w + 0.1 {
        discard;
    }
    var color = vec3(1.0);
#ifdef VERTEX_UVS_A
    color = textureSample(colors, colors_sampler, in.uv).rgb;
#endif
#ifdef VERTEX_COLORS
    color *= in.color.rgb;
#endif
    color *= SHADE + SUN * max(dot(normalize(in.world_normal), sun.xyz), 0.0) + within.w;

    let water = eye + (p - eye) * water_at(eye, p);
    if within.z > 0.0 && distance(water.xz, within.xy) > within.z {
        discard;
    }
    // The lower one looks across it, the more it mirrors; broken up by
    // patches of ripples drifting over it.
    let look = normalize(eye - p);
    let grazing = pow(1.0 - saturate(look.y), 4.0);
    let patches = noise(water.xz / 1.6 + vec2(0.35, 0.2) * globals.time);
    let whole = mix(0.55, 1.0, smoothstep(0.25, 0.6, patches));
    let far = 1.0 - smoothstep(FADE.x, FADE.y, distance(eye, p));
    let seen = 0.85 * grazing * whole * far;

    var pbr_input = pbr_types::pbr_input_new();
    pbr_input.frag_coord = in.position;
    pbr_input.world_position = vec4(water, 1.0);
    pbr_input.material.flags = pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT
        | pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT
        | pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND;
    return main_pass_post_lighting_processing(pbr_input, vec4(color, seen));
}
