//! Composite rectangular panels in disjoint cells before applying group opacity.
//! Textured and curved primitives retain their normal egui painting path.

use super::*;

#[derive(Clone, Copy)]
pub(super) struct Tint([f32; 4]);

impl Tint {
    pub(super) const WHITE: Self = Self([1.; 4]);

    pub(super) fn group(dm: &DataModel, id: InstanceId) -> Self {
        let rgb = dm
            .property(id, names::GroupColor3)
            .and_then(|v| v.as_color3())
            .map_or([1.; 3], |c| [c.r, c.g, c.b]);
        let alpha = 1.
            - dm.property(id, names::GroupTransparency)
                .and_then(|v| v.as_f64())
                .unwrap_or_default()
                .clamp(0., 1.) as f32;
        let [r, g, b] = rgb.map(|c| c.clamp(0., 1.) * alpha);
        Self([r, g, b, alpha])
    }

    fn multiply(self, other: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] * other.0[i]))
    }

    pub(super) fn apply(self, color: Color32) -> Color32 {
        if self.0 == Self::WHITE.0 {
            return color;
        }
        let bytes = color.to_array();
        let [r, g, b, a] = std::array::from_fn(|i| (f32::from(bytes[i]) * self.0[i]).round() as u8);
        Color32::from_rgba_premultiplied(r, g, b, a)
    }

    pub(super) fn for_element(dm: &DataModel, e: &Element) -> Self {
        e.groups
            .iter()
            .flat_map(|groups| groups.iter())
            .fold(Self::WHITE, |t, &id| t.multiply(Self::group(dm, id)))
    }

    pub(super) fn for_field(dm: &DataModel, id: InstanceId) -> Self {
        std::iter::successors(dm.parent(id), |&p| dm.parent(p))
            .filter(|&p| dm.is_a(p, names::CanvasGroup))
            .fold(Self::WHITE, |t, p| t.multiply(Self::group(dm, p)))
    }

    pub(super) fn translucent(self) -> bool {
        self.0[3] < 1.
    }
    pub(super) fn invisible(self) -> bool {
        self.0[3] == 0.
    }
}

fn over(top: Color32, bottom: Color32) -> Color32 {
    let remain = u16::from(u8::MAX - top.a());
    let channel = |a: u8, b: u8| {
        a.saturating_add(
            ((u16::from(b) * remain + u16::from(u8::MAX / 2)) / u16::from(u8::MAX)) as u8,
        )
    };
    Color32::from_rgba_premultiplied(
        channel(top.r(), bottom.r()),
        channel(top.g(), bottom.g()),
        channel(top.b(), bottom.b()),
        channel(top.a(), bottom.a()),
    )
}

enum Op {
    Begin(Tint),
    Fill(Rect, Color32),
    End,
}

#[derive(Default)]
struct Panels {
    outline: Vec<egui::Pos2>,
    ops: Vec<Op>,
    xs: Vec<f32>,
    ys: Vec<f32>,
}

impl Panels {
    fn collect(&mut self, dm: &DataModel, elements: &[Element], origin: egui::Vec2) -> Option<()> {
        let root = elements.first()?;
        if root.groups.as_deref()?.first() != Some(&root.id) || !root.masks.is_empty() {
            return None;
        }
        if root.radius.iter().any(|&radius| radius > 0.) {
            self.outline = rounded(screen_rect(root.rect, origin), root.radius);
        }
        let mut previous: &[InstanceId] = &[];
        for e in elements {
            if (e.id != root.id && e.radius.iter().any(|&radius| radius > 0.))
                || e.masks
                    .iter()
                    .any(|mask| mask.rect != root.rect || mask.radius != root.radius)
                || !(dm.is_a(e.id, names::Frame) || dm.is_a(e.id, names::CanvasGroup))
            {
                return None;
            }
            let path = e.groups.as_deref()?;
            let shared = previous
                .iter()
                .zip(path)
                .take_while(|(a, b)| a == b)
                .count();
            self.ops.extend((shared..previous.len()).map(|_| Op::End));
            self.ops.extend(
                path[shared..]
                    .iter()
                    .map(|&id| Op::Begin(Tint::group(dm, id))),
            );
            previous = path;
            let rect = screen_rect(e.rect, origin).intersect(screen_rect(e.clip, origin));
            let fill = background(dm, e.id);
            if rect.is_positive() && fill.a() > 0 {
                self.xs.extend([rect.left(), rect.right()]);
                self.ys.extend([rect.top(), rect.bottom()]);
                self.ops.push(Op::Fill(rect, fill));
            }
        }
        self.ops.extend(previous.iter().map(|_| Op::End));
        Some(())
    }

    fn paint(mut self, painter: &Painter) -> Option<()> {
        for axis in [&mut self.xs, &mut self.ys] {
            axis.sort_unstable_by(f32::total_cmp);
            axis.dedup();
        }
        // Bound work even for diagonal staircases of many overlapping panels.
        if self
            .xs
            .len()
            .saturating_mul(self.ys.len())
            .saturating_mul(self.ops.len())
            > sentez_dom::gui::canvas_work_limit()
        {
            return None;
        }
        let mut stack = Vec::new();
        let mut mesh = egui::Mesh::default();
        for x in self.xs.windows(2) {
            for y in self.ys.windows(2) {
                let cell = Rect::from_min_max(egui::pos2(x[0], y[0]), egui::pos2(x[1], y[1]));
                let mut pixel = Color32::TRANSPARENT;
                for op in &self.ops {
                    match *op {
                        Op::Begin(tint) => {
                            stack.push((pixel, tint));
                            pixel = Color32::TRANSPARENT;
                        }
                        Op::Fill(rect, color) => {
                            if rect.contains(cell.center()) {
                                pixel = over(color, pixel);
                            }
                        }
                        Op::End => {
                            let (under, tint) = stack.pop()?;
                            pixel = over(tint.apply(pixel), under);
                        }
                    }
                }
                if pixel.a() > 0 {
                    if self.outline.is_empty() || encloses(&self.outline, cell) {
                        mesh.add_colored_rect(cell, pixel);
                    } else {
                        let polygon = within(
                            vec![
                                cell.left_top(),
                                cell.right_top(),
                                cell.right_bottom(),
                                cell.left_bottom(),
                            ],
                            &self.outline,
                        );
                        let first = mesh.vertices.len() as u32;
                        for &point in &polygon {
                            mesh.colored_vertex(point, pixel);
                        }
                        for i in 2..polygon.len() as u32 {
                            mesh.add_triangle(first, first + i - 1, first + i);
                        }
                    }
                }
            }
        }
        if !mesh.indices.is_empty() {
            painter.add(egui::Shape::mesh(mesh));
        }
        Some(())
    }
}

fn composite(painter: &Painter, dm: &DataModel, elements: &[Element], origin: egui::Vec2) -> bool {
    let mut panels = Panels::default();
    panels
        .collect(dm, elements, origin)
        .and_then(|()| panels.paint(painter))
        .is_some()
}
pub(super) fn paint_batches<'a>(
    painter: &Painter,
    rect: Rect,
    dm: &DataModel,
    elements: &'a [Element],
    editing: Option<InstanceId>,
    bars: &mut Vec<&'a Element>,
) {
    let origin = rect.min.to_vec2();
    let mut remaining = elements;
    while let Some(first) = remaining.first() {
        let Some(groups) = &first.groups else {
            element(painter, origin, dm, first, editing, Tint::WHITE);
            if first.scroll.is_some() {
                bars.push(first);
            }
            remaining = &remaining[1..];
            continue;
        };
        let count = remaining
            .iter()
            .take_while(|e| e.groups.as_ref().is_some_and(|g| g[0] == groups[0]))
            .count();
        let (batch, rest) = remaining.split_at(count);
        remaining = rest;
        let outer = Tint::group(dm, groups[0]);
        if outer.invisible() {
            continue;
        }
        #[cfg(feature = "egui-gpu")]
        if (outer.0 != Tint::WHITE.0
            || batch
                .iter()
                .any(|e| e.groups.as_deref().is_some_and(|path| path.len() > 1)))
            && canvas_gpu::paint(painter, origin, dm, batch, editing)
        {
            continue;
        }
        bars.extend(batch.iter().filter(|e| e.scroll.is_some()));
        if batch.len() > 1
            && batch.iter().any(|e| {
                e.groups.as_ref().is_some_and(|g| g.last() == Some(&e.id))
                    && Tint::for_element(dm, e).translucent()
            })
            && composite(painter, dm, batch, origin)
        {
            continue;
        }
        for e in batch {
            element(painter, origin, dm, e, editing, Tint::for_element(dm, e));
        }
    }
}
