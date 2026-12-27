// What of a forest's plants has no gaps (see src/game/forest/looks.rs): the
// mass of a tree's leaves, bark, a cane of bamboo, the ribs of a cactus and bare
// stone, in the colour of each vertex, times the shade of a texture painted as the game starts. Nothing is
// cut out of it, so what is behind it is not drawn at all.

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
#ifdef VISIBILITY_RANGE_DITHER
    visibility_range_dither(in.position, in.visibility_range_dither);
#endif
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let kind = round(in.color.a * 10.0);
    // How big a tile of it is (m), and which it is (`Painted`).
    var on = in.uv / 2.6;
    var layer = 0;
    if kind > 16.5 {
        on = in.uv / 4.5;
        layer = 10;
    } else if kind > 15.5 {
        on = in.uv;
        layer = 9;
    } else if kind < 2.5 {
        on = in.uv / 1.2;
        layer = 1;
    } else if kind > 3.5 {
        on = vec2(in.uv.x * 4.0, in.uv.y / 0.42);
        layer = 2;
    }
    let shade = textureSample(painted, painted_sampler, on, layer).rgb * 2.0;
    // Dark under a mass of leaves, and in it; not under what is no leaves.
    var under = mix(0.6, 1.06, clamp(0.62 + 0.55 * pbr_input.N.y, 0.0, 1.0));
    under = select(under, 1.0, kind > 15.5);
    pbr_input.material.base_color = vec4(in.color.rgb * shade * under, 1.0);
    pbr_input.material.perceptual_roughness = 0.85;
    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
