#import bevy_sprite::mesh2d_vertex_output::VertexOutput

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var base_color_texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var base_color_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var<uniform> offset: f32;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let aspect_ratio = 480.0 / 270.0; 
    
    let uv_x = (mesh.uv.x * aspect_ratio) + offset;
    let uv_y = mesh.uv.y;
    
    return textureSample(base_color_texture, base_color_sampler, vec2(uv_x, uv_y));
}