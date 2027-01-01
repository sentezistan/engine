use crate::{
    malformed, normals, Channel, ChannelProperty, Clip, ImportContext, ImportError, ImportedModel,
    ImportedNode, Interpolation, Limits, Material, MeshData, ModelImporter, Names, Primitive, Skin,
    Texture, Trs,
};
use base64::Engine;
use glam::{Mat4, Quat, Vec3, Vec4};
use gltf::animation::util::ReadOutputs;
use std::collections::BTreeSet;
use std::io::{self, BufRead, Read};

const FORMAT: &str = "glTF";

pub struct GltfImporter {
    pub limits: Limits,
    pub names: Names,
}

#[derive(serde::Deserialize)]
struct Sources {
    #[serde(default)]
    buffers: Vec<Source>,
    #[serde(default)]
    images: Vec<Source>,
}

#[derive(serde::Deserialize)]
struct Source {
    uri: Option<String>,
}

fn word(input: &mut dyn BufRead) -> io::Result<u32> {
    let mut bytes = [0; std::mem::size_of::<u32>()];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

impl ModelImporter for GltfImporter {
    fn id(&self) -> &'static str {
        "gltf"
    }

    fn dependencies(
        &self,
        reader: &mut dyn BufRead,
        _: &ImportContext,
    ) -> io::Result<BTreeSet<String>> {
        // A GLB starts with a file header and a JSON chunk. Leave the BIN chunk unread.
        let sources: Sources = if reader.fill_buf()?.starts_with(b"glTF") {
            word(reader)?;
            if word(reader)? != 2 {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let _length = word(reader)?;
            let json_len = word(reader)?;
            if word(reader)? != u32::from_le_bytes(*b"JSON") {
                return Err(io::ErrorKind::InvalidData.into());
            }
            serde_json::from_reader(reader.take(json_len.into()))?
        } else {
            serde_json::from_reader(reader)?
        };
        sources
            .buffers
            .into_iter()
            .chain(sources.images)
            .filter_map(|source| source.uri)
            .filter(|uri| !uri.starts_with("data:"))
            .map(|uri| decode_path(&uri).map_err(io::Error::other))
            .collect()
    }

    fn import(&self, bytes: &[u8], ctx: &ImportContext) -> Result<ImportedModel, ImportError> {
        let gltf = gltf::Gltf::from_slice(bytes).map_err(|e| malformed(FORMAT, e))?;
        let doc = &gltf.document;
        if doc.nodes().len() > self.limits.max_nodes {
            return Err(ImportError::LimitExceeded {
                what: "nodes",
                count: doc.nodes().len(),
                limit: self.limits.max_nodes,
            });
        }
        let mut vertices = 0usize;
        let mut indices = 0usize;
        for source_mesh in doc.meshes() {
            for primitive in source_mesh.primitives() {
                if !supported(primitive.mode()) {
                    continue;
                }
                let count = primitive
                    .get(&gltf::Semantic::Positions)
                    .map_or(0, |a| a.count());
                vertices = vertices.saturating_add(count);
                let raw = primitive.indices().map_or(count, |a| a.count());
                let expanded = if primitive.mode() == gltf::mesh::Mode::Triangles {
                    raw
                } else {
                    raw.saturating_sub(2).saturating_mul(
                        std::mem::size_of::<glam::UVec3>() / std::mem::size_of::<u32>(),
                    )
                };
                indices = indices.saturating_add(expanded);
                for (count, limit) in [
                    (vertices, self.limits.max_vertices),
                    (indices, self.limits.index_limit()),
                ] {
                    if count > limit {
                        return Err(ImportError::LimitExceeded {
                            what: FORMAT,
                            count,
                            limit,
                        });
                    }
                }
            }
        }
        let buffers = load_buffers(doc, gltf.blob, ctx)?;
        let data = |b: gltf::Buffer| buffers.get(b.index()).map(Vec::as_slice);

        let mut model = ImportedModel::default();
        let mut texture_of_image = vec![None; doc.images().len()];
        let mut resolve =
            |source: Option<gltf::Texture<'_>>| -> Result<Option<usize>, ImportError> {
                let Some(source) = source else {
                    return Ok(None);
                };
                let image = source.source();
                let slot = &mut texture_of_image[image.index()];
                if slot.is_none() {
                    if let Some(t) = load_texture(&image, &buffers, ctx, &self.names)? {
                        *slot = Some(model.textures.len());
                        model.textures.push(t);
                    }
                }
                Ok(*slot)
            };
        for m in doc.materials() {
            let pbr = m.pbr_metallic_roughness();
            model.materials.push(Material {
                name: m.name().unwrap_or(&self.names.material).to_string(),
                base_color: pbr.base_color_factor(),
                base_color_texture: resolve(pbr.base_color_texture().map(|t| t.texture()))?,
                normal_texture: resolve(m.normal_texture().map(|t| t.texture()))?,
                metallic_roughness_texture: resolve(
                    pbr.metallic_roughness_texture().map(|t| t.texture()),
                )?,
                metallic: pbr.metallic_factor(),
                roughness: pbr.roughness_factor(),
            });
        }

        for mesh in doc.meshes() {
            let mut out = MeshData {
                name: mesh.name().unwrap_or(&self.names.mesh).to_string(),
                primitives: Vec::new(),
            };
            for prim in mesh.primitives() {
                if let Some(p) = read_primitive(&prim, &data)? {
                    out.primitives.push(p);
                }
            }
            model.meshes.push(out);
        }

        for (i, node) in doc.nodes().enumerate() {
            let (translation, rotation, scale) = node.transform().decomposed();
            model.nodes.push(ImportedNode {
                name: node
                    .name()
                    .map_or_else(|| format!("{}{i}", self.names.node_prefix), str::to_string),
                parent: None,
                children: node.children().map(|c| c.index()).collect(),
                local: Trs {
                    translation: Vec3::from(translation),
                    rotation: Quat::from_array(rotation).normalize(),
                    scale: Vec3::from(scale),
                },
                mesh: node.mesh().map(|m| m.index()),
                skin: node.skin().map(|s| s.index()),
            });
        }
        for i in 0..model.nodes.len() {
            for c in model.nodes[i].children.clone() {
                if model.nodes[c].parent.replace(i).is_some() {
                    return Err(malformed(FORMAT, format!("node {c} has two parents")));
                }
            }
        }
        model.roots = match doc.default_scene().or_else(|| doc.scenes().next()) {
            Some(scene) => scene.nodes().map(|n| n.index()).collect(),
            None => (0..model.nodes.len())
                .filter(|&i| model.nodes[i].parent.is_none())
                .collect(),
        };

        for skin in doc.skins() {
            let joints: Vec<usize> = skin.joints().map(|j| j.index()).collect();
            let inverse_bind = skin
                .reader(data)
                .read_inverse_bind_matrices()
                .map(|it| it.map(|m| Mat4::from_cols_array_2d(&m)).collect())
                .unwrap_or_else(|| vec![Mat4::IDENTITY; joints.len()]);
            model.skins.push(Skin {
                name: skin.name().unwrap_or(&self.names.skin).to_string(),
                joints,
                inverse_bind,
                skeleton_root: skin.skeleton().map(|n| n.index()),
            });
        }

        for anim in doc.animations() {
            model.clips.push(read_clip(&anim, &data, &self.names)?);
        }
        Ok(model)
    }
}

fn supported(mode: gltf::mesh::Mode) -> bool {
    use gltf::mesh::Mode;
    matches!(
        mode,
        Mode::Triangles | Mode::TriangleStrip | Mode::TriangleFan
    )
}

fn read_primitive<'s>(
    prim: &gltf::Primitive,
    data: &impl for<'b> Fn(gltf::Buffer<'b>) -> Option<&'s [u8]>,
) -> Result<Option<Primitive>, ImportError> {
    use gltf::mesh::Mode;
    if !supported(prim.mode()) {
        return Ok(None);
    }
    let reader = prim.reader(data);
    let positions: Vec<[f32; 3]> = reader
        .read_positions()
        .ok_or_else(|| {
            malformed(
                FORMAT,
                sentez_types::text::get("import_gltf_importer.a_mesh_primitive_has"),
            )
        })?
        .collect();
    let raw: Vec<u32> = match reader.read_indices() {
        Some(i) => i.into_u32().collect(),
        None => (0..positions.len() as u32).collect(),
    };
    let indices = match prim.mode() {
        Mode::TriangleStrip => raw
            .windows(3)
            .enumerate()
            .flat_map(|(i, w)| {
                if i % 2 == 0 {
                    [w[0], w[1], w[2]]
                } else {
                    [w[1], w[0], w[2]]
                }
            })
            .collect(),
        Mode::TriangleFan => raw
            .windows(2)
            .skip(1)
            .flat_map(|w| [raw[0], w[0], w[1]])
            .collect(),
        _ => raw,
    };
    let normals = match reader.read_normals() {
        Some(n) => n.collect(),
        None => normals::smooth(&positions, &indices),
    };
    let material = prim.material();
    let pbr = material.pbr_metallic_roughness();
    let uv_set = pbr
        .base_color_texture()
        .map(|t| t.tex_coord())
        .or_else(|| material.normal_texture().map(|t| t.tex_coord()))
        .or_else(|| pbr.metallic_roughness_texture().map(|t| t.tex_coord()))
        .unwrap_or_default();
    let uvs = reader
        .read_tex_coords(uv_set)
        .or_else(|| (uv_set != 0).then(|| reader.read_tex_coords(0)).flatten())
        .map(|t| t.into_f32().collect())
        .unwrap_or_default();
    let joints: Vec<[u16; 4]> = reader
        .read_joints(0)
        .map(|j| j.into_u16().collect())
        .unwrap_or_default();
    let mut weights: Vec<[f32; 4]> = reader
        .read_weights(0)
        .map(|w| w.into_f32().collect())
        .unwrap_or_default();
    for w in &mut weights {
        let sum: f32 = w.iter().sum();
        if sum > 0.0 && (sum - 1.0).abs() > 1e-4 {
            w.iter_mut().for_each(|x| *x /= sum);
        }
    }
    Ok(Some(Primitive {
        positions,
        normals,
        uvs,
        indices,
        joints,
        weights,
        material: prim.material().index(),
    }))
}

fn read_clip<'s>(
    anim: &gltf::Animation,
    data: &impl for<'b> Fn(gltf::Buffer<'b>) -> Option<&'s [u8]>,
    names: &Names,
) -> Result<Clip, ImportError> {
    let mut clip = Clip {
        name: anim.name().unwrap_or(&names.animation).to_string(),
        duration: 0.0,
        channels: Vec::new(),
    };
    for ch in anim.channels() {
        let reader = ch.reader(data);
        let Some(times) = reader.read_inputs().map(|i| i.collect::<Vec<f32>>()) else {
            continue;
        };
        let (property, values): (ChannelProperty, Vec<Vec4>) = match reader.read_outputs() {
            Some(ReadOutputs::Translations(t)) => (
                ChannelProperty::Translation,
                t.map(|v| Vec3::from(v).extend(0.0)).collect(),
            ),
            Some(ReadOutputs::Scales(s)) => (
                ChannelProperty::Scale,
                s.map(|v| Vec3::from(v).extend(0.0)).collect(),
            ),
            Some(ReadOutputs::Rotations(r)) => (
                ChannelProperty::Rotation,
                r.into_f32().map(Vec4::from).collect(),
            ),
            _ => continue,
        };
        clip.duration = clip.duration.max(times.last().copied().unwrap_or(0.0));
        clip.channels.push(Channel {
            node: ch.target().node().index(),
            property,
            interpolation: match ch.sampler().interpolation() {
                gltf::animation::Interpolation::Step => Interpolation::Step,
                gltf::animation::Interpolation::Linear => Interpolation::Linear,
                gltf::animation::Interpolation::CubicSpline => Interpolation::CubicSpline,
            },
            times,
            values,
        });
    }
    Ok(clip)
}

fn decode_data_uri(uri: &str) -> Option<Vec<u8>> {
    let (_, payload) = uri.strip_prefix("data:")?.split_once(";base64,")?;
    base64::engine::general_purpose::STANDARD
        .decode(payload)
        .ok()
}

fn decode_path(uri: &str) -> Result<String, ImportError> {
    let mut bytes = uri.bytes();
    let mut path = Vec::with_capacity(uri.len());
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let mut hex = || {
                bytes
                    .next()
                    .and_then(|b| char::from(b).to_digit(16))
                    .ok_or_else(|| {
                        malformed(
                            FORMAT,
                            sentez_types::text::get("import_gltf_importer.invalid_escape"),
                        )
                    })
            };
            path.push((hex()? * 16 + hex()?) as u8);
        } else {
            path.push(byte);
        }
    }
    String::from_utf8(path).map_err(|e| malformed(FORMAT, e))
}

#[test]
fn external_names_decode_utf8_once() {
    assert_eq!(
        decode_path("a%20%23%C3%A7%2520.png").unwrap(),
        "a #\u{e7}%20.png"
    );
    assert!(decode_path("bad%2").is_err());
}

fn external(uri: &str, ctx: &ImportContext) -> Result<Vec<u8>, ImportError> {
    if let Some(bytes) = decode_data_uri(uri) {
        return Ok(bytes);
    }
    if uri.starts_with("data:") {
        return Err(malformed(
            FORMAT,
            sentez_types::text::get("import_gltf_importer.unsupported_data_uri"),
        ));
    }
    let name = decode_path(uri)?;
    ctx.resolver
        .and_then(|r| r(&name))
        .ok_or(ImportError::MissingResource(name))
}

fn load_buffers(
    doc: &gltf::Document,
    mut blob: Option<Vec<u8>>,
    ctx: &ImportContext,
) -> Result<Vec<Vec<u8>>, ImportError> {
    doc.buffers()
        .map(|b| {
            let bytes = match b.source() {
                gltf::buffer::Source::Bin => blob.take().ok_or_else(|| {
                    malformed(
                        FORMAT,
                        sentez_types::text::get("import_gltf_importer.missing_glb_binary_chunk"),
                    )
                })?,
                gltf::buffer::Source::Uri(uri) => external(uri, ctx)?,
            };
            if bytes.len() < b.length() {
                return Err(malformed(FORMAT, "a buffer is shorter than declared"));
            }
            Ok(bytes)
        })
        .collect()
}

fn load_texture(
    image: &gltf::Image,
    buffers: &[Vec<u8>],
    ctx: &ImportContext,
    names: &Names,
) -> Result<Option<Texture>, ImportError> {
    let (bytes, mime) = match image.source() {
        gltf::image::Source::View { view, mime_type } => {
            let buf = &buffers[view.buffer().index()];
            let range = view.offset()..view.offset().saturating_add(view.length());
            let slice = buf
                .get(range)
                .ok_or_else(|| malformed(FORMAT, "an image view is out of range"))?;
            (slice.to_vec(), mime_type.to_string())
        }
        gltf::image::Source::Uri { uri, mime_type } => {
            let mime = mime_type.map_or_else(
                || {
                    if uri.ends_with(sentez_types::text::get("import_gltf_importer.png")) {
                        sentez_types::text::get("import_gltf_importer.image_png")
                    } else {
                        sentez_types::text::get("import_gltf_importer.image_jpeg")
                    }
                    .to_string()
                },
                str::to_string,
            );
            match external(uri, ctx) {
                Ok(b) => (b, mime),
                Err(ImportError::MissingResource(_)) => return Ok(None),
                Err(e) => return Err(e),
            }
        }
    };
    Ok(Some(Texture {
        name: image.name().unwrap_or(&names.texture).to_string(),
        mime,
        bytes,
    }))
}
