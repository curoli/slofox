// Blend two gaze illustrations in premultiplied space, then return straight
// alpha to the StandardMaterial pipeline. A fully opaque overlap remains
// opaque; transparent silhouettes fade smoothly without exposing the studio.
#import bevy_pbr::{forward_io::{VertexOutput, FragmentOutput}, pbr_fragment::pbr_input_from_standard_material, pbr_functions::main_pass_post_lighting_processing}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> params: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var from_image: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var from_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var to_image: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var to_sampler: sampler;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let a = textureSample(from_image, from_sampler, in.uv);
    let b = textureSample(to_image, to_sampler, in.uv_b);
    let blend = clamp(params.x, 0.0, 1.0);
    // High-contrast features that differ after geometric registration should
    // not produce an equal-strength double exposure. Preserve the frontal
    // drawing's detail where the textures disagree; both endpoints still
    // reproduce their own original unmodified pixels. For the silhouette,
    // suppress unmatched translucent slivers at intermediate angles.
    let conflict = smoothstep(0.06, 0.22, length(a.rgb - b.rgb) / sqrt(3.0));
    let favored = select(1.0 - pow(1.0 - blend, 5.0), pow(blend, 5.0), params.w > 0.5);
    let interior = min(a.a, b.a);
    let color_blend = mix(blend, favored, params.z * conflict * interior);
    let mixed = mix(vec4(a.rgb * a.a, a.a), vec4(b.rgb * b.a, b.a), color_blend);
    let alpha = mix(mixed.a, min(a.a, b.a), params.z * 0.95 * 4.0 * blend * (1.0 - blend));
    let opacity = clamp(params.y, 0.0, 1.0) * in.color.a;
    let color = vec4(mixed.rgb / max(mixed.a, 0.00001), alpha * opacity);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = color;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
