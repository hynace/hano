import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> rim: vec4<f32>;

// 몸 가장자리를 밝힌다. 텍스처 오른쪽 3분의 1은 얼굴이라 약하게 한다
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let f = 0.05 + pow(1.0 - clamp(dot(pbr.V, pbr.N), 0.0, 1.0), 2.2);
    let k = select(1.0, 0.3, in.uv.x > 0.6667);
    pbr.material.emissive = vec4(pbr.material.emissive.rgb + rim.rgb * f * k, pbr.material.emissive.a);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
