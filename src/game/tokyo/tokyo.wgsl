// What the city of Tokio de Noche is built of (see src/game/tokyo/kit.rs):
// the standard material in the colour of each vertex, and over it, on
// coordinates in metres, what its colour's alpha says it is: an office's
// front of glass, its floors lit here and there; a block of flats', with its
// balconies; concrete; a shop's sign, its letters from the picture of them; a
// tube or a panel of light; a shop's window; a wooden house's front; tiles;
// paint; or what lamps light up. What is lit shines by itself, whatever the light of the night.

#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{lights, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var letters: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var letters_sampler: sampler;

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

// How much of a pixel lies between `low` and `high` of every whole number of
// `x`: as sharp as it can be near by, and what it comes to on average far
// off, so that a wall of windows does not flicker as the bikes go by.
fn between(x: f32, low: f32, high: f32) -> f32 {
    let wide = max(fwidth(x), 1e-4);
    let a = x - 0.5 * wide;
    let b = x + 0.5 * wide;
    let up_to_a = floor(a) * (high - low) + clamp(fract(a) - low, 0.0, high - low);
    let up_to_b = floor(b) * (high - low) + clamp(fract(b) - low, 0.0, high - low);
    return clamp((up_to_b - up_to_a) / wide, 0.0, 1.0);
}

// How far the pieces of `x`, a metre each, are still told apart: 1 near by,
// 0 where several of them come to one pixel.
fn told(x: vec2<f32>) -> f32 {
    let wide = max(fwidth(x.x), fwidth(x.y));
    return 1.0 - smoothstep(0.35, 1.1, wide);
}

const COOL: vec3<f32> = vec3(0.72, 0.86, 1.0);
const WARM: vec3<f32> = vec3(1.0, 0.7, 0.38);

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let at = in.world_position.xyz;
    let to_eye = view.world_position.xyz - at;
    let look = to_eye / max(length(to_eye), 1e-3);
    let kind = round(in.color.a * 10.0);
    let on = in.uv;
    let normal = pbr_input.N;
    let aslant = 1.0 - clamp(dot(normal, look), 0.0, 1.0);
    var color = pbr_input.material.base_color.rgb;
    let own = color;
    var glow = vec3(0.0);
    var rough = 0.85;
    // (The sky's light on glass, seen aslant.)
    let sheen = lights.ambient_color.rgb * view.exposure * (0.02 + 0.45 * pow(aslant, 5.0));

    if kind > 9.5 {
        // An office tower's glass: floors of 3.6 m, panes of 1.5 m, the
        // lights left on in runs of a few panes, now and then a whole floor.
        let cell = vec2(on.x / 1.5, on.y / 3.6);
        let floor_of = floor(cell.y);
        let run = floor(cell.x / 4.0 + 5.0 * hash2(vec2(floor_of, 3.0)));
        let whole = step(0.86, hash2(vec2(floor_of, floor(at.x * 0.01) + floor(at.z * 0.01))));
        let left_on = max(step(0.6, hash2(vec2(run, floor_of + 7.0))), whole);
        let near = told(vec2(cell.x / 4.0, cell.y));
        let lit = mix(0.44, left_on, near);
        let tone = mix(0.5, hash2(vec2(run + 9.0, floor_of)), near);
        let pane = between(cell.x, 0.06, 0.94) * between(cell.y, 0.3, 0.86);
        let dim = 0.55 + 0.45 * mix(0.5, hash2(floor(cell) + 21.0), told(cell));
        color = mix(own, vec3(0.02, 0.025, 0.035), pane);
        glow = mix(COOL, WARM, 0.75 * smoothstep(0.45, 0.8, tone)) * lit * pane * dim * 1.15
            + sheen * pane;
        rough = mix(0.6, 0.15, pane);
    } else if kind > 8.5 {
        // Flats: floors of 2.9 m, a window and a balcony each 3.3 m.
        let cell = vec2(on.x / 3.3, on.y / 2.9);
        let near = told(cell);
        let home = step(0.52, hash2(floor(cell) + 3.0));
        let lit = mix(0.48, home, near);
        let tone = mix(0.5, hash2(floor(cell) + 31.0), near);
        let window = between(cell.x, 0.16, 0.78) * between(cell.y, 0.42, 0.86);
        let sash = 1.0 - 0.6 * between(cell.x, 0.45, 0.49);
        let rail = between(cell.y, 0.0, 0.34);
        let gap = between(cell.y, 0.34, 0.4);
        color = own * (0.72 + 0.3 * rail) * (1.0 - 0.7 * gap);
        color = mix(color, vec3(0.03, 0.03, 0.04), window);
        glow = mix(WARM, COOL, 0.8 * step(0.68, tone)) * lit * window * sash * (0.7 + 0.7 * tone)
            // (And a little of it on the balcony before it.)
            + own * WARM * lit * rail * 0.12;
    } else if kind > 7.5 {
        // Concrete, streaked down by the rain.
        let stain = 0.5 * noise2(on * 0.25) + 0.5 * noise2(vec2(on.x * 1.3, on.y * 0.15));
        color *= 0.62 + 0.5 * stain;
    } else if kind > 6.5 {
        // A sign: its letters lit, on a panel that glows a little.
        let letter = textureSample(letters, letters_sampler, on).r;
        color = own * 0.08;
        glow = own * (0.3 + 2.4 * letter) + vec3(0.9) * letter;
    } else if kind > 5.5 {
        // Light.
        color = own;
        glow = own * 1.9 + 0.04;
    } else if kind > 4.5 {
        // A shop's window, 3.2 m high: lit from inside, its shelves full.
        let bay = on.x / 1.9;
        let near = told(vec2(bay, on.y));
        let frame = 1.0 - between(bay, 0.03, 0.97) * between(on.y / 3.2, 0.12, 0.93);
        let shelf = between(on.y / 0.55, 0.0, 0.1);
        // On its shelves, things of all colours and heights against a lit
        // wall: far off, what they come to.
        let slot = vec2(on.x / 0.27, on.y / 0.55);
        let which = floor(slot);
        let tall = 0.2 + 0.7 * hash2(which + 13.0);
        let there = step(fract(slot.y), tall) * step(0.12, fract(slot.x)) * told(slot);
        let thing = vec3(hash2(which), hash2(which + 41.0), hash2(which + 83.0));
        let goods = mix(vec3(mix(0.62, 1.0, told(slot))), 0.12 + 0.6 * thing * thing, there);
        let hue = hash2(vec2(floor(bay), 5.0));
        let inside = mix(vec3(1.0, 0.86, 0.62), vec3(0.85, 0.95, 1.0), step(0.5, hue) * near);
        color = mix(vec3(0.03), own * 0.3, frame);
        glow = inside * mix(own, vec3(1.0), 0.55) * goods * (1.0 - 0.6 * shelf) * (1.0 - frame) * 1.5;
        rough = 0.3;
    } else if kind > 3.5 {
        // A wooden house: dark slats, and paper windows lit from behind.
        let cell = vec2(on.x / 1.9, on.y / 2.8);
        let near = told(cell);
        let home = mix(0.6, step(0.36, hash2(floor(cell) + 17.0)), near);
        let window = between(cell.x, 0.14, 0.86) * between(cell.y, 0.34, 0.8);
        let paper = between(on.x / 0.34, 0.09, 1.0) * between(on.y / 0.34, 0.09, 1.0);
        let slats = between(on.x / 0.16, 0.0, 0.4);
        color = own * (0.55 + 0.6 * slats);
        color = mix(color, vec3(0.1, 0.07, 0.05), window);
        glow = vec3(1.0, 0.66, 0.34) * home * window * paper * 1.3;
    } else if kind > 2.5 {
        // Tiles, in rows down a roof.
        let rows = between(on.x / 0.3, 0.0, 0.3);
        let steps = between(on.y / 0.32, 0.0, 0.16);
        color = own * (1.1 - 0.45 * rows) * (1.0 - 0.35 * steps);
        rough = 0.5;
    } else if kind > 1.5 {
        // Paint, on steel or on the road.
        color *= 0.9 + 0.12 * noise2(on * 1.7);
        rough = 0.45;
    } else {
        // What lamps light up: brightest low down, where they are.
        let grain = 0.94 + 0.1 * noise2(on * 1.7);
        color *= grain;
        glow = own * grain * (0.3 + 0.5 * exp(-max(on.y, 0.0) / 5.0));
        rough = 0.5;
    }
    pbr_input.material.perceptual_roughness = rough;
    pbr_input.material.base_color = vec4(max(color, vec3(0.0)), 1.0);
    var lit = apply_pbr_lighting(pbr_input);
    lit = vec4(lit.rgb + glow, lit.a);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
