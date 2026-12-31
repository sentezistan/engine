//! Records one frame: sun shadow depth, MSAA scene (opaque, sky, transparent), post to the output.

use super::geometry::SHAPES;
use super::instances::Batches;
use super::resources::{QualityBound, Resources};
use super::skin::{SkinFrame, SkinStore};
use super::stats::{GpuTimer, PASS_POST, PASS_SCENE, PASS_SHADOW};
use super::surface::SurfaceStore;
use super::targets::Targets;
use wgpu::*;

pub struct FramePlan<'a> {
    pub res: &'a Resources,
    pub quality: &'a QualityBound,
    pub targets: &'a Targets,
    pub batches: &'a Batches,
    pub skin: &'a SkinStore,
    pub skin_frame: &'a SkinFrame,
    pub surfaces: &'a SurfaceStore,
    pub shadows: bool,
    /// False when the shadow map from the previous frame is still valid.
    pub draw_shadows: bool,
    /// Selection outline; only when something is selected.
    pub outline: bool,
    pub timer: Option<&'a GpuTimer>,
}

fn bind_geometry<'a>(pass: &mut RenderPass<'a>, res: &'a Resources) {
    pass.set_vertex_buffer(0, res.geometry.vertices.slice(..));
    pass.set_vertex_buffer(1, res.instances.slice(..));
    pass.set_index_buffer(res.geometry.indices.slice(..), IndexFormat::Uint32);
}

fn draw_opaque(
    pass: &mut RenderPass<'_>,
    plan: &FramePlan,
    ranges: &[std::ops::Range<u32>; SHAPES.len()],
) {
    for (i, range) in ranges.iter().enumerate() {
        let instances = range.clone();
        if !instances.is_empty() {
            pass.draw_indexed(plan.res.geometry.ranges[i].clone(), 0, instances);
        }
    }
}

fn shadow_pass(enc: &mut CommandEncoder, plan: &FramePlan) {
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("sun-shadow"),
        color_attachments: &[],
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
            view: &plan.quality.shadow_view,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(1.0),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: plan.timer.map(|t| t.writes(PASS_SHADOW)),
        occlusion_query_set: None,
    });
    pass.set_pipeline(&plan.quality.pipelines.shadow);
    pass.set_bind_group(0, &plan.quality.shadow_bind, &[]);
    bind_geometry(&mut pass, plan.res);
    draw_opaque(&mut pass, plan, &plan.batches.shadow);
    for &i in &plan.batches.transparent_casters {
        let (instance, shape) = plan.batches.transparent[i];
        pass.draw_indexed(
            plan.res.geometry.ranges[shape].clone(),
            0,
            instance..instance + 1,
        );
    }
    if !plan.skin_frame.is_empty() {
        pass.set_bind_group(0, &plan.quality.shadow_bind, &[]);
        pass.set_bind_group(1, &plan.skin.bind, &[]);
        plan.skin.draw_shadows(
            &mut pass,
            plan.skin_frame,
            &plan.quality.pipelines.skin_shadow,
            plan.surfaces,
        );
    }
}

fn scene_pass(enc: &mut CommandEncoder, plan: &FramePlan) {
    let t = plan.targets;
    let (view, resolve) = match &t.msaa_color {
        Some(msaa) => (msaa, Some(&t.hdr)),
        None => (&t.hdr, None),
    };
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("scene"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view,
            resolve_target: resolve,
            ops: Operations {
                load: LoadOp::Clear(Color::BLACK),
                store: if resolve.is_some() {
                    StoreOp::Discard
                } else {
                    StoreOp::Store
                },
            },
        })],
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
            view: &t.depth,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(0.0),
                store: if plan.quality.level.ao_samples > 0 {
                    StoreOp::Store
                } else {
                    StoreOp::Discard
                },
            }),
            stencil_ops: None,
        }),
        timestamp_writes: plan.timer.map(|t| t.writes(PASS_SCENE)),
        occlusion_query_set: None,
    });
    pass.set_bind_group(0, &plan.quality.scene_bind, &[]);
    pass.set_pipeline(&plan.quality.pipelines.opaque);
    bind_geometry(&mut pass, plan.res);
    draw_opaque(&mut pass, plan, &plan.batches.opaque);
    if !plan.skin_frame.is_empty() {
        pass.set_bind_group(1, &plan.skin.bind, &[]);
        plan.skin.draw(
            &mut pass,
            plan.skin_frame,
            &plan.quality.pipelines.skin,
            plan.surfaces,
        );
    }
    pass.set_pipeline(&plan.quality.pipelines.sky);
    pass.draw(0..3, 0..1);
    if !plan.surfaces.is_empty() {
        pass.set_pipeline(&plan.quality.pipelines.surface);
        plan.surfaces.draw(&mut pass, false);
    }
    if !plan.batches.transparent.is_empty() {
        pass.set_pipeline(&plan.quality.pipelines.transparent);
        bind_geometry(&mut pass, plan.res);
        for &(instance, shape) in &plan.batches.transparent {
            pass.draw_indexed(
                plan.res.geometry.ranges[shape].clone(),
                0,
                instance..instance + 1,
            );
        }
    }
    if !plan.surfaces.is_empty() {
        pass.set_pipeline(&plan.quality.pipelines.surface);
        plan.surfaces.draw(&mut pass, true);
    }
    if plan.outline && !plan.skin_frame.selected.is_empty() {
        pass.set_bind_group(1, &plan.skin.bind, &[]);
        plan.skin.draw_selected(
            &mut pass,
            plan.skin_frame,
            &plan.quality.pipelines.skin_outline,
            plan.surfaces,
        );
    }
    if plan.outline && !plan.batches.selected.is_empty() {
        pass.set_pipeline(&plan.quality.pipelines.outline);
        bind_geometry(&mut pass, plan.res);
        for &(instance, shape) in &plan.batches.selected {
            pass.draw_indexed(
                plan.res.geometry.ranges[shape].clone(),
                0,
                instance..instance + 1,
            );
        }
    }
}

fn occlusion_pass(enc: &mut CommandEncoder, plan: &FramePlan) {
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("ambient-occlusion"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: &plan.targets.ao_view,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(Color::WHITE),
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    });
    pass.set_pipeline(&plan.quality.pipelines.ao);
    pass.set_bind_group(0, &plan.targets.ao_bind, &[]);
    pass.draw(0..3, 0..1);
}

fn post_pass(enc: &mut CommandEncoder, plan: &FramePlan) {
    let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
        label: Some("post"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: &plan.targets.output_view,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(Color::BLACK),
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: plan.timer.map(|t| t.writes(PASS_POST)),
        occlusion_query_set: None,
    });
    pass.set_pipeline(&plan.quality.pipelines.post);
    pass.set_bind_group(0, &plan.targets.post_bind, &[]);
    pass.draw(0..3, 0..1);
}

pub fn encode(device: &Device, plan: &FramePlan) -> CommandBuffer {
    let mut enc = device.create_command_encoder(&CommandEncoderDescriptor {
        label: Some("viewport-frame"),
    });
    if plan.shadows && plan.draw_shadows {
        shadow_pass(&mut enc, plan);
    }
    scene_pass(&mut enc, plan);
    if plan.quality.level.ao_samples > 0 {
        occlusion_pass(&mut enc, plan);
    }
    post_pass(&mut enc, plan);
    if let Some(timer) = plan.timer {
        timer.resolve(&mut enc, [plan.shadows && plan.draw_shadows, true, true]);
    }
    enc.finish()
}

/// Draw calls and triangles the plan issues.
pub fn tally(plan: &FramePlan) -> (u32, u64) {
    let b = plan.batches;
    let tris = |shape: usize, n: u64| (plan.res.geometry.ranges[shape].len() as u64 / 3) * n;
    // Full-screen triangle for the sky, full-screen triangle for post.
    let mut draws = 2u32 + u32::from(plan.quality.level.ao_samples > 0);
    draws += plan.batches.selected.len() as u32;
    draws += plan.surfaces.len() as u32;
    let mut triangles = crate::decal::TRIANGLES.len() as u64 * plan.surfaces.len() as u64;
    for (i, opaque) in b.opaque.iter().enumerate() {
        let n = opaque.len() as u64;
        if n > 0 {
            draws += 1;
            triangles += tris(i, n);
            if plan.shadows && plan.draw_shadows && !b.shadow[i].is_empty() {
                draws += 1;
                triangles += tris(i, b.shadow[i].len() as u64);
            }
        }
    }
    for &(_, shape) in &b.transparent {
        draws += 1;
        triangles += tris(shape, 1);
    }
    if plan.shadows && plan.draw_shadows {
        for &i in &b.transparent_casters {
            draws += 1;
            triangles += tris(b.transparent[i].1, 1);
        }
    }
    let (skin_draws, skin_tris) = plan.skin_frame.tally();
    draws += skin_draws + plan.skin_frame.selected.len() as u32;
    triangles += skin_tris;
    if plan.shadows && plan.draw_shadows {
        let (calls, faces) = plan.skin_frame.shadow_tally();
        draws += calls;
        triangles += faces;
    }
    (draws, triangles)
}
