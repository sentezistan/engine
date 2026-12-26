// Screen-space ambient occlusion from the scene depth. Output: (visibility, view distance).
// A fixed 4x4 rotation pattern is averaged away by the matching 4x4 blur in `post.wgsl`,
// so the result does not crawl while the camera moves.
@group(0) @binding(1) var scene_depth: texture_depth_multisampled_2d;

struct AoOut {
    @builtin(position) pos: vec4<f32>,
};

@vertex
fn vs_ao(@builtin(vertex_index) i: u32) -> AoOut {
    let x = f32((i << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(i & 2u) * 2.0 - 1.0;
    var o: AoOut;
    o.pos = vec4<f32>(x, y, 0.0, 1.0);
    return o;
}

fn depth_at(p: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(scene_depth));
    return textureLoad(scene_depth, clamp(p, vec2<i32>(0), size - vec2<i32>(1)), 0);
}

fn world_at(p: vec2<i32>, depth: f32) -> vec3<f32> {
    let uv = (vec2<f32>(p) + vec2<f32>(0.5)) * g.viewport.zw;
    let h = g.inv_view_proj * vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, depth, 1.0);
    return h.xyz / h.w;
}

// The neighbour on the same surface is the closer one; sky texels never win.
fn edge(p: vec2<i32>, center: vec3<f32>, step: vec2<i32>) -> vec3<f32> {
    let da = depth_at(p + step);
    let db = depth_at(p - step);
    var a = vec3<f32>(1e6);
    var b = vec3<f32>(1e6);
    if da > 0.0 { a = world_at(p + step, da) - center; }
    if db > 0.0 { b = center - world_at(p - step, db); }
    if dot(a, a) < dot(b, b) { return a; }
    return b;
}

@fragment
fn fs_ao(in: AoOut) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.pos.xy);
    let depth = depth_at(p);
    if depth <= 0.0 {
        return vec4<f32>(1.0, 60000.0, 0.0, 1.0);
    }
    let center = world_at(p, depth);
    let to_eye = g.eye.xyz - center;
    let dist = length(to_eye);
    var n = normalize(cross(edge(p, center, vec2<i32>(0, 1)), edge(p, center, vec2<i32>(1, 0))));
    if dot(n, to_eye) < 0.0 {
        n = -n;
    }
    let count = i32(g.ao.x);
    let radius = g.ao.y;
    let radius_px = min(radius * g.ao.w / dist, g.ao2.y);
    let cell = (p.x & 3) + (p.y & 3) * 4;
    let turn = f32(cell) / 16.0 * 6.2831853;
    var occlusion = 0.0;
    for (var i = 0; i < count; i++) {
        let t = (f32(i) + 0.5) / f32(count);
        let angle = f32(i) * 2.399963 + turn;
        let offset = vec2<f32>(cos(angle), sin(angle)) * max(t * radius_px, 1.0);
        let q = p + vec2<i32>(round(offset));
        let d = depth_at(q);
        if d <= 0.0 { continue; }
        let v = world_at(q, d) - center;
        let len2 = max(dot(v, v), 1e-6);
        let above = max(dot(v, n) / sqrt(len2) - g.ao2.x, 0.0);
        occlusion += above * max(1.0 - len2 / (radius * radius), 0.0);
    }
    let visibility = clamp(1.0 - g.ao.z * occlusion * 4.0 / f32(max(count, 1)), 0.0, 1.0);
    return vec4<f32>(visibility, dist, 0.0, 1.0);
}
