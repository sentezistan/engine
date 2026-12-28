// Vertex input: unit mesh vertex + one instance. m0..m2 are rotation columns, w holds the size.
struct VIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) m0: vec4<f32>,
    @location(3) m1: vec4<f32>,
    @location(4) m2: vec4<f32>,
    @location(5) pos_mat: vec4<f32>,
    @location(6) color: vec4<f32>,
    @location(7) extra: vec4<f32>,
};

fn inst_world(v: VIn) -> vec3<f32> {
    let l = v.pos * vec3<f32>(v.m0.w, v.m1.w, v.m2.w);
    return v.m0.xyz * l.x + v.m1.xyz * l.y + v.m2.xyz * l.z + v.pos_mat.xyz;
}

fn inst_normal(v: VIn) -> vec3<f32> {
    let l = v.normal / vec3<f32>(v.m0.w, v.m1.w, v.m2.w);
    return normalize(v.m0.xyz * l.x + v.m1.xyz * l.y + v.m2.xyz * l.z);
}

// Linear blend skinning with four joints per vertex. The palette already contains the model's
// world transform, so skinned positions come out in world space. `inst.x` is the instance's first
// palette entry.
@group(1) @binding(0) var<storage, read> palette: array<mat4x4<f32>>;

struct SIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) joints: vec4<u32>,
    @location(3) weights: vec4<f32>,
    @location(4) color: vec4<f32>,
    @location(5) pbr: vec2<f32>,
    @location(6) uv: vec2<f32>,
    @location(7) inst: vec2<u32>,
    @location(8) tint: vec3<f32>,
};

fn skin_matrix(v: SIn) -> mat4x4<f32> {
    let b = v.inst.x;
    if (v.weights.x == 1.0) {
        return palette[b + v.joints.x];
    }
    return palette[b + v.joints.x] * v.weights.x
        + palette[b + v.joints.y] * v.weights.y
        + palette[b + v.joints.z] * v.weights.z
        + palette[b + v.joints.w] * v.weights.w;
}

fn skin_world(v: SIn) -> vec3<f32> {
    return (skin_matrix(v) * vec4<f32>(v.pos, 1.0)).xyz;
}

fn skin_normal(v: SIn) -> vec3<f32> {
    return normalize((skin_matrix(v) * vec4<f32>(v.normal, 0.0)).xyz);
}
