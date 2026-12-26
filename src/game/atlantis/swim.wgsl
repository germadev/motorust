// What moves with the water, and what swims in it (see
// src/game/atlantis/looks.rs): the standard material, each vertex swung to
// and fro as far as its second coordinate says (m) and as far behind the
// rest as its first does (rad), one way for all of a mesh.

#import bevy_pbr::{
    forward_io::{Vertex, VertexOutput},
    mesh_functions,
    mesh_view_bindings::globals,
    view_transformations::position_world_to_clip,
}

// xyz: which way they swing, in the mesh's own frame; w: how fast (rad/s).
@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> swing: vec4<f32>;

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);

    let turn = globals.time * swing.w - vertex.uv.x;
    let moved = vertex.position
        + swing.xyz * vertex.uv.y * (sin(turn) + 0.25 * sin(2.3 * turn + 1.0));
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(moved, 1.0));
    out.position = position_world_to_clip(out.world_position.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex.instance_index);
    out.uv = vertex.uv;
#ifdef VERTEX_COLORS
    out.color = vertex.color;
#endif
#ifdef VERTEX_OUTPUT_INSTANCE_INDEX
    out.instance_index = vertex.instance_index;
#endif
#ifdef VISIBILITY_RANGE_DITHER
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex.instance_index, world_from_local[3]);
#endif
    return out;
}
