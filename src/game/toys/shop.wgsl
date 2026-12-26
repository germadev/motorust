// What Juguetería is made of (see src/game/toys/kit.rs): the standard
// material in the colour of each vertex and, over it, what its colour's
// alpha says it is: shiny plastic, printed card, a sign lit from behind,
// plush, a wall's paint, steel, a lamp, wood, the floor, a carpet or the dark
// over the lamps. What shines has the shop round it on it: its rows of lamps,
// worked out from where they hang, its dark ceiling and its bright walls.

#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{lights, view},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    shadows::fetch_directional_shadow,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var prints: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var prints_sampler: sampler;
struct Shop {
    // How far apart the lamps hang, along x and along z, and half how big
    // each is (m).
    lamps: vec4<f32>,
    // How high they hang; and what all of a mesh is of, whatever its colours
    // say (none, if below 0).
    more: vec4<f32>,
}
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var<uniform> shop: Shop;

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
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

// How much of a pixel is within `wide` of a whole number of `x`: a line as
// thin as it is near by, and what it comes to far off.
fn line(x: f32, wide: f32) -> f32 {
    let step = max(fwidth(x), 1e-5);
    let far = abs(fract(x + 0.5) - 0.5);
    let seen = clamp((wide + 0.5 * step - far) / step, 0.0, 1.0);
    return mix(seen, min(2.0 * wide, 1.0), smoothstep(0.3, 0.9, step));
}

// The shop's light that comes from where `way` leads from `at`, off
// something `rough`: the lamps in their rows overhead, blurred as far as they
// are and as it is rough.
fn lamps_seen(at: vec3<f32>, way: vec3<f32>, rough: f32) -> f32 {
    if way.y < 0.03 {
        return 0.0;
    }
    let far = (shop.more.x - at.y) / way.y;
    if far < 0.0 {
        return 0.0;
    }
    let on = at.xz + way.xz * far;
    let from_lamp = abs(on - round(on / shop.lamps.xy) * shop.lamps.xy);
    let blur = 0.12 + rough * far * 0.55 + 0.5 * (fwidth(on.x) + fwidth(on.y));
    let in_it = 1.0 - smoothstep(shop.lamps.zw - blur, shop.lamps.zw + blur, from_lamp);
    let spread = shop.lamps.z / (shop.lamps.z + 0.7 * blur);
    return in_it.x * in_it.y * spread * exp(-0.007 * far);
}

// The room round it, the way `way` leads: bright walls, dark over them.
fn room(way: vec3<f32>) -> vec3<f32> {
    let wall = vec3(0.62, 0.58, 0.55);
    let over = vec3(0.06, 0.08, 0.13);
    let under = vec3(0.42, 0.39, 0.36);
    return mix(mix(under, wall, smoothstep(-0.3, 0.05, way.y)), over, smoothstep(0.12, 0.45, way.y));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let at = in.world_position.xyz;
    let to_eye = view.world_position.xyz - at;
    let far = length(to_eye);
    let look = to_eye / max(far, 1e-3);
    var normal = pbr_input.N;
    var color = pbr_input.material.base_color.rgb;
    var kind = 10.0;
#ifdef VERTEX_COLORS
    kind = round(in.color.a * 10.0);
#endif
    if shop.more.y >= 0.0 {
        kind = shop.more.y;
    }
    // What lies flat has its pattern over the ground, what stands up it.
    let flat_ = abs(normal.y) > 0.7;
    let up_it = vec2(select(at.x, at.z, abs(normal.x) > abs(normal.z)), at.y);
    let on = select(up_it, at.xz, flat_);

    var glow = vec3(0.0);
    var rough = 0.34;
    var shine = 1.0;
    var held = 1.0;

    if kind > 11.5 {
        // A sign: its picture, lit from behind.
        let shown = textureSample(prints, prints_sampler, in.uv).rgb;
        color *= shown * 0.5;
        glow = shown * in.color.rgb * 1.15;
        shine = 0.35;
    } else if kind > 10.5 {
        // Printed card, varnished.
        color *= textureSample(prints, prints_sampler, in.uv).rgb;
        rough = 0.4;
        shine = 0.6;
    } else if kind > 9.5 {
        // Plastic.
        rough = 0.3;
    } else if kind > 8.5 {
        // Plush: pale round its edges, where one looks through its pile.
        let pile = noise2(on * 5.0) * 0.6 + noise2(on * 13.0) * 0.4;
        let near = 1.0 - smoothstep(60.0, 180.0, far);
        color *= 1.0 + 0.5 * (pile - 0.5) * near;
        color += color * 0.55 * pow(1.0 - clamp(dot(normal, look), 0.0, 1.0), 2.0);
        rough = 0.95;
        shine = 0.0;
    } else if kind > 7.5 {
        // Paint on a wall.
        color *= 0.97 + 0.06 * noise2(on * 0.8);
        rough = 0.8;
        shine = 0.08;
    } else if kind > 6.5 {
        // Steel.
        color *= 0.9 + 0.12 * noise2(vec2(on.x * 9.0, on.y * 0.6));
        rough = 0.36;
        shine = 2.4;
        pbr_input.material.metallic = 0.4;
    } else if kind > 5.5 {
        // Light.
        glow = color * 2.6;
        color *= 0.3;
        shine = 0.0;
    } else if kind > 4.5 {
        // Wood, varnished: its grain along the longer way it lies.
        let along = vec2(on.x * 0.16, on.y * 2.3);
        let near = 1.0 - smoothstep(80.0, 220.0, far);
        let grain = noise2(along + 3.0 * noise2(on * 0.11)) * 0.6 + noise2(along * vec2(2.0, 4.1)) * 0.4;
        color *= mix(0.95, 0.78 + 0.36 * grain, near);
        rough = 0.42;
        shine = 0.7;
    } else if kind > 3.5 {
        // The shop's floor: big polished tiles, pale, flecked, each a little
        // of its own tone, thin joints between them.
        let tile = at.xz / 7.2;
        let which = floor(tile);
        let near = 1.0 - smoothstep(0.25, 0.9, fwidth(tile.x) + fwidth(tile.y));
        let tone = mix(0.5, hash2(which), near);
        let close = 1.0 - smoothstep(30.0, 90.0, far);
        let fleck = noise2(at.xz * 6.0) * 0.5 + noise2(at.xz * 15.0 + 7.0) * 0.5;
        let cloud = noise2(at.xz * 0.35) * 0.6 + noise2(at.xz * 1.1) * 0.4;
        color = vec3(0.29, 0.262, 0.225) * (0.88 + 0.14 * tone) * (0.92 + 0.14 * cloud);
        color *= 1.0 + 0.3 * (fleck - 0.5) * close;
        let joint = max(line(tile.x, 0.007), line(tile.y, 0.007));
        color *= 1.0 - 0.5 * joint;
        rough = 0.03 + 0.05 * cloud + 0.3 * joint;
        shine = 1.9;
        // (What is over it hides the lamps from it too.)
        let deep = dot(vec4(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), in.world_position);
        if lights.n_directional_lights > 0u
            && (lights.directional_lights[0].flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            held = 0.12 + 0.88 * fetch_directional_shadow(0u, in.world_position, normal, deep, in.position.xy);
        }
    } else if kind > 1.5 {
        // A carpet.
        let near = 1.0 - smoothstep(40.0, 130.0, far);
        let pile = noise2(on * 7.0) * 0.5 + noise2(on * 17.0) * 0.5;
        color *= mix(0.94, 0.72 + 0.5 * pile, near);
        rough = 1.0;
        shine = 0.0;
    } else {
        // The dark over the lamps.
        rough = 1.0;
        shine = 0.0;
    }
    pbr_input.material.perceptual_roughness = max(rough, 0.2);
    pbr_input.material.base_color = vec4(max(color, vec3(0.0)), 1.0);
    var lit = apply_pbr_lighting(pbr_input);
    if shine > 0.0 {
        let way = reflect(-look, normal);
        let aslant = 1.0 - clamp(dot(normal, look), 0.0, 1.0);
        let share = min(shine * (0.04 + 0.62 * pow(aslant, 5.0) * (1.0 - rough)), 0.45);
        let seen = room(way) * 0.8 + vec3(1.0, 0.97, 0.9) * 9.0 * held * lamps_seen(at, way, rough);
        glow += seen * share;
    }
    lit = vec4(lit.rgb + glow, lit.a);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
