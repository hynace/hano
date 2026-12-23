import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var t_green: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var samp: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var t_dry: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var t_sand: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var t_dirt: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var t_norm: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var<uniform> tint: vec4<f32>;

// 크기가 다른 두 겹을 섞어서 반복 무늬가 눈에 띄지 않게 한다
fn layer(t: texture_2d<f32>, u: vec2<f32>) -> vec3<f32> {
    return mix(textureSample(t, samp, u).rgb, textureSample(t, samp, u.yx * 0.19 + 0.37).rgb, 0.42);
}

// vertex color 네 칸에 풀, 마른 풀, 모래, 흙의 비율이 들어 있다
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    let p = in.world_position.xz;
    let u = p * 0.3;
    let s = in.color;
    let n = pow(textureSample(t_dirt, samp, p * 0.021).r, 0.4545);
    var k = mix(layer(t_green, u) * vec3(0.62, 0.74, 0.42), layer(t_dry, u) * vec3(0.56, 0.56, 0.36), smoothstep(0.35, 0.75, s.y + (n - 0.5) * 0.9));
    k = mix(k, layer(t_dirt, u * 0.8) * vec3(0.66, 0.62, 0.6), smoothstep(0.3, 0.7, s.w + (n - 0.5) * 0.5));
    k = mix(k, layer(t_sand, u * 0.7) * 1.05, smoothstep(0.3, 0.7, s.z + (n - 0.5) * 0.4));
    k *= 0.78 + 0.5 * pow(textureSample(t_sand, samp, p * 0.008).r, 0.4545);
    pbr.material.base_color = vec4(k * tint.rgb, 1.0);
    let tn = textureSample(t_norm, samp, u).xyz * 2.0 - 1.0;
    pbr.N = normalize(pbr.N + vec3(tn.x, 0.0, -tn.y) * 0.55);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    return out;
}
