// What the city of Tokio de Noche is built of (see src/game/tokyo/kit.rs):
// the standard material in the colour of each vertex, and over it, on
// coordinates in metres, what its colour's alpha says it is: an office's
// front of glass, its floors lit here and there; a block of flats', with its
// balconies; concrete; a shop's sign, its letters from the picture of them; a
// tube or a panel of light; a shop's window; a wooden house's front; tiles;
// paint; what lamps light up; blossom; moving pictures; corrugated steel; or
// panes with light behind them. What is lit shines by itself, whatever the
// light of the night.

#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{globals, lights, view},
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

// One of the pictures the great screens show, `which` of them, at `p` (m from
// its low corner) and `time`: colours that drift, with shapes going by.
fn picture(p: vec2<f32>, which: f32, time: f32) -> vec3<f32> {
    let seed = hash2(vec2(which, 5.0));
    let hue = 6.2832 * seed;
    let one = 0.5 + 0.5 * cos(hue + vec3(0.0, 2.1, 4.2));
    let two = 0.5 + 0.5 * cos(hue + 1.9 + vec3(0.0, 2.1, 4.2));
    let kind = floor(4.0 * hash2(vec2(which, 9.0)));
    let drift = noise2(p * 0.16 + vec2(0.12 * time, seed * 40.0));
    var color = mix(one * 0.75, two * 0.4, drift);
    if kind < 0.5 {
        // Rings out of a sun.
        let far = length(p - vec2(7.0, 5.0));
        color = mix(color, one + 0.25, 1.0 - smoothstep(2.4, 2.7, far));
        color += two * 0.5 * smoothstep(0.75, 1.0, sin(far * 1.5 - 0.8 * time)) * smoothstep(2.7, 4.0, far);
    } else if kind < 1.5 {
        // Bands going up it aslant.
        let band = fract((p.x + p.y) * 0.13 - 0.07 * time);
        color = mix(color, two + 0.2, smoothstep(0.0, 0.04, band) * (1.0 - smoothstep(0.3, 0.34, band)));
    } else if kind < 2.5 {
        // Hills under a sky, one behind another.
        color = mix(two * 0.8, one, clamp(p.y * 0.12, 0.0, 1.0));
        for (var k = 0; k < 3; k++) {
            let up = 5.2 - 1.6 * f32(k) + 1.8 * noise2(vec2(p.x * 0.35 + 0.1 * time * f32(k + 1), 7.0 * f32(k) + which));
            color = mix(color, one * (0.42 - 0.13 * f32(k)), 1.0 - smoothstep(up - 0.1, up + 0.1, p.y));
        }
    } else {
        // Bubbles, rising.
        for (var k = 0; k < 5; k++) {
            let own = hash2(vec2(f32(k), which));
            let up = fract(own + 0.035 * time * (0.6 + own)) * 22.0 - 3.0;
            let far = length(p - vec2(16.0 * fract(own * 17.0), up));
            let size = 0.9 + 1.6 * fract(own * 5.0);
            color = mix(color, mix(two, vec3(1.0), 0.3), 0.8 * (1.0 - smoothstep(size - 0.15, size, far)));
        }
    }
    return max(color, vec3(0.0));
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

    if kind > 14.5 {
        // Panes of frosted glass in their frames, lit from behind.
        let frame = 1.0 - between(on.x / 1.25, 0.06, 0.94) * between(on.y / 1.5, 0.05, 0.95);
        let cloud = 0.75 + 0.35 * noise2(on * 0.6);
        color = own * mix(0.5, 0.2, frame);
        glow = own * vec3(1.0, 0.93, 0.8) * cloud * mix(0.52, 0.05, frame);
        rough = 0.4;
    } else if kind > 13.5 {
        // Corrugated steel, rusted and streaked, lit a little from the ground.
        let near = told(vec2(on.x / 0.3, on.x / 0.3));
        let rib = mix(0.5, 0.5 + 0.5 * sin(on.x / 0.3 * 6.2832), near);
        let streak = noise2(vec2(on.x * 1.6, on.y * 0.22) + floor(at.xz * 0.08) * 7.0);
        let rust = smoothstep(0.62, 0.85, noise2(on * 0.9 + 11.0) * 0.6 + streak * 0.5);
        color *= (0.55 + 0.5 * rib) * (0.7 + 0.45 * streak);
        color = mix(color, vec3(0.2, 0.09, 0.045), 0.7 * rust);
        glow = color * 0.16;
        rough = 0.6;
    } else if kind > 12.5 {
        // Moving pictures, on a wall of lights 14 cm apart: a few of them,
        // each a while, one dissolving into the next. (Slow: nothing on it
        // flashes.)
        let which = floor(on.x / 64.0);
        let place = vec2(on.x - 64.0 * which, on.y);
        let dot_of = place / 0.14;
        let near = told(dot_of);
        let p = mix(place, (floor(dot_of) + 0.5) * 0.14, near);
        let clock = globals.time / 9.0 + 0.37 * which;
        let now = picture(p, floor(clock) + which, globals.time);
        let next = picture(p, floor(clock) + 1.0 + which, globals.time);
        let shown = mix(now, next, smoothstep(0.86, 1.0, fract(clock)));
        let bead = mix(0.72, 1.25 * (1.0 - smoothstep(0.25, 0.6, length(fract(dot_of) - 0.5))), near);
        color = vec3(0.01);
        glow = shown * bead * 1.25;
        rough = 0.35;
    } else if kind > 11.5 {
        // A spray of blossom, five petals to each, lit from the ground.
        let card_of = floor((on.x + 2.0) / 4.0);
        let card = vec2(on.x - 4.0 * card_of, on.y);
        let close = 1.0 - smoothstep(0.012, 0.05, fwidth(card.x));
        var inside = false;
        var shade = 0.5;
        for (var k = 0; k < 16; k++) {
            let sign = hash2(vec2(card_of + 30.0, f32(k)));
            let turn = 0.7 * f32(k) + 1.3 * sign;
            let from_it = card - vec2(cos(turn), sin(turn)) * (0.1 + 0.72 * fract(sign * 7.0));
            let point = abs(cos(2.5 * atan2(from_it.y, from_it.x) + 6.28 * sign));
            if length(from_it) < 0.17 * mix(0.9, 0.55 + 0.45 * point, close) {
                inside = true;
                shade = fract(sign * 13.0);
            }
        }
        if !inside {
            discard;
        }
        color = own * (0.85 + 0.3 * shade);
        glow = color * (0.2 + 0.5 * (0.5 - 0.5 * normal.y)) * (0.7 + 0.6 * shade);
    } else if kind > 10.5 {
        // The mass of it: clusters light and dark.
        let near = told(on * 9.0);
        let cluster = noise2(on * 2.6) * 0.5 + noise2(on * 6.0 + 5.0) * 0.3 + mix(0.1, 0.2 * noise2(on * 15.0), near);
        color = own * (0.12 + 1.15 * cluster * cluster + 0.2 * cluster);
        glow = color * (0.1 + 0.5 * (0.5 - 0.5 * normal.y));
    } else if kind > 9.5 {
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
        // Within: the rows of lights on the ceiling, what stands by the glass,
        // and a blind let down here and there.
        let close = told(vec2(cell.x * 2.0, on.y / 0.8));
        let high = fract(cell.y);
        let blind = 1.0 - 0.45 * hash2(floor(cell) + 57.0) * step(0.6, hash2(floor(cell) + 59.0));
        let blinded = 1.0 - 0.72 * step(blind, high);
        let ceiling = 0.7 + 0.75 * smoothstep(0.62, 0.84, high);
        let desk = 1.0 - 0.6 * step(high, 0.36 + 0.16 * hash2(vec2(floor(cell.x * 2.0), floor_of + 5.0)));
        let within = mix(0.86, blinded * ceiling * desk, close);
        glow = mix(COOL, WARM, 0.75 * smoothstep(0.45, 0.8, tone)) * lit * pane * dim * within * 1.2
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
        // Tiled walls, streaked under each window; curtains half across.
        let close = told(on / vec2(0.3, 0.3));
        let tiles = between(on.x / 0.3, 0.05, 1.0) * between(on.y / 0.1, 0.12, 1.0);
        let streak = noise2(vec2(on.x * 2.2, on.y * 0.12));
        let drawn = hash2(floor(cell) + 71.0);
        let curtain = mix(1.0, 0.5 + 0.12 * sin(on.x * 34.0), step(abs(fract(cell.x) - 0.47), 0.31) * step(0.31 * (1.0 - drawn), abs(fract(cell.x) - 0.47)));
        color = own * (0.72 + 0.3 * rail) * (1.0 - 0.7 * gap) * (0.72 + 0.4 * streak);
        color *= mix(0.9, 0.72 + 0.3 * tiles, close);
        color = mix(color, vec3(0.03, 0.03, 0.04), window);
        glow = mix(WARM, COOL, 0.8 * step(0.68, tone)) * lit * window * sash * mix(0.85, curtain, close) * (0.7 + 0.7 * tone)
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
