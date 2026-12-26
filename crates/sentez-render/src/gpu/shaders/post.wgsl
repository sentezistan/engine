@group(0) @binding(1) var hdr: texture_2d<f32>;
@group(0) @binding(2) var hdr_samp: sampler;

@group(0) @binding(3) var occlusion_tex: texture_2d<f32>;

struct PostOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_post(@builtin(vertex_index) i: u32) -> PostOut {
    let x = f32((i << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(i & 2u) * 2.0 - 1.0;
    var o: PostOut;
    o.pos = vec4<f32>(x, y, 0.0, 1.0);
    o.uv = vec2<f32>(x * 0.5 + 0.5, 0.5 - y * 0.5);
    return o;
}

// Khronos PBR Neutral: keeps base colours intact and rolls highlights off.
fn tonemap(color: vec3<f32>) -> vec3<f32> {
    let start = g.tone.x;
    let desat = g.tone.y;
    let x = min(color.r, min(color.g, color.b));
    let offset = select(0.04, x - 6.25 * x * x, x < 0.08);
    var c = color - vec3<f32>(offset);
    let peak = max(c.r, max(c.g, c.b));
    if peak < start {
        return c;
    }
    let d = 1.0 - start;
    let new_peak = 1.0 - d * d / (peak + d - start);
    c = c * (new_peak / peak);
    let k = 1.0 - 1.0 / (desat * (peak - new_peak) + 1.0);
    return mix(c, vec3<f32>(new_peak), k);
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

// Depth-aware 4x4 average of the occlusion pass.
fn occlusion(p: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(occlusion_tex));
    let center = textureLoad(occlusion_tex, p, 0).g;
    var sum = 0.0;
    var total = 0.0;
    for (var y = -2; y < 2; y++) {
        for (var x = -2; x < 2; x++) {
            let q = clamp(p + vec2<i32>(x, y), vec2<i32>(0), size - vec2<i32>(1));
            let s = textureLoad(occlusion_tex, q, 0);
            let weight = exp(-abs(s.g - center) / max(center * g.ao2.z, 1e-3)) + 1e-4;
            sum += s.r * weight;
            total += weight;
        }
    }
    return sum / total;
}

@fragment
fn fs_post(in: PostOut) -> @location(0) vec4<f32> {
    var color = textureSampleLevel(hdr, hdr_samp, in.uv, 0.0).rgb;
    if g.ao.x > 0.5 {
        let lum = dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
        let keep = smoothstep(g.ao2.w * 0.6, g.ao2.w, lum);
        color *= mix(occlusion(vec2<i32>(in.pos.xy)), 1.0, keep);
    }
    if g.post.w > 0.5 {
        var glow = vec3<f32>(0.0);
        let radius = g.post.z;
        for (var i = 0; i < 24; i++) {
            let fi = f32(i) + 0.5;
            let r = sqrt(fi / 24.0) * radius;
            let ang = fi * 2.399963;
            let o = vec2<f32>(cos(ang), sin(ang)) * r * g.viewport.zw;
            let s = textureSampleLevel(hdr, hdr_samp, in.uv + o, 0.0).rgb;
            glow += max(s - vec3<f32>(g.grade.x), vec3<f32>(0.0));
        }
        color += glow / 24.0 * g.post.y;
    }
    let mapped = tonemap(max(color * g.post.x, vec3<f32>(0.0)));
    // Grade in display space: contrast pivots on mid grey, then saturation around luma.
    var display = to_srgb(clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0)));
    display = (display - vec3<f32>(0.5)) * g.grade.z + vec3<f32>(0.5);
    let grey = dot(display, vec3<f32>(0.2126, 0.7152, 0.0722));
    display = mix(vec3<f32>(grey), display, g.grade.y);
    // Interleaved gradient noise, fixed to the pixel grid.
    let noise = fract(52.9829189 * fract(dot(in.pos.xy, vec2<f32>(0.06711056, 0.00583715))));
    display += vec3<f32>((noise - 0.5) * g.grade.w / 255.0);
    return vec4<f32>(clamp(display, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
