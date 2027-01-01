// Analytic sky: zenith / horizon / ground gradient, Mie-like sun glow and a bright sun disc.
fn sky_radiance(dir: vec3<f32>, visible_sky: bool) -> vec3<f32> {
    let up = dir.y;
    var c = mix(g.sky_horizon.xyz, g.sky_zenith.xyz, pow(clamp(up, 0.0, 1.0), g.haze.w));
    c = mix(g.sky_ground.xyz, c, smoothstep(-0.25, 0.0, up));
    let sd = max(dot(dir, g.to_sun.xyz), 0.0);
    // The directional light already supplies the sun lobe in the material BRDF.
    if !visible_sky { return c; }
    let glow = pow(sd, 8.0) * 0.06 + pow(sd, 64.0) * 0.22 + pow(sd, 512.0) * g.sky_ground.w;
    let disc = (1.0-g.sky_zenith.w) * smoothstep(g.sky_horizon.w - 0.00005, g.sky_horizon.w, sd) * 14.0;
    let haze = smoothstep(0.0, 0.5, sd) * (1.0 - smoothstep(0.0, 0.35, abs(up)));
    let tint = g.sun_color.xyz / max(max(g.sun_color.x, max(g.sun_color.y, g.sun_color.z)), 0.001);
    return c + tint * (glow + disc + haze * 0.05) * g.to_sun.w;
}

fn ambient_at(dir_y: f32) -> vec3<f32> {
    return mix(g.ambient_ground.xyz, g.ambient_sky.xyz, dir_y * 0.5 + 0.5);
}

// Diffuse ambient: sky/ground hemisphere plus sunlight bounced off the ground.
fn ambient_light(n: vec3<f32>) -> vec3<f32> {
    let bounce = g.sun_color.xyz * max(g.to_sun.y, 0.0) * g.ambient_ground.w * (0.5 - 0.5 * n.y);
    return (ambient_at(n.y) + bounce) * g.tone.z;
}

// Share of a surface replaced by haze: starts a little away from the eye and thins with altitude.
fn haze_amount(world: vec3<f32>) -> f32 {
    let dist = max(length(world - g.eye.xyz) - g.haze.x, 0.0);
    let height = max((world.y + g.eye.y) * 0.5, 0.0);
    return 1.0 - exp(-dist * g.eye.w * exp(-height * g.haze.y));
}

// Reflection lookup: rough surfaces fall back to the smooth ambient gradient.
fn sky_blur(dir: vec3<f32>, rough: f32) -> vec3<f32> {
    if g.tone.w <= 0.0 { return vec3<f32>(0.0); }
    let k = clamp(rough * 1.5 - 0.15, 0.0, 1.0);
    let diffuse = ambient_at(dir.y);
    if k >= 1.0 { return diffuse * g.tone.w; }
    return mix(environment(dir, k, false), diffuse, k) * g.tone.w;
}

fn fog_color(dir: vec3<f32>) -> vec3<f32> {
    let base = mix(g.sky_horizon.xyz, g.sky_zenith.xyz, pow(clamp(dir.y, 0.0, 1.0), g.haze.w));
    let toward_sun = pow(max(dot(dir, g.to_sun.xyz), 0.0), 6.0);
    return base + g.sun_color.xyz * toward_sun * g.haze.z * g.to_sun.w * 0.25;
}
