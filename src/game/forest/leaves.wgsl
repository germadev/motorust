// The leaves that stand out of a forest's plants (see
// src/game/forest/looks.rs), cut out by the alpha of a texture painted as the
// game starts: a spray of leaves, of needles, of maple's or of bamboo's, a
// frond, or a broad blade, in the colour of each vertex.

#import bevy_pbr::{
    forward_io::{FragmentOutput, VertexOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}
#ifdef VISIBILITY_RANGE_DITHER
#import bevy_pbr::pbr_functions::visibility_range_dither
#endif

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var painted: texture_2d_array<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var painted_sampler: sampler;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let kind = i32(round(in.color.a * 10.0));
    // A spray's coordinates say which it is, four apart; a frond's are how
    // far along it (m), and from -1 to 1 across it.
    let card = vec2(in.uv.x - 4.0 * floor((in.uv.x + 2.0) / 4.0), in.uv.y);
    var on = 0.5 + 0.496 * card;
    var layer = 3;
    if kind < 6 {
        on = vec2(in.uv.x, 0.5 + 0.49 * in.uv.y);
        layer = select(7, 8, kind == 4);
    } else if kind == 11 {
        layer = 4;
    } else if kind == 12 {
        layer = 5;
    } else if kind == 15 {
        layer = 6;
    }
    let leaf = textureSample(painted, painted_sampler, on, layer);
    if leaf.a < 0.5 {
        discard;
    }
#ifdef VISIBILITY_RANGE_DITHER
    visibility_range_dither(in.position, in.visibility_range_dither);
#endif
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = vec4(in.color.rgb * leaf.rgb * 2.0, 1.0);
    pbr_input.material.perceptual_roughness = 0.65;
    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
