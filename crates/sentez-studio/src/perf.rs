//! Smoothed frame measurements behind the Stats overlay.

use sentez_render::gpu::{AdapterReport, FrameStats};

/// Exponential moving average; the first sample seeds it.
#[derive(Default, Clone, Copy)]
pub struct Ema(Option<f32>);

impl Ema {
    pub fn push(&mut self, v: f32) {
        self.0 = Some(match self.0 {
            None => v,
            Some(old) => old + (v - old) * crate::config::measurement().smoothing,
        });
    }

    pub fn get(&self) -> f32 {
        self.0.unwrap_or(0.0)
    }
}

#[derive(Default)]
pub struct Perf {
    pub show: bool,
    pub frame: Ema,
    pub ui: Ema,
    pub extract: Ema,
    pub step: Ema,
    pub parts: usize,
    pub selected: usize,
    pub adapter: Option<AdapterReport>,
    pub render: Option<FrameStats>,
    pub gpu_path: bool,
    pub shadow_cached: bool,
    pub outline: bool,
    pub playing: bool,
    pub cull: sentez_render::cull::CullStats,
}

pub struct Line {
    pub text: String,
    pub warn: bool,
}

fn line(text: String) -> Line {
    Line { text, warn: false }
}

fn count(n: u64) -> String {
    match n {
        n if n < crate::config::measurement().compact_from => n.to_string(),
        n if n < 1_000_000 => format!("{:.1}k", n as f64 / 1e3),
        _ => format!("{:.2}M", n as f64 / 1e6),
    }
}

impl Perf {
    pub fn fps(&self) -> f32 {
        let ms = self.frame.get();
        if ms > 0.0 {
            1000.0 / ms
        } else {
            0.0
        }
    }

    pub fn lines(&self) -> Vec<Line> {
        let mut out = vec![
            line(sentez_types::text::fill(
                "studio_perf.fps_frame_ms",
                &[
                    &format_args!("{:.0}", self.fps()),
                    &format_args!("{:.1}", self.frame.get()),
                ],
            )),
            line(sentez_types::text::fill(
                "studio_perf.cpu_ui_extract_play",
                &[
                    &format_args!("{:.2}", self.ui.get()),
                    &format_args!("{:.2}", self.extract.get()),
                    &format_args!("{:.2}", self.step.get()),
                ],
            )),
        ];
        match (&self.render, self.gpu_path) {
            (Some(r), true) => {
                out.push(line(match r.gpu {
                    Some(g) => sentez_types::text::fill(
                        "studio_perf.gpu_ms_shadow_scene",
                        &[
                            &format_args!("{:.2}", g.total()),
                            &format_args!("{:.2}", g.shadow),
                            &if r.shadow_drawn { "" } else { " (off)" },
                            &format_args!("{:.2}", g.scene),
                            &format_args!("{:.2}", g.post),
                        ],
                    ),
                    None => {
                        sentez_types::text::get("studio_perf.gpu_timestamp_queries_unavailable")
                            .to_string()
                    }
                }));
                out.push(line(sentez_types::text::fill(
                    "studio_perf.draws_instances_triangles_build",
                    &[
                        &r.draw_calls,
                        &count(r.instances as u64),
                        &count(r.triangles),
                        &format_args!("{:.2}", r.build_ms),
                        &format_args!("{:.2}", r.record_ms),
                    ],
                )));
                out.push(line(sentez_types::text::fill(
                    "studio_perf.cull_of_offscreen_small",
                    &[
                        &r.cull.culled(),
                        &r.cull.input,
                        &r.cull.offscreen,
                        &r.cull.small,
                    ],
                )));
                out.push(line(sentez_types::text::fill(
                    "studio_perf.shadow_map_outline",
                    &[
                        &if !r.shadow_drawn {
                            "off"
                        } else if self.shadow_cached {
                            "cached"
                        } else {
                            "redrawn"
                        },
                        &if self.outline {
                            format!("{} selected", self.selected)
                        } else {
                            "skipped (no selection)".to_string()
                        },
                    ],
                )));
            }
            _ => out.push(Line {
                text: sentez_types::text::get("studio_perf.cpu_reference_renderer_no").into(),
                warn: true,
            }),
        }
        out.push(line(format!("Parts {}", count(self.parts as u64))));
        if let Some(a) = &self.adapter {
            out.push(line(a.summary()));
            if let Some(w) = a.warning() {
                out.push(Line {
                    text: w,
                    warn: true,
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ema_seeds_then_smooths() {
        let mut e = Ema::default();
        e.push(10.0);
        assert_eq!(e.get(), 10.0);
        e.push(20.0);
        assert!((e.get() - 11.0).abs() < 1e-4);
    }

    #[test]
    fn counts_are_compact() {
        assert_eq!(count(950), "950");
        assert_eq!(count(50_000), "50.0k");
        assert_eq!(count(2_500_000), "2.50M");
    }

    #[test]
    fn software_adapter_produces_a_warning_line() {
        let p = Perf {
            adapter: Some(AdapterReport {
                name: "llvmpipe".into(),
                backend: "Vulkan",
                kind: "Software",
                software: true,
            }),
            ..Perf::default()
        };
        assert!(p
            .lines()
            .iter()
            .any(|l| l.warn && l.text.contains("software")));
    }
}
