struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) n_world: vec3<f32>,
    @location(2) n_obj: vec3<f32>,
    @location(3) color: vec4<f32>,
    @location(4) @interpolate(flat) info: vec4<f32>,
    @location(5) @interpolate(flat) r0: vec3<f32>,
    @location(6) @interpolate(flat) r1: vec3<f32>,
    @location(7) @interpolate(flat) r2: vec3<f32>,
    @location(8) @interpolate(flat) center: vec3<f32>,
    @location(9) @interpolate(flat) size: vec3<f32>,
};

@vertex
fn vs_part(v: VIn) -> VOut {
    var o: VOut;
    let w = inst_world(v);
    o.pos = g.view_proj * vec4<f32>(w, 1.0);
    o.world = w;
    o.n_world = inst_normal(v);
    o.n_obj = v.normal;
    o.color = v.color;
    o.info = vec4<f32>(v.pos_mat.w, v.extra.x, v.extra.y, 0.0);
    o.size = vec3<f32>(v.m0.w, v.m1.w, v.m2.w);
    o.r0 = v.m0.xyz;
    o.r1 = v.m1.xyz;
    o.r2 = v.m2.xyz;
    o.center = v.pos_mat.xyz;
    return o;
}

struct Frame {
    t: vec3<f32>,
    b: vec3<f32>,
}

fn project_frame(in: VOut) -> Frame {
    let a = abs(in.n_obj);
    var t: vec3<f32>;
    var axis: vec3<f32>;
    if a.x >= a.y && a.x >= a.z {
        let sx = select(-1.0, 1.0, in.n_obj.x >= 0.0);
        t = in.r2 * -sx;
        axis = in.r0 * sx;
    } else if a.y >= a.z {
        let sy = select(-1.0, 1.0, in.n_obj.y >= 0.0);
        t = in.r0;
        axis = in.r1 * sy;
    } else {
        let sz = select(-1.0, 1.0, in.n_obj.z >= 0.0);
        t = in.r0 * sz;
        axis = in.r2 * sz;
    }
    return Frame(t, cross(axis, t));
}

// Bends the normal towards the neighbouring face near block edges, which reads as a rounded edge
// catching light. Fades out once the edge is thinner than a pixel, so distant parts do not sparkle.
fn bevel_normal(in: VOut, n: vec3<f32>, width: f32, pixel: f32) -> vec3<f32> {
    let prel = in.world - in.center;
    let local = vec3<f32>(dot(prel, in.r0), dot(prel, in.r1), dot(prel, in.r2));
    let w = min(width, 0.25 * min(in.size.x, min(in.size.y, in.size.z)));
    let inset = max(in.size * 0.5 - abs(local), vec3<f32>(0.0));
    let side = vec3<f32>(1.0) - step(vec3<f32>(0.5), abs(in.n_obj));
    let t = clamp(vec3<f32>(1.0) - inset / max(w, 1e-4), vec3<f32>(0.0), vec3<f32>(1.0)) * side;
    let bend = sign(local) * t * t;
    let tilt = in.r0 * bend.x + in.r1 * bend.y + in.r2 * bend.z;
    return normalize(n + tilt * clamp(w / max(pixel, 1e-4), 0.0, 1.0));
}

@fragment
fn fs_part(in: VOut) -> @location(0) vec4<f32> {
    let mi = u32(in.info.x + 0.5);
    let p0 = mats[mi * 3u];
    let p1 = mats[mi * 3u + 1u];
    let p2 = mats[mi * 3u + 2u];
    let kind = u32(p1.x + 0.5);
    let has_tex = p1.z >= 0.0;
    let layer = max(i32(p1.z), 0);
    let alpha = 1.0 - in.color.w;

    let frame = project_frame(in);
    let pixel = length(fwidth(in.world));
    let prel = in.world - in.center;
    let inv_tile = select(0.0, 1.0 / max(p0.z, 0.001), p0.z > 0.0);
    let uv = vec2<f32>(dot(prel, frame.t), -dot(prel, frame.b)) * inv_tile;
    let tex = textureSample(albedo_tex, tex_samp, uv, layer);
    let nm = textureSample(normal_tex, tex_samp, uv, layer).rg;

    var n = normalize(in.n_world);
    let tg = normalize(frame.t - n * dot(n, frame.t));
    let bt = cross(n, tg);
    var tn = (nm * 2.0 - vec2<f32>(1.0)) * p0.w * select(0.0, 1.0, has_tex);
    let tz = sqrt(max(1.0 - dot(tn, tn), 0.05));
    n = normalize(tg * tn.x + bt * tn.y + n * tz);
    if in.info.z > 0.5 && p2.z > 0.0 {
        n = bevel_normal(in, n, p2.z, pixel);
    }

    var base = in.color.rgb;
    if has_tex {
        let tint_mode = u32(p2.x + 0.5);
        if tint_mode == 1u {
            base = tex.rgb;
        } else if tint_mode == 2u {
            base = mix(tex.rgb, in.color.rgb * tex.rgb, p2.y);
        } else {
            base = in.color.rgb * tex.rgb;
        }
    }
    var rough = select(p0.x, tex.a * p1.w, has_tex);
    let part_refl = in.info.y;
    rough = clamp(mix(rough, 0.03, part_refl), 0.04, 1.0);
    let metal = clamp(p0.y + part_refl * 0.6, 0.0, 1.0);
    let f0_dielectric = 0.16 * p2.w * p2.w;

    let v = normalize(g.eye.xyz - in.world);
    let n_dot_v = max(dot(n, v), 1e-3);
    let f0 = mix(vec3<f32>(f0_dielectric), base, metal);
    let diffuse = base * (1.0 - metal);
    let l = g.to_sun.xyz;
    let h = normalize(l + v);
    let n_dot_l = clamp(dot(n, l), 0.0, 1.0);
    let n_dot_h = clamp(dot(n, h), 0.0, 1.0);
    let v_dot_h = clamp(dot(v, h), 0.0, 1.0);
    var shadow = 1.0;
    if g.sun_color.w > 0.5 && n_dot_l > 0.0 {
        shadow = sun_visibility(in.world, normalize(in.n_world), n_dot_l);
    }
    let a = rough * rough;
    let spec_sun = ggx_d(n_dot_h, a) * smith_vis(n_dot_v, n_dot_l, a) * fresnel(f0, v_dot_h);
    let sun = g.sun_color.xyz * n_dot_l * shadow;
    let direct = (diffuse / PI + spec_sun) * sun;
    let r = reflect(-v, n);
    let horizon_fade = clamp(r.y * 4.0 + 1.0, 0.0, 1.0);
    let ambient = diffuse * ambient_light(n) + sky_blur(r, rough) * env_brdf(f0, rough, n_dot_v) * mix(0.35, 1.0, horizon_fade);

    var rgb = direct + ambient;
    if kind == 0u && p1.y > 0.0 && has_tex {
        let lum = dot(tex.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        rgb += base * p1.y * smoothstep(0.45, 0.85, lum);
    }
    var out_alpha = alpha;
    var premult = rgb * alpha;

    if kind == 1u {
        premult = in.color.rgb * p1.y * alpha;
    } else if kind == 2u {
        let fres = fresnel(vec3<f32>(0.04 + 0.1 * p2.w), n_dot_v).x;
        let body = base * ambient_at(n.y) * 0.35;
        let mirror = sky_blur(r, rough) * fres;
        premult = body * alpha + mirror + spec_sun * sun;
        out_alpha = clamp(alpha + fres, 0.0, 1.0);
    } else if kind == 3u {
        let rim = 0.35 + 0.65 * pow(1.0 - n_dot_v, 2.0);
        out_alpha = alpha * rim;
        premult = in.color.rgb * p1.y * rim * alpha;
    }

    let to_eye = in.world - g.eye.xyz;
    let dist = length(to_eye);
    let fog = haze_amount(in.world);
    premult = mix(premult, fog_color(to_eye / max(dist, 1e-4)) * out_alpha, fog);
    return vec4<f32>(premult, out_alpha);
}

@group(2) @binding(0) var mesh_albedo: texture_2d<f32>;
@group(2) @binding(1) var mesh_sampler: sampler;

@group(3) @binding(0) var mesh_normal: texture_2d<f32>;
@group(3) @binding(1) var mesh_mr: texture_2d<f32>;
@group(3) @binding(2) var mesh_rough: texture_2d<f32>;
@group(3) @binding(3) var mesh_metal: texture_2d<f32>;
@group(3) @binding(4) var<uniform> mesh_channels: vec4<u32>;

struct SOut {
    @location(5) uv: vec2<f32>,
    @location(4) opacity: f32,
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) pbr: vec2<f32>,
};

@vertex
fn vs_skin(v: SIn) -> SOut {
    var o: SOut;
    let w = skin_world(v);
    o.pos = g.view_proj * vec4<f32>(w, 1.0);
    o.world = w;
    o.normal = skin_normal(v);
    o.opacity = bitcast<f32>(v.inst.y);
    o.color = v.color.rgb * v.tint;
    o.pbr = v.pbr;
    o.uv = v.uv;
    return o;
}

// Double-sided meshes use the imported base colour texture and vertex factors.
@fragment
fn fs_skin(in: SOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var n = normalize(in.normal);
    if !front {
        n = -n;
    }
    let base = in.color * textureSample(mesh_albedo, mesh_sampler, in.uv).rgb;
    let mr = textureSample(mesh_mr, mesh_sampler, in.uv).gb * in.pbr;
    var rough = mr.x;
    var metal = mr.y;
    if mesh_channels.y != 0u {
        rough = textureSample(mesh_rough, mesh_sampler, in.uv).r;
    }
    if mesh_channels.z != 0u {
        metal = textureSample(mesh_metal, mesh_sampler, in.uv).r;
    }
    rough = clamp(rough, 0.04, 1.0);
    metal = clamp(metal, 0.0, 1.0);
    if mesh_channels.x != 0u {
        let dx = dpdx(in.world);
        let dy = dpdy(in.world);
        let u = dpdx(in.uv);
        let w = dpdy(in.uv);
        let det = u.x * w.y - w.x * u.y;
        let raw = (dx * w.y - dy * u.y) * sign(det);
        let t = raw - n * dot(raw, n);
        let sample_n = textureSample(mesh_normal, mesh_sampler, in.uv).xyz * 2.0 - 1.0;
        if dot(t,t) > 1e-20 && dot(sample_n,sample_n) > 1e-8 {
            let tangent = normalize(t);
            let b = cross(n, tangent);
            let handedness = sign(dot(b, (dy * u.x - dx * w.x) * sign(det)));
            n = normalize(tangent * sample_n.x + b * handedness * sample_n.y + n * sample_n.z);
        }
    }
    let v = normalize(g.eye.xyz - in.world);
    let n_dot_v = max(dot(n, v), 1e-3);
    let f0 = mix(vec3<f32>(0.04), base, metal);
    let diffuse = base * (1.0 - metal);
    let l = g.to_sun.xyz;
    let h = normalize(l + v);
    let n_dot_l = clamp(dot(n, l), 0.0, 1.0);
    let n_dot_h = clamp(dot(n, h), 0.0, 1.0);
    let v_dot_h = clamp(dot(v, h), 0.0, 1.0);
    var shadow = 1.0;
    if g.sun_color.w > 0.5 && n_dot_l > 0.0 {
        shadow = sun_visibility(in.world, n, n_dot_l);
    }
    let a = rough * rough;
    let spec_sun = ggx_d(n_dot_h, a) * smith_vis(n_dot_v, n_dot_l, a) * fresnel(f0, v_dot_h);
    let sun = g.sun_color.xyz * n_dot_l * shadow;
    let direct = (diffuse / PI + spec_sun) * sun;
    let r = reflect(-v, n);
    let horizon_fade = clamp(r.y * 4.0 + 1.0, 0.0, 1.0);
    let ambient = diffuse * ambient_light(n) + sky_blur(r, rough) * env_brdf(f0, rough, n_dot_v) * mix(0.35, 1.0, horizon_fade);
    var premult = direct + ambient;
    let to_eye = in.world - g.eye.xyz;
    let dist = length(to_eye);
    let fog = haze_amount(in.world);
    premult = mix(premult, fog_color(to_eye / max(dist, 1e-4)), fog);
    return vec4<f32>(premult, in.opacity);
}
