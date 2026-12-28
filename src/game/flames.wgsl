// The flames the stadium's cannons throw (see src/game/supercross.rs): a
// card standing on the cannon's mouth and turned to whoever looks at it, with
// gas burning up it, torn to tongues the higher it is.

#import bevy_pbr::{
    forward_io::{Vertex, VertexOutput},
    mesh_functions::get_world_from_local,
    mesh_view_bindings::{globals, view},
    pbr_functions::main_pass_post_lighting_processing,
    pbr_types,
    view_transformations::position_world_to_clip,
}

// How often it is thrown, for how long, and after how long the first time
// (s); how high it goes (m).
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> burst: vec4<f32>;

// How fast the gas goes up (m/s).
const RISES: f32 = 21.0;

fn since() -> f32 {
    let time = globals.time - burst.z;
    return time - burst.x * floor(time / burst.x);
}

fn hash1(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1137));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * (r.x + 0.37));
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

fn billows(p: vec2<f32>) -> f32 {
    return 0.52 * noise(p) + 0.28 * noise(p * 2.1 + 7.3) + 0.2 * noise(p * 4.3 + 19.1);
}

// The card: x across it and y up it (m), about the mouth.
@vertex
fn vertex(in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = get_world_from_local(in.instance_index);
    let mouth = world_from_local[3].xyz;
    let looks = view.world_position.xz - mouth.xz;
    let across = normalize(vec2(looks.y, -looks.x) + vec2(1e-5, 0.0));
    // Resting, there is none of it to draw.
    let burns = select(0.0, 1.0, since() < burst.y + burst.w / RISES);
    let at = in.position.xy * burns;
    let world = mouth + vec3(across.x * at.x, at.y, across.y * at.x);
    out.world_position = vec4(world, 1.0);
    out.position = position_world_to_clip(world);
    out.world_normal = vec3(looks.x, 0.0, looks.y);
    out.uv = in.position.xy;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let now = since();
    let seed = burst.z * 3.7 + floor((globals.time - burst.z) / burst.x) * 5.1;
    let high = in.uv.y / burst.w;
    // Lit from the mouth up, and, let go, blown out from there too.
    let front = now * RISES / burst.w;
    let tail = (now - burst.y) * RISES / burst.w;
    let gas = globals.time * RISES * 0.55;

    // It sways as a whole, and its edges are torn, more the higher.
    let sway = (noise(vec2(seed, in.uv.y * 0.35 - gas * 0.35)) - 0.5) * 1.5 * high;
    let curl = (billows(vec2(in.uv.x * 0.9 + seed, in.uv.y * 0.34 - gas * 0.4)) - 0.5)
        * 2.0 * smoothstep(0.0, 0.6, high);
    let x = in.uv.x - sway - curl;
    let wide = mix(0.16, 1.15, smoothstep(0.0, 0.55, high)) * (1.0 - 0.45 * smoothstep(0.6, 1.0, high));
    let body = 1.0 - abs(x) / wide;
    let torn = billows(vec2(x * 2.1 - seed, in.uv.y * 0.42 - gas * 0.6));
    var heat = body + (torn - 0.55) * mix(0.6, 3.4, smoothstep(0.05, 0.8, high));
    heat -= 1.1 * smoothstep(0.55, 1.0, high);
    heat -= 3.0 * smoothstep(-0.12, 0.05, high - front + 0.12 * torn);
    heat -= 3.0 * smoothstep(0.1, -0.1, high - tail - 0.25 * (torn - 0.5));

    // From a dark red at its edges to nearly white in its heart.
    let red = vec3(1.1, 0.10, 0.01);
    let orange = vec3(2.8, 0.75, 0.05);
    let yellow = vec3(4.2, 2.3, 0.45);
    let white = vec3(6.0, 4.8, 2.4);
    let cooler = 0.85 * heat - 0.4 * high;
    var color = mix(red, orange, smoothstep(0.02, 0.3, cooler));
    color = mix(color, yellow, smoothstep(0.28, 0.65, cooler));
    color = mix(color, white, smoothstep(0.65, 1.05, cooler));
    let alpha = smoothstep(0.0, 0.6, heat) * mix(0.95, 0.75, high);
    if alpha < 0.004 {
        discard;
    }

    var pbr_input = pbr_types::pbr_input_new();
    pbr_input.frag_coord = in.position;
    pbr_input.world_position = in.world_position;
    pbr_input.material.flags = pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT
        | pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT
        | pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_BLEND;
    return main_pass_post_lighting_processing(pbr_input, vec4(color, alpha));
}
