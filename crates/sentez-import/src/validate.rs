use crate::{malformed, ImportError, ImportedModel, Limits};

const FORMAT: &str = "model";

/// Rejects models whose indices, joints, weights or animation targets would crash a consumer.
pub fn validate(model: &ImportedModel, limits: &Limits) -> Result<(), ImportError> {
    if model.nodes.len() > limits.max_nodes {
        return Err(ImportError::LimitExceeded {
            what: "nodes",
            count: model.nodes.len(),
            limit: limits.max_nodes,
        });
    }
    if model.vertex_count() > limits.max_vertices {
        return Err(ImportError::LimitExceeded {
            what: "vertices",
            count: model.vertex_count(),
            limit: limits.max_vertices,
        });
    }
    for (i, node) in model.nodes.iter().enumerate() {
        let refs_ok = node.mesh.is_none_or(|m| m < model.meshes.len())
            && node.skin.is_none_or(|s| s < model.skins.len())
            && node.parent.is_none_or(|p| p < model.nodes.len())
            && node.children.iter().all(|c| *c < model.nodes.len());
        if !refs_ok {
            return Err(malformed(
                FORMAT,
                format!("node {i} has an invalid reference"),
            ));
        }
    }
    if let Some(i) = node_on_parent_cycle(model) {
        return Err(malformed(FORMAT, format!("node {i} is its own ancestor")));
    }
    for mesh in &model.meshes {
        for p in &mesh.primitives {
            let n = p.positions.len();
            if p.indices.len() % 3 != 0 || p.indices.iter().any(|&i| i as usize >= n) {
                return Err(malformed(
                    FORMAT,
                    format!("mesh \"{}\" has an out-of-range index", mesh.name),
                ));
            }
            if p.normals.len() != n || (!p.uvs.is_empty() && p.uvs.len() != n) {
                return Err(malformed(
                    FORMAT,
                    format!("mesh \"{}\" has mismatched vertex attributes", mesh.name),
                ));
            }
            if p.positions.iter().flatten().any(|v| !v.is_finite()) {
                return Err(malformed(
                    FORMAT,
                    format!("mesh \"{}\" has non-finite positions", mesh.name),
                ));
            }
            if p.material.is_some_and(|m| m >= model.materials.len()) {
                return Err(malformed(
                    FORMAT,
                    format!("mesh \"{}\" uses a missing material", mesh.name),
                ));
            }
            if !p.joints.is_empty() && (p.joints.len() != n || p.weights.len() != n) {
                return Err(malformed(
                    FORMAT,
                    format!("mesh \"{}\" has mismatched skin attributes", mesh.name),
                ));
            }
        }
    }
    for skin in &model.skins {
        if skin.joints.len() != skin.inverse_bind.len()
            || skin.joints.iter().any(|j| *j >= model.nodes.len())
        {
            return Err(malformed(
                FORMAT,
                format!("skin \"{}\" is inconsistent", skin.name),
            ));
        }
        let max_joint = skin.joints.len();
        for mesh_node in model.nodes.iter().filter(|n| n.skin.is_some()) {
            let Some(mesh) = mesh_node.mesh else { continue };
            let bad = model.meshes[mesh]
                .primitives
                .iter()
                .any(|p| p.joints.iter().flatten().any(|&j| j as usize >= max_joint));
            if bad {
                return Err(malformed(
                    FORMAT,
                    "a vertex refers to a joint outside its skin",
                ));
            }
        }
    }
    for clip in &model.clips {
        for ch in &clip.channels {
            let width = if ch.interpolation == crate::Interpolation::CubicSpline {
                3
            } else {
                1
            };
            if ch.node >= model.nodes.len() || ch.values.len() != ch.times.len() * width {
                return Err(malformed(
                    FORMAT,
                    format!("animation \"{}\" has an inconsistent channel", clip.name),
                ));
            }
            if ch.times.windows(2).any(|w| w[1] < w[0]) {
                return Err(malformed(
                    FORMAT,
                    format!("animation \"{}\" has unsorted keyframes", clip.name),
                ));
            }
        }
    }
    Ok(())
}

/// World transforms walk parent links until a root, so every chain has to end.
fn node_on_parent_cycle(model: &ImportedModel) -> Option<usize> {
    let mut ends = vec![false; model.nodes.len()];
    let mut path = Vec::new();
    for start in 0..model.nodes.len() {
        let mut cur = Some(start);
        while let Some(node) = cur.filter(|&node| !ends[node]) {
            if path.len() == model.nodes.len() {
                return Some(node);
            }
            path.push(node);
            cur = model.nodes[node].parent;
        }
        for node in path.drain(..) {
            ends[node] = true;
        }
    }
    None
}
