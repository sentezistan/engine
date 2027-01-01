// Per-frame block. Mirrors `gpu/globals.rs`.
// eye.w = fog density, to_sun.w = daylight, sun_color.w = shadows on, sky_horizon.w = cos(sun disc),
// sky_ground.w = sun glow, shadow = (1/res, filter half width, normal bias texels, texel world size),
// shadow2 = (depth bias, penumbra radius texels, edge fade start, max receiver slope).
// post = (exposure, bloom strength, bloom radius px, maximum defocus radius px).
// focus = (focus distance, in-focus radius, near intensity, far intensity).
// ao = (samples, radius studs, intensity, pixels per stud at unit distance),
// ao2 = (bias, max radius px, blur depth tolerance, bright limit), ambient_ground.w = ground bounce,
// grade = (bloom threshold, saturation, contrast, dither),
// haze = (start studs, height falloff, sun inscatter, horizon exponent).
// tone = (start, desaturation, environment diffuse scale, environment specular scale).
struct Globals {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    to_sun: vec4<f32>,
    sun_color: vec4<f32>,
    sky_rotation: mat4x4<f32>,
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    sky_ground: vec4<f32>,
    ambient_sky: vec4<f32>,
    ambient_ground: vec4<f32>,
    shadow: vec4<f32>,
    shadow2: vec4<f32>,
    post: vec4<f32>,
    viewport: vec4<f32>,
    ao: vec4<f32>,
    ao2: vec4<f32>,
    grade: vec4<f32>,
    haze: vec4<f32>,
    tone: vec4<f32>,
    focus: vec4<f32>,
    // air.x selects analytic, linear fog or atmosphere. yz hold start/end or density/haze.
    air: vec4<f32>,
    scatter: vec4<f32>, // linear tint, glare
    decay: vec4<f32>, // away from sun tint, unscaled density
    rays: vec4<f32>, // projected sun UV, strength, spread
    celestial: vec4<f32>,
    sel_color: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
