const PI: f32 = 3.14159265;

// Depth change of the receiver plane per shadow-map uv, so wide filters do not self-shadow slopes.
fn receiver_slope(ng: vec3<f32>) -> vec2<f32> {
    let helper = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(ng.y) > 0.9);
    let t1 = normalize(cross(ng, helper));
    let t2 = cross(ng, t1);
    let a = g.light_view_proj * vec4<f32>(t1, 0.0);
    let b = g.light_view_proj * vec4<f32>(t2, 0.0);
    let ua = vec2<f32>(a.x * 0.5, -a.y * 0.5);
    let ub = vec2<f32>(b.x * 0.5, -b.y * 0.5);
    let det = ua.x * ub.y - ua.y * ub.x;
    if abs(det) < 1e-12 {
        return vec2<f32>(0.0);
    }
    return vec2<f32>(a.z * ub.y - b.z * ua.y, b.z * ua.x - a.z * ub.x) / det;
}

// Sun visibility: normal-offset, tent-weighted grid of hardware comparisons. The pattern is fixed
// (no noise), so penumbrae stay put while the camera moves.
fn sun_visibility(world: vec3<f32>, ng: vec3<f32>, n_dot_l: f32) -> f32 {
    let offset = ng * (g.shadow.z * g.shadow.w) * (1.0 + (1.0 - n_dot_l));
    let lp = g.light_view_proj * vec4<f32>(world + offset, 1.0);
    let uv = vec2<f32>(lp.x * 0.5 + 0.5, 0.5 - lp.y * 0.5);
    let z = lp.z - g.shadow2.x;
    let k = i32(g.shadow.y);
    var vis = 1.0;
    if k < 1 {
        vis = textureSampleCompareLevel(shadow_map, shadow_cmp, uv, z);
    } else {
        let slope = receiver_slope(ng);
        let step = g.shadow.x * g.shadow2.y / f32(k);
        var sum = 0.0;
        var total = 0.0;
        for (var y = -k; y <= k; y++) {
            for (var x = -k; x <= k; x++) {
                let o = vec2<f32>(f32(x), f32(y)) * step;
                let weight = f32((k + 1 - abs(x)) * (k + 1 - abs(y)));
                let plane = clamp(dot(o, slope), -g.shadow2.w, g.shadow2.w);
                sum += weight * textureSampleCompareLevel(shadow_map, shadow_cmp, uv + o, z + plane);
                total += weight;
            }
        }
        vis = sum / total;
    }
    let edge = max(abs(uv.x - 0.5), abs(uv.y - 0.5)) * 2.0;
    let inside = select(0.0, 1.0, z <= 1.0 && z >= 0.0);
    vis = mix(1.0, vis, inside);
    return mix(vis, 1.0, smoothstep(g.shadow2.z, 1.0, edge));
}

fn ggx_d(n_dot_h: f32, a: f32) -> f32 {
    let a2 = a * a;
    let d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    return a2 / (PI * d * d);
}

fn smith_vis(n_dot_v: f32, n_dot_l: f32, a: f32) -> f32 {
    let a2 = a * a;
    let gv = n_dot_l * sqrt(n_dot_v * n_dot_v * (1.0 - a2) + a2);
    let gl = n_dot_v * sqrt(n_dot_l * n_dot_l * (1.0 - a2) + a2);
    return 0.5 / max(gv + gl, 1e-4);
}

fn fresnel(f0: vec3<f32>, v_dot_h: f32) -> vec3<f32> {
    return f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - clamp(v_dot_h, 0.0, 1.0), 5.0);
}

// Analytic split-sum approximation of the environment BRDF (no lookup texture needed).
fn env_brdf(f0: vec3<f32>, rough: f32, n_dot_v: f32) -> vec3<f32> {
    let c0 = vec4<f32>(-1.0, -0.0275, -0.572, 0.022);
    let c1 = vec4<f32>(1.0, 0.0425, 1.04, -0.04);
    let r = rough * c0 + c1;
    let a004 = min(r.x * r.x, exp2(-9.28 * n_dot_v)) * r.x + r.y;
    let ab = vec2<f32>(-1.04, 1.04) * a004 + r.zw;
    return f0 * ab.x + vec3<f32>(ab.y);
}

// Integrate subpixel changes in the shading normal into the GGX lobe.
fn filtered_roughness(n: vec3<f32>, rough: f32) -> f32 {
    let dx = dpdx(n);
    let dy = dpdy(n);
    let variance = 0.5 * (dot(dx, dx) + dot(dy, dy));
    return sqrt(min(1.0, rough * rough + min(variance, 0.18)));
}

struct SurfaceLight {
    color: vec3<f32>,
    sun_specular: vec3<f32>,
    environment: vec3<f32>,
    n_dot_v: f32,
}

fn shade_surface(world: vec3<f32>, normal: vec3<f32>, geom: vec3<f32>, base: vec3<f32>,
                 rough: f32, metal: f32, dielectric: f32) -> SurfaceLight {
    let v = normalize(g.eye.xyz - world);
    let nv = clamp(dot(normal, v), 1e-3, 1.0);
    let l = g.to_sun.xyz;
    let nl = max(dot(normal, l), 0.0);
    let f0 = mix(vec3<f32>(dielectric), base, metal);
    let diffuse = base * (1.0 - metal);
    var direct = vec3<f32>(0.0);
    var highlight = vec3<f32>(0.0);
    if nl > 0.0 {
        let sum = l + v;
        let h = sum * inverseSqrt(max(dot(sum, sum), 1e-8));
        let nh = clamp(dot(normal, h), 0.0, 1.0);
        let f = fresnel(f0, dot(v, h));
        var sun = g.sun_color.xyz * nl;
        if g.sun_color.w > 0.5 {
            sun *= sun_visibility(world, geom, nl);
        }
        let a = rough * rough;
        highlight = sun * f * (ggx_d(nh, a) * smith_vis(nv, nl, a));
        direct = sun * diffuse * (vec3<f32>(1.0) - f) / PI + highlight;
    }
    let r = reflect(-v, normal);
    let horizon = clamp(r.y * 4.0 + 1.0, 0.0, 1.0);
    let a = rough * rough;
    let direction = normalize(mix(r, normal, a * a));
    let env = sky_blur(direction, rough) * mix(0.35, 1.0, horizon);
    let weight = clamp(env_brdf(f0, rough, nv), vec3<f32>(0.0), vec3<f32>(1.0));
    let indirect = diffuse * ambient_light(normal) * (vec3<f32>(1.0) - weight) + env * weight;
    return SurfaceLight(direct + indirect, highlight, env, nv);
}
