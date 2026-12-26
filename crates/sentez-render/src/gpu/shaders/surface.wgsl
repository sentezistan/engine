// `Decal` / `Texture` quads: world-space vertices, one image per draw, lit like a matte Part face.
struct SurfaceIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv_host: vec3<f32>,
    @location(3) color: vec4<f32>,
};

struct SurfaceOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) @interpolate(flat) host: f32,
};

@group(1) @binding(0) var surface_tex: texture_2d<f32>;
@group(1) @binding(1) var surface_samp: sampler;

@vertex
fn vs_surface(v: SurfaceIn) -> SurfaceOut {
    var o: SurfaceOut;
    o.pos = g.view_proj * vec4<f32>(v.pos, 1.0);
    o.world = v.pos;
    o.normal = v.normal;
    o.uv = v.uv_host.xy;
    o.host = v.uv_host.z;
    o.color = v.color;
    return o;
}

// Linear coverage matching an sRGB composite over the host; mirrors `depth::color::linear_alpha`.
fn linear_alpha(host: f32, texel: f32, alpha: f32) -> f32 {
    if host < 0.0 || abs(texel - host) <= 1e-5 {
        return alpha;
    }
    let from_s = pow(host, 1.0 / 2.2);
    let to_s = pow(texel, 1.0 / 2.2);
    let mixed = pow(mix(from_s, to_s, alpha), 2.2);
    return clamp((mixed - host) / (texel - host), 0.0, 1.0);
}

@fragment
fn fs_surface(in: SurfaceOut) -> @location(0) vec4<f32> {
    let texel = textureSample(surface_tex, surface_samp, in.uv);
    let base = texel.rgb * in.color.rgb;
    let alpha = linear_alpha(in.host, max(base.r, max(base.g, base.b)), texel.a * in.color.a);
    let n = normalize(in.normal);
    let n_dot_l = clamp(dot(n, g.to_sun.xyz), 0.0, 1.0);
    var shadow = 1.0;
    if g.sun_color.w > 0.5 && n_dot_l > 0.0 {
        shadow = sun_visibility(in.world, n, n_dot_l);
    }
    let rgb = base * (g.sun_color.xyz * n_dot_l * shadow / PI + ambient_light(n));
    let to_eye = in.world - g.eye.xyz;
    let dist = length(to_eye);
    let fog = 1.0 - exp(-dist * g.eye.w);
    let premult = mix(rgb * alpha, fog_color(to_eye / max(dist, 1e-4)) * alpha, fog);
    return vec4<f32>(premult, alpha);
}
