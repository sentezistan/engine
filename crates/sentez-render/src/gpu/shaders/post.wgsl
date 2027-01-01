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

// The AO target already contains linear camera distance. Reject foreground
// samples when blurring the background so silhouettes stay in focus.
fn defocus(center: vec3<f32>, uv: vec2<f32>, p: vec2<i32>) -> vec3<f32> {
    let depth = textureLoad(occlusion_tex, p, 0).g;
    let delta = depth - g.focus.x;
    let strength = select(g.focus.z, g.focus.w, delta > 0.0);
    let error = max(abs(delta) - g.focus.y, 0.0);
    let radius = g.post.w * strength * min(error / max(depth, 0.001), 1.0);
    if radius < 0.5 { return center; }

    let limit = vec2<i32>(textureDimensions(occlusion_tex)) - vec2<i32>(1);
    var sum = center;
    var weight = 1.0;
    for (var i = 0; i < 16; i++) {
        let t = (f32(i) + 0.5) / 16.0;
        let a = f32(i) * 2.399963;
        let offset = vec2<f32>(cos(a), sin(a)) * sqrt(t) * radius;
        let q = clamp(p + vec2<i32>(round(offset)), vec2<i32>(0), limit);
        let sample_depth = textureLoad(occlusion_tex, q, 0).g;
        let edge = smoothstep(0.85, 1.0, sample_depth / max(depth, 0.001));
        let w = edge * (1.0 - 0.5 * t);
        sum += textureSampleLevel(hdr, hdr_samp, uv + offset * g.viewport.zw, 0.0).rgb * w;
        weight += w;
    }
    return sum / weight;
}

// A soft threshold on the brightest channel preserves the hue of HDR emitters.
fn bloom(uv: vec2<f32>) -> vec3<f32> {
    let threshold = g.grade.x;
    let knee = max(0.25 * threshold, 1e-4);
    var glow = vec3<f32>(0.0);
    var weight = 0.0;
    for (var i = 0; i < 16; i++) {
        let t = (f32(i) + 0.5) / 16.0;
        let a = f32(i) * 2.399963;
        let offset = vec2<f32>(cos(a), sin(a)) * t * g.post.z * g.viewport.zw;
        let c = textureSampleLevel(hdr, hdr_samp, uv + offset, 0.0).rgb;
        let peak = max(c.r, max(c.g, c.b));
        let excess = peak - threshold;
        let soft = clamp(excess + knee, 0.0, 2.0 * knee);
        let gain = max(excess, soft * soft / (4.0 * knee)) / max(peak, 1e-4);
        let w = 1.0 - t * t;
        glow += c * (w * gain);
        weight += w;
    }
    return glow * (g.post.y / weight);
}

// Integrate only visible sky along a ray to the projected sun. AO stores camera distance.
fn sunlight_rays(uv: vec2<f32>) -> vec3<f32> {
    let size = vec2<i32>(textureDimensions(occlusion_tex));
    let delta = g.rays.xy - uv;
    let radius = 0.06 + 0.65 * g.rays.w;
    let falloff = 1.0 - smoothstep(0.0, radius, length(delta * vec2<f32>(g.viewport.x / g.viewport.y, 1.0)));
    if falloff <= 0.0 { return vec3<f32>(0.0); }
    var visible = 0.0;
    for (var i = 1; i <= 12; i++) {
        let at = uv + delta * (f32(i) / 12.0);
        let p = clamp(vec2<i32>(at * vec2<f32>(size)), vec2<i32>(0), size - vec2<i32>(1));
        visible += step(60000.0, textureLoad(occlusion_tex, p, 0).g);
    }
    return g.sun_color.rgb * (g.rays.z * falloff * visible / 12.0);
}

@fragment
fn fs_post(in: PostOut) -> @location(0) vec4<f32> {
    var color = textureSampleLevel(hdr, hdr_samp, in.uv, 0.0).rgb;
    if g.post.w > 0.0 {
        color = defocus(color, in.uv, vec2<i32>(in.pos.xy));
    }
    if g.ao.x > 0.5 {
        let lum = dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
        let keep = smoothstep(g.ao2.w * 0.6, g.ao2.w, lum);
        color *= mix(occlusion(vec2<i32>(in.pos.xy)), 1.0, keep);
    }
    if g.post.y > 0.0 {
        color += bloom(in.uv);
    }
    if g.rays.z > 0.0 {
        color += sunlight_rays(in.uv);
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
