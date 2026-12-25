// What Selva del Jaguar's city and its forest are made of, and Ghost
// Island's woods (see src/game/jungle/kit.rs): the standard material in the colour of each
// vertex, and over it, on coordinates in metres, what its colour's alpha says
// it is: limestone in courses, moss on it; the same, carved with glyphs;
// painted stucco; thatch; a palm's fronds; broad leaves; the crown of a
// tree, or a spray of leaves out of it, or of needles, of maple leaves or of
// bamboo's; a cane of bamboo; bark; rock; trodden earth; or wood.

#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{lights, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}
#ifdef VISIBILITY_RANGE_DITHER
#import bevy_pbr::pbr_functions::visibility_range_dither
#endif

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

// A leaf's colour: lighter and yellower where the light comes through it.
fn through(color: vec3<f32>, normal: vec3<f32>, look: vec3<f32>, aslant: f32) -> vec3<f32> {
    return color * mix(vec3(1.0), vec3(1.35, 1.25, 0.7), 0.5 * aslant);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
#ifdef VISIBILITY_RANGE_DITHER
    visibility_range_dither(in.position, in.visibility_range_dither);
#endif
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

    if kind > 14.5 {
        // A spray of long narrow leaves, as bamboo's: ten of them hanging
        // round a twig.
        let which = floor((on.x + 2.0) / 4.0);
        let card = vec2(on.x - 4.0 * which, on.y);
        var leaf = 9.0;
        var shade = 0.5;
        for (var k = 0; k < 10; k++) {
            let sign = hash2(vec2(which + 40.0, f32(k)));
            let turn = 0.63 * f32(k) + 0.9 * sign;
            let way = vec2(cos(turn), sin(turn));
            let from_it = card - way * (0.42 + 0.14 * fract(sign * 7.0));
            let along = dot(from_it, way) / 0.44;
            let across = dot(from_it, vec2(-way.y, way.x)) / mix(0.13, 0.085, near);
            let edge = abs(across) + along * along;
            if edge < leaf {
                leaf = edge;
                shade = fract(sign * 13.0);
            }
        }
        if leaf > 1.0 {
            discard;
        }
        color *= 0.65 + 0.7 * shade;
        color = through(color, normal, look, aslant);
        rough = 0.5;
    } else if kind > 13.5 {
        // Rock in the open: cracks and beds in it, lichen on it, and moss
        // where it lies level.
        let beds = noise3(at * vec3(0.5, 1.9, 0.5));
        let rough_of = noise3(at * 3.3);
        let crack = 1.0 - smoothstep(0.0, 0.05, abs(noise3(at * 0.9 + 17.0) - 0.5));
        color *= 0.5 + 0.55 * beds + 0.35 * rough_of;
        color = mix(color, vec3(0.5, 0.5, 0.42), 0.4 * smoothstep(0.62, 0.78, noise3(at * 1.7 + 5.0)));
        color *= 1.0 - 0.5 * crack;
        let moss = smoothstep(0.55, 0.85, normal.y + 0.7 * (noise3(at * 1.2) - 0.5));
        color = mix(color, mix(vec3(0.09, 0.13, 0.03), vec3(0.2, 0.22, 0.06), rough_of), 0.85 * moss);
        height = 0.25 * beds + 0.1 * rough_of - 0.08 * crack;
    } else if kind > 12.5 {
        // A cane of bamboo: a ring at each joint, pale under it.
        let joint = fract(on.y / 0.42);
        color *= 0.8 + 0.3 * noise2(vec2(on.x * 9.0, on.y * 0.4));
        color = mix(color, vec3(0.62, 0.62, 0.47), 0.7 * smoothstep(0.86, 0.95, joint));
        color *= 1.0 - 0.55 * line(on.y / 0.42, 0.07);
        rough = 0.45;
    } else if kind > 11.5 {
        // A spray of maple leaves: stars of five points.
        let which = floor((on.x + 2.0) / 4.0);
        let card = vec2(on.x - 4.0 * which, on.y);
        var inside = false;
        var shade = 0.5;
        for (var k = 0; k < 9; k++) {
            let sign = hash2(vec2(which + 80.0, f32(k)));
            let turn = 0.7 * f32(k) + 1.2 * sign;
            let from_it = card - vec2(cos(turn), sin(turn)) * (0.2 + 0.5 * fract(sign * 7.0));
            let round = atan2(from_it.y, from_it.x) + 6.28 * sign;
            let point = abs(cos(2.5 * round));
            if length(from_it) < 0.3 * mix(0.75, 0.36 + 0.64 * point * point, near) {
                inside = true;
                shade = fract(sign * 13.0);
            }
        }
        if !inside {
            discard;
        }
        // (No two leaves have turned as far.)
        color *= mix(vec3(0.72, 0.6, 0.6), vec3(1.3, 1.45, 1.1), shade);
        color = through(color, normal, look, aslant);
        rough = 0.6;
    } else if kind > 10.5 {
        // A tuft of a pine's needles, or a cedar's.
        let which = floor((on.x + 2.0) / 4.0);
        let card = vec2(on.x - 4.0 * which, on.y);
        let out = length(card);
        let turn = atan2(card.y, card.x) / 6.2832 * 30.0 + 0.37 * which;
        let needle = floor(turn);
        let sign = hash2(vec2(needle, which));
        let wide = mix(0.5, 0.3 * (1.0 - 0.6 * out), near);
        if out > 0.55 + 0.45 * sign || (abs(fract(turn) - 0.5) > wide && out > 0.12) {
            discard;
        }
        color *= 0.6 + 0.6 * out + 0.4 * sign;
        color = through(color, normal, look, aslant);
        rough = 0.6;
    } else if kind > 8.5 && kind < 9.5 {
        // A spray of leaves: nine of them round a twig, cut out one by one.
        let which = floor((on.x + 2.0) / 4.0);
        let card = vec2(on.x - 4.0 * which, on.y);
        var leaf = 9.0;
        var shade = 0.5;
        for (var k = 0; k < 9; k++) {
            let sign = hash2(vec2(which, f32(k)));
            let turn = 0.7 * f32(k) + 1.3 * sign;
            let way = vec2(cos(turn), sin(turn));
            let far = 0.3 + 0.3 * fract(sign * 7.0);
            let from_it = card - way * far;
            // Pointed at both ends.
            let along = dot(from_it, way) / 0.36;
            let across = dot(from_it, vec2(-way.y, way.x)) / 0.15;
            let edge = abs(across) + along * along;
            if edge < leaf {
                leaf = edge;
                shade = fract(sign * 13.0) - 0.35 * (1.0 - smoothstep(0.0, 0.16, abs(across)));
            }
        }
        if leaf > 1.0 {
            discard;
        }
        color *= 0.72 + 0.75 * shade + 0.25 * length(card);
        color = through(color, normal, look, aslant);
        rough = 0.5;
    } else if kind > 6.5 {
        // Limestone: courses of blocks, no two of one shade; rain's black
        // stains down it, and moss where it lies level or keeps damp.
        let carved = kind > 7.5 && kind < 8.5;
        let painted = kind > 6.5 && kind < 7.5;
        let piece = laid(on, vec2(1.05, 0.52));
        let tone = hash2(piece.xy + 5.0);
        let joint = max(line(piece.z, 0.04), line(on.y / 0.52, 0.07));
        let grain = noise2(on * 7.0);
        let broad = noise3(at * 0.23);
        let run = noise2(vec2(on.x * 0.9, on.y * 0.11 + 3.0));
        if carved {
            // Glyphs, square after square: a frame, and in it rings, bars and
            // dots, as each one's number says.
            let cell = floor(on / 0.62);
            let in_it = fract(on / 0.62) * 2.0 - 1.0;
            let sign = hash2(cell + 19.0);
            let frame = smoothstep(0.78, 0.86, max(abs(in_it.x), abs(in_it.y)));
            let middle = in_it - vec2(sin(sign * 40.0), cos(sign * 40.0)) * 0.18;
            let ring = 1.0 - smoothstep(0.05, 0.12, abs(length(middle) - 0.2 - 0.25 * fract(sign * 7.0)));
            let bars = step(0.45, fract(in_it.y * (1.5 + floor(sign * 3.0)) + sign * 9.0)) * step(0.5, fract(sign * 13.0));
            let cut = clamp(max(frame, max(ring, 0.8 * bars)), 0.0, 1.0);
            color *= 0.62 + 0.38 * mix(0.55, cut, near) + 0.16 * (grain - 0.5) * near;
            height = 0.06 * cut * near + 0.01 * grain;
        } else if painted {
            // Stucco, its paint worn to the plaster and here and there to
            // the stone.
            let worn = smoothstep(0.5, 0.66, broad * 0.6 + 0.4 * noise2(on * 1.7));
            color *= 0.82 + 0.3 * noise2(on * 0.6);
            color = mix(color, vec3(0.5, 0.45, 0.36) * (0.7 + 0.4 * tone), worn);
            height = -0.02 * worn + 0.008 * grain;
        } else {
            color *= 0.66 + 0.4 * tone + 0.24 * (grain - 0.5) * near;
            color = mix(color, color * vec3(1.08, 1.0, 0.86), hash2(piece.xy + 29.0));
            color = mix(color, vec3(0.16, 0.155, 0.12), 0.5 * joint);
            height = -0.04 * joint + 0.02 * grain;
        }
        color *= 1.0 - 0.45 * smoothstep(0.52, 0.8, run) * (1.0 - normal.y);
        let damp = broad + 0.5 * (noise3(at * 1.4) - 0.5) + 0.24 * clamp(normal.y, 0.0, 1.0);
        let moss = smoothstep(0.58, 0.86, damp);
        let green = mix(vec3(0.07, 0.12, 0.03), vec3(0.16, 0.2, 0.05), noise3(at * 2.3));
        color = mix(color, green, 0.88 * moss);
        height += 0.05 * moss * noise3(at * 5.0);
    } else if kind > 5.5 {
        // Thatch: straw laid down the slope, in layers, frayed at their ends.
        let straw = noise2(vec2(on.x * 26.0, on.y * 1.6));
        let layer = fract(on.y / 0.55 + 0.12 * noise2(vec2(on.x * 3.0, 1.0)));
        color *= 0.55 + 0.6 * straw * near + 0.3 * (1.0 - near) + 0.22 * layer;
        color = mix(color, color * vec3(0.72, 0.85, 0.55), smoothstep(0.5, 0.75, noise3(at * 0.6)));
        height = 0.05 * layer + 0.03 * straw;
    } else if kind > 4.5 {
        // A frond: leaflets either side of its rib, cut apart towards their
        // tips. `on`: metres along it, and across it from -1 to 1.
        let out = abs(on.y);
        let comb = abs(fract(on.x * 6.5 + 0.9 * out) - 0.5) * 2.0;
        let open = smoothstep(0.12, 0.9, out) * 0.85;
        // (Far off, no comb: it would shimmer.)
        if out > 0.06 && comb < open * near && near > 0.05 {
            discard;
        }
        let rib = 1.0 - smoothstep(0.03, 0.09, out);
        color *= 0.7 + 0.4 * comb * near + 0.2 * (1.0 - near) + 0.25 * out;
        color = mix(color, vec3(0.36, 0.38, 0.14), 0.7 * rib);
        color = through(color, normal, look, aslant);
        rough = 0.55;
    } else if kind > 3.5 {
        // A broad leaf: its rib, the veins out of it, and a shine on it.
        let out = abs(on.y);
        let vein = line(on.x * 3.0 - 1.3 * out, 0.08) * near;
        let rib = 1.0 - smoothstep(0.03, 0.08, out);
        color *= 0.84 + 0.22 * noise2(on * vec2(2.0, 3.0));
        color = mix(color, color * 1.7, max(0.35 * vein, 0.7 * rib));
        height = -0.01 * vein;
        color = through(color, normal, look, aslant);
        rough = 0.42;
    } else if kind > 2.5 {
        // The crown of a tree: clusters of leaves in the light, dark between
        // them, ragged where its edge is seen against what is behind.
        let clump = noise3(at * 0.75);
        let leaves = noise3(at * 3.1);
        let fine = noise3(at * 8.0);
        let ragged = 0.5 * clump + 0.3 * leaves + 0.2 * mix(0.5, fine, near);
        if aslant > 0.5 && ragged < 0.2 + 0.44 * (aslant - 0.5) * 2.0 {
            discard;
        }
        let lit = smoothstep(0.25, 0.75, 0.45 * clump + 0.35 * leaves + 0.2 * mix(0.5, fine, near));
        color *= 0.46 + 1.05 * lit;
        color = mix(color, color * vec3(1.3, 1.12, 0.6), 0.5 * smoothstep(0.55, 0.8, noise3(at * 0.21 + 9.0)));
        height = 0.35 * leaves + 0.5 * clump + 0.06 * fine;
        rough = 0.75;
    } else if kind > 1.5 {
        // Bark: furrows up it, lichen in pale rounds, moss on it.
        let furrow = noise2(vec2(on.x * 5.0, on.y * 0.8));
        let lichen = smoothstep(0.6, 0.85, noise3(at * 2.7));
        color *= 0.62 + 0.6 * furrow;
        color = mix(color, vec3(0.42, 0.46, 0.36), 0.35 * lichen);
        color = mix(color, vec3(0.1, 0.16, 0.05), 0.75 * smoothstep(0.52, 0.72, noise3(at * 0.45 + 4.0)));
        height = 0.06 * furrow;
    } else if kind > 0.5 {
        // Earth the bikes have ridden: ruts along it.
        let rut = noise2(vec2(on.x * 2.6, on.y * 0.12));
        let clod = noise2(on * 3.7);
        color *= 0.68 + 0.36 * rut + 0.26 * clod;
        height = 0.07 * rut + 0.03 * clod;
    } else {
        // Wood, or paint, or a stone polished.
        let grain = noise2(vec2(on.x * 14.0, on.y * 1.5));
        color *= 0.8 + 0.35 * grain;
        height = 0.008 * grain;
        rough = 0.6;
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
