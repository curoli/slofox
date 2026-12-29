// Blend two gaze illustrations in premultiplied space, then return straight
// alpha to the StandardMaterial pipeline. A fully opaque overlap remains
// opaque; transparent silhouettes fade smoothly without exposing the studio.
#import bevy_pbr::{forward_io::{VertexOutput, FragmentOutput}, pbr_fragment::pbr_input_from_standard_material, pbr_functions::main_pass_post_lighting_processing}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> params: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var from_image: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var from_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var to_image: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var to_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(105) var<uniform> layer: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(106) var mask_from: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(107) var mask_to: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(108) var front_image: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(109) var front_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(110) var front_mask: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(111) var clean_from: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(112) var clean_to: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(113) var<uniform> clean_from_rect: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(114) var<uniform> clean_to_rect: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(115) var lips_from: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(116) var lips_to: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(117) var<uniform> lips_from_u: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(118) var<uniform> lips_from_v: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(119) var<uniform> lips_to_u: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(120) var<uniform> lips_to_v: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(121) var<uniform> lips_from_seam: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(122) var<uniform> lips_to_seam: vec4<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(123) var<uniform> lip_opening: vec4<f32>;

// Keep every pixel above the upper-lip edge at exactly the same UV during
// jaw motion; inverse-scale only the lower mouth around this curved seam.
fn lower_mouth_uv(uv: vec2<f32>, seam: vec4<f32>, curve: f32, scale: f32, depth: f32) -> vec2<f32> {
    let t = clamp((uv.x-seam.x) / max(seam.z-seam.x,0.00001),0.0,1.0);
    let arc = 4.0*t*(1.0-t);
    let edge = mix(seam.y,seam.w,t) + curve*arc;
    let dy = uv.y-edge;
    // Stretch the oral cavity only. Below its lower edge, translate the
    // lower lip without scaling its thickness; at the corners depth is zero.
    let gap = depth*arc;
    let target_gap = gap*scale;
    let source_y = edge + min(dy,0.0)
        + clamp(dy,0.0,target_gap)/scale + max(dy-target_gap,0.0);
    return vec2(uv.x,source_y);
}

// Semantic masks use RGB bit labels, not alpha. Sample them without
// filtering so adjacent layers are mutually exclusive even on seams.
fn label(tex: texture_2d<f32>, uv: vec2<f32>) -> u32 {
    let size = textureDimensions(tex);
    let pos = min(vec2<u32>(clamp(uv,vec2(0.0),vec2(1.0))*vec2<f32>(size)), size - vec2<u32>(1u));
    let c = textureLoad(tex,vec2<i32>(pos),0).rgb;
    return select(0u,1u,c.r > 0.5) + select(0u,2u,c.g > 0.5) + select(0u,4u,c.b > 0.5);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var a = textureSample(from_image, from_sampler, in.uv);
    var b = textureSample(to_image, to_sampler, in.uv_b);
    // Composite the speaking lips into each source face BEFORE the gaze
    // blend. A separate displaced mesh cannot leave an unattached corner.
    // Fade once between the complete closed and open expressions, not once
    // for the neutral skin and again for the moving mouth.
    if layer.x == 3.0 && layer.y > 0.0 {
        let ua = (in.uv - clean_from_rect.xy) / clean_from_rect.zw;
        let ub = (in.uv_b - clean_to_rect.xy) / clean_to_rect.zw;
        let ca = textureSample(clean_from, from_sampler, clamp(ua,vec2(0.0),vec2(1.0)));
        let cb = textureSample(clean_to, to_sampler, clamp(ub,vec2(0.0),vec2(1.0)));
        let ma = select(0.0, ca.a, all(ua >= vec2(0.0)) && all(ua <= vec2(1.0)));
        let mb = select(0.0, cb.a, all(ub >= vec2(0.0)) && all(ub <= vec2(1.0)));
        let la = lower_mouth_uv(vec2(dot(lips_from_u.xyz,vec3(in.uv,1.0)),dot(lips_from_v.xyz,vec3(in.uv,1.0))),
            lips_from_seam,lip_opening.x,lip_opening.z,lip_opening.w);
        let lb = lower_mouth_uv(vec2(dot(lips_to_u.xyz,vec3(in.uv_b,1.0)),dot(lips_to_v.xyz,vec3(in.uv_b,1.0))),
            lips_to_seam,lip_opening.y,lip_opening.z,lip_opening.w);
        let sa = textureSample(lips_from,from_sampler,clamp(la,vec2(0.0),vec2(1.0)));
        let sb = textureSample(lips_to,to_sampler,clamp(lb,vec2(0.0),vec2(1.0)));
        let aa = select(0.0,sa.a,all(la>=vec2(0.0)) && all(la<=vec2(1.0)));
        let ab = select(0.0,sb.a,all(lb>=vec2(0.0)) && all(lb<=vec2(1.0)));
        let talking_a = mix(mix(a.rgb,ca.rgb,ma),sa.rgb,aa);
        let talking_b = mix(mix(b.rgb,cb.rgb,mb),sb.rgb,ab);
        a = vec4(mix(a.rgb,talking_a,layer.y),a.a);
        b = vec4(mix(b.rgb,talking_b,layer.y),b.a);
    }
    let blend = clamp(params.x, 0.0, 1.0);
    let separate_oli_head = layer.z > 0.5 && layer.w > 0.5 && layer.x > 0.5;
    // Dedicated head images contain no shirt or neck. Assign the side
    // hair to the rear layer so it cannot cover the articulated neck;
    // the front face and rear hair use complementary masks.
    var separated_alpha = 0.0;
    if separate_oli_head && layer.w > 2.5 {
        // Independent, premultiplied face/hair PNGs. Rear hair was
        // extended *behind* the face, so no complementary label cut
        // is necessary and neither image contains an old neck.
        if layer.x != 1.0 && layer.x != 3.0 { discard; }
        separated_alpha = mix(a.a,b.a,blend);
        // Reconstruct a single lower contour where both central jaw
        // guides exist. This does not touch the rear layer or the lips.
        if layer.x == 3.0 && (layer.w == 4.0 || layer.w == 5.0) && blend > 0.0001 && blend < 0.9999 {
            // The input textures contain the signed distance to their ACTUAL
            // authored face alpha in a common normalized coordinate system.
            // Blending signed distances creates one moving contour instead of
            // two semitransparent face outlines. Exact gaze keys and interior
            // color are untouched. Restrict it to the cheek / lower jaw.
            let da = (textureSample(mask_from,from_sampler,in.uv).a - 0.5) * 0.064;
            let db = (textureSample(mask_to,to_sampler,in.uv_b).a - 0.5) * 0.064;
            let distance = mix(da, db, blend);
            let edge_width = max(fwidth(distance), 0.0012);
            let contour = smoothstep(-edge_width, edge_width, distance);
            let lower_face = smoothstep(0.255, 0.28, min(in.uv.y,in.uv_b.y))
                * (1.0-smoothstep(0.415,0.435,max(in.uv.y,in.uv_b.y)));
            let contour_weight = smoothstep(0.0,0.12,4.0*blend*(1.0-blend)) * lower_face;
            if max(a.a,b.a) > 0.001 && min(a.a,b.a) < 0.998 {
                separated_alpha = mix(separated_alpha, min(contour,max(a.a,b.a)), contour_weight);
            }
        } else if layer.x == 3.0 && layer.w != 4.0 && layer.w != 5.0 {
            let ma=textureSample(mask_from,from_sampler,in.uv);
            let mb=textureSample(mask_to,to_sampler,in.uv_b);
            if ma.b>0.30 && mb.b>0.30 && blend>0.0001 && blend<0.9999 {
                let da=in.uv.y-ma.b;
                let db=in.uv_b.y-mb.b;
                let d=mix(da,db,blend);
                let near=1.0-smoothstep(0.010,0.026,max(abs(da),abs(db)));
                let edge_weight=near*smoothstep(0.0,0.25,4.0*blend*(1.0-blend));
                let jaw=1.0-smoothstep(-0.0025,0.0025,d);
                separated_alpha=mix(separated_alpha,min(jaw,max(a.a,b.a)),edge_weight);
            }
        }
    } else if separate_oli_head {
        if layer.x != 1.0 && layer.x != 3.0 { discard; }
        // Interpolate coverage of each source independently. Selecting the
        // label of one source for both samples cuts a hard step across the
        // face/hair edge, especially on the chin and below the ear.
        let ma = textureSample(mask_from,from_sampler,in.uv);
        let mb = textureSample(mask_to,to_sampler,in.uv_b);
        let fa = ma.g;
        let fb = mb.g;
        var total = mix(a.a,b.a,blend);
        var face = mix(a.a*fa,b.a*fb,blend);
        // Only the two authored central jaw guides contain blue data.
        // Interpolate signed distances to that contour, not two alphas.
        // The narrow correction is confined to the actual mandibular edge.
        if ma.b > 0.30 && mb.b > 0.30 && blend > 0.0001 && blend < 0.9999 {
            let da = in.uv.y-ma.b;
            let db = in.uv_b.y-mb.b;
            let d = mix(da,db,blend);
            let near = 1.0-smoothstep(0.010,0.026,max(abs(da),abs(db)));
            let edge_weight = near * smoothstep(0.0,0.25,4.0*blend*(1.0-blend));
            let jaw = 1.0-smoothstep(-0.0025,0.0025,d);
            let supported = min(jaw,max(a.a*fa,b.a*fb));
            face = mix(face,supported,edge_weight);
            let hair = mix(a.a*(1.0-fa),b.a*(1.0-fb),blend);
            total = mix(total,face+hair*(1.0-face),edge_weight);
        }
        // Reconstruct source-over coverage: face + rear * (1-face)
        // must equal the original head coverage. Two complementary
        // translucent alphas alone create a visible transparent seam.
        let rear = clamp((total-face)/max(1.0-face,0.00001),0.0,1.0);
        separated_alpha = select(rear,face,layer.x==3.0);
        a.a *= select(1.0-fa,fa,layer.x==3.0);
        b.a *= select(1.0-fb,fb,layer.x==3.0);
    }
    if layer.x > 0.5 && !separate_oli_head {
        // Every layer sees the same partition at a given interpolated gaze;
        // it cannot draw a second copy of the other layer's pixels.
        let gaze_id = select(label(mask_from,in.uv),label(mask_to,in.uv_b),blend >= 0.5);
        let id = select(label(front_mask,in.color.rg),gaze_id,in.color.b >= 0.5);
        if id != u32(layer.x) { discard; }
    }
    // High-contrast features that differ after geometric registration should
    // not produce an equal-strength double exposure. Preserve the frontal
    // drawing's detail where the textures disagree; both endpoints still
    // reproduce their own original unmodified pixels. For the silhouette,
    // suppress unmatched translucent slivers at intermediate angles.
    let conflict = smoothstep(0.06, 0.22, length(a.rgb - b.rgb) / sqrt(3.0));
    let favored = select(1.0 - pow(1.0 - blend, 5.0), pow(blend, 5.0), params.w > 0.5);
    let interior = min(a.a, b.a);
    let color_blend = mix(blend, favored, params.z * conflict * interior);
    var mixed = mix(vec4(a.rgb * a.a, a.a), vec4(b.rgb * b.a, b.a), color_blend);
    var alpha = select(mix(mixed.a, min(a.a, b.a), params.z * 0.95 * 4.0 * blend * (1.0 - blend)), separated_alpha, separate_oli_head);
    if layer.x > 0.5 && !separate_oli_head {
        // Use the original frontal texture with its own registered UVs for
        // the anchored torso and arms. Blend through the neck into gaze art.
        let front = textureSample(front_image,front_sampler,in.color.rg);
        // The entire lip area of the face uses its current gaze art, not
        // a residual frontal closed mouth in the shoulder crossfade.
        let face_head = select(0.0,1.0-smoothstep(0.35,0.41,in.color.g),layer.x==3.0);
        let head = max(clamp(in.color.b,0.0,1.0),face_head);
        mixed = mix(vec4(front.rgb*front.a,front.a),mixed,head);
        alpha = mix(front.a,alpha,head);
    }
    // Jati continues to use the established layered seated rig. Oli's head
    // has its own alpha, so no procedural collar or skin blending is needed.
    let cutoff = vec2(0.39944,0.46325);
    let keep_head = select(1.0-layer.z*smoothstep(cutoff.x,cutoff.y,in.color.g), 1.0, separate_oli_head);
    let opacity = clamp(params.y, 0.0, 1.0) * in.color.a * keep_head;
    var rgb = mixed.rgb / max(mixed.a, 0.00001);
    if layer.z > 0.5 && (layer.w < 0.5 || layer.w == 4.0) && layer.x > 0.5 {
        // Grade the very same animated Jati face, matching the warmer
        // seated body. This touches neither transparency nor geometry.
        let srgb = pow(max(rgb, vec3(0.0)), vec3(1.0/2.2));
        let warm = smoothstep(0.045,0.115,srgb.r-srgb.g)
            * smoothstep(0.025,0.085,srgb.g-srgb.b)
            * smoothstep(0.43,0.56,srgb.g/max(srgb.r,0.001))
            * smoothstep(0.30,0.55,srgb.r);
        let factor = mix(vec3(1.0),vec3(0.77,0.84,0.86), warm);
        rgb = rgb * pow(factor, vec3(2.2));
    }
    let color = vec4(rgb, alpha * opacity);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = color;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
