use crate::{
    malformed, normals, ImportContext, ImportError, ImportedModel, ImportedNode, Limits, Material,
    MeshData, ModelImporter, Names, Primitive, Texture, Trs,
};
use std::collections::HashMap;

const FORMAT: &str = "OBJ";

pub struct ObjImporter {
    pub limits: Limits,
    pub names: Names,
}

type Corner = (usize, Option<usize>, Option<usize>);

#[derive(Default)]
struct PrimBuilder {
    dedupe: HashMap<Corner, u32>,
    prim: Primitive,
    has_uv: bool,
    /// Vertices whose face corner named no normal.
    unlit: Vec<usize>,
}

struct Group {
    name: String,
    prims: Vec<(Option<usize>, PrimBuilder)>,
}

impl Group {
    fn builder(&mut self, material: Option<usize>) -> &mut PrimBuilder {
        let at = self.prims.iter().position(|(m, _)| *m == material);
        let at = at.unwrap_or_else(|| {
            self.prims.push((material, PrimBuilder::default()));
            self.prims.len() - 1
        });
        &mut self.prims[at].1
    }
}

/// Reads the first `N` numbers; extra ones such as `w` or vertex colours are ignored.
fn floats<const N: usize>(parts: &[&str], line: usize) -> Result<[f32; N], ImportError> {
    let mut out = [0.0; N];
    for (slot, text) in out.iter_mut().zip(parts) {
        *slot = text
            .parse()
            .ok()
            .filter(|v: &f32| v.is_finite())
            .ok_or_else(|| malformed(FORMAT, format!("line {line}: \"{text}\" is not a number")))?;
    }
    if parts.len() < N {
        return Err(malformed(FORMAT, format!("line {line}: too few numbers")));
    }
    Ok(out)
}

fn resolve(index: i64, len: usize, line: usize) -> Result<usize, ImportError> {
    let i = if index < 0 {
        len as i64 + index
    } else {
        index - 1
    };
    if index == 0 || i < 0 || i as usize >= len {
        return Err(malformed(
            FORMAT,
            format!("line {line}: index {index} is out of range"),
        ));
    }
    Ok(i as usize)
}

fn statement<'a>(raw: &'a str, continued: &'a mut String) -> Option<&'a str> {
    let raw = raw.split('#').next().unwrap_or("").trim();
    if let Some(head) = raw.strip_suffix('\\') {
        continued.push_str(head);
        continued.push(' ');
        return None;
    }
    if continued.is_empty() {
        return Some(raw);
    }
    continued.push_str(raw);
    Some(continued)
}

impl ModelImporter for ObjImporter {
    fn id(&self) -> &'static str {
        "obj"
    }

    fn dependencies(
        &self,
        reader: &mut dyn std::io::BufRead,
        ctx: &ImportContext,
    ) -> std::io::Result<std::collections::BTreeSet<String>> {
        let mut files = std::collections::BTreeSet::new();
        let mut continued = String::new();
        let mut line = String::new();
        loop {
            line.clear();
            if reader.read_line(&mut line)? == 0 {
                break;
            }
            let Some(raw) = statement(&line, &mut continued) else {
                continue;
            };
            let mut words = raw.split_whitespace();
            if words.next() == Some("mtllib") {
                for name in words {
                    if !files.insert(name.to_owned()) {
                        continue;
                    }
                    if let Some(data) = ctx.resolver.and_then(|resolve| resolve(name)) {
                        for row in String::from_utf8_lossy(&data).lines() {
                            let mut fields = row.split_whitespace();
                            if fields.next() == Some("map_Kd") {
                                if let Some(file) = fields.next_back() {
                                    files.insert(file.to_owned());
                                }
                            }
                        }
                    }
                }
            }
            continued.clear();
        }
        Ok(files)
    }

    fn import(&self, bytes: &[u8], ctx: &ImportContext) -> Result<ImportedModel, ImportError> {
        let text = std::str::from_utf8(bytes).map_err(|_| {
            malformed(
                FORMAT,
                sentez_types::text::get("import_obj_importer.file_is_not_utf"),
            )
        })?;
        let mut model = ImportedModel::default();
        let mut pos: Vec<[f32; 3]> = Vec::new();
        let mut uv: Vec<[f32; 2]> = Vec::new();
        let mut nor: Vec<[f32; 3]> = Vec::new();
        let mut groups = vec![Group {
            name: String::new(),
            prims: Vec::new(),
        }];
        let mut material_ids: HashMap<String, usize> = HashMap::new();
        let mut current_material = None;

        let mut continued = String::new();
        for (n, raw) in text.lines().enumerate() {
            let line = n + 1;
            let Some(raw) = statement(raw, &mut continued) else {
                continue;
            };
            let mut parts = raw.split_whitespace();
            let Some(key) = parts.next() else {
                continued.clear();
                continue;
            };
            let args: Vec<&str> = parts.collect();
            match key {
                "v" => {
                    pos.push(floats::<3>(&args, line)?);
                    if pos.len() > self.limits.max_vertices {
                        return Err(ImportError::LimitExceeded {
                            what: "vertices",
                            count: pos.len(),
                            limit: self.limits.max_vertices,
                        });
                    }
                }
                "vt" => {
                    let [u] = floats::<1>(&args, line)?;
                    let v = match args.get(1..) {
                        Some(rest) if !rest.is_empty() => floats::<1>(rest, line)?[0],
                        _ => 0.0,
                    };
                    uv.push([u, 1.0 - v]);
                }
                "vn" => nor.push(floats::<3>(&args, line)?),
                "o" | "g" => {
                    let name = args.join(" ");
                    if groups.last().is_some_and(|g| g.prims.is_empty()) {
                        groups.pop();
                    }
                    groups.push(Group {
                        name,
                        prims: Vec::new(),
                    });
                }
                "mtllib" => {
                    for file in &args {
                        if let Some(src) = ctx.resolver.and_then(|r| r(file)) {
                            parse_mtl(
                                &String::from_utf8_lossy(&src),
                                ctx,
                                &mut model,
                                &mut material_ids,
                            );
                        }
                    }
                }
                "usemtl" => {
                    let name = args.join(" ");
                    current_material =
                        Some(*material_ids.entry(name.clone()).or_insert_with(|| {
                            model.materials.push(default_material(&name));
                            model.materials.len() - 1
                        }));
                }
                "f" => {
                    if args.len() < 3 {
                        return Err(malformed(
                            FORMAT,
                            format!("line {line}: a face needs at least 3 vertices"),
                        ));
                    }
                    let mut corners = Vec::with_capacity(args.len());
                    for a in &args {
                        let mut f = a.split('/');
                        let mut idx = |len: usize| -> Result<Option<usize>, ImportError> {
                            match f.next() {
                                None | Some("") => Ok(None),
                                Some(s) => {
                                    let i = s.parse::<i64>().map_err(|_| {
                                        malformed(FORMAT, format!("line {line}: bad index \"{s}\""))
                                    })?;
                                    resolve(i, len, line).map(Some)
                                }
                            }
                        };
                        let v = idx(pos.len())?.ok_or_else(|| {
                            malformed(FORMAT, format!("line {line}: missing vertex index"))
                        })?;
                        corners.push((v, idx(uv.len())?, idx(nor.len())?));
                    }
                    let group = groups.last_mut().expect("always one group");
                    let b = group.builder(current_material);
                    let ids: Vec<u32> = corners
                        .iter()
                        .map(|c| b.corner(*c, &pos, &uv, &nor))
                        .collect();
                    for k in 1..ids.len() - 1 {
                        b.prim.indices.extend([ids[0], ids[k], ids[k + 1]]);
                    }
                }
                _ => {}
            }
            continued.clear();
        }

        for g in groups.into_iter().filter(|g| !g.prims.is_empty()) {
            let mut mesh = MeshData {
                name: g.name.clone(),
                primitives: Vec::new(),
            };
            for (material, mut b) in g.prims {
                if !b.unlit.is_empty() {
                    let smooth = normals::smooth(&b.prim.positions, &b.prim.indices);
                    for i in b.unlit {
                        b.prim.normals[i] = smooth[i];
                    }
                }
                if !b.has_uv {
                    b.prim.uvs.clear();
                }
                b.prim.material = material;
                mesh.primitives.push(b.prim);
            }
            let name = if g.name.is_empty() {
                self.names.mesh.clone()
            } else {
                g.name
            };
            mesh.name = name.clone();
            model.meshes.push(mesh);
            model.nodes.push(ImportedNode {
                name,
                parent: None,
                children: Vec::new(),
                local: Trs::IDENTITY,
                mesh: Some(model.meshes.len() - 1),
                skin: None,
            });
            model.roots.push(model.nodes.len() - 1);
        }
        if model.meshes.is_empty() {
            return Err(malformed(FORMAT, "file contains no faces"));
        }
        Ok(model)
    }
}

impl PrimBuilder {
    fn corner(&mut self, c: Corner, pos: &[[f32; 3]], uv: &[[f32; 2]], nor: &[[f32; 3]]) -> u32 {
        if let Some(&i) = self.dedupe.get(&c) {
            return i;
        }
        let i = self.prim.positions.len() as u32;
        self.prim.positions.push(pos[c.0]);
        self.has_uv |= c.1.is_some();
        if c.2.is_none() {
            self.unlit.push(i as usize);
        }
        self.prim.uvs.push(c.1.map_or([0.0; 2], |t| uv[t]));
        self.prim
            .normals
            .push(c.2.map_or([0.0, 1.0, 0.0], |n| nor[n]));
        self.dedupe.insert(c, i);
        i
    }
}

fn default_material(name: &str) -> Material {
    Material {
        name: name.to_string(),
        base_color: [1.0; 4],
        base_color_texture: None,
        normal_texture: None,
        metallic_roughness_texture: None,
        metallic: 0.0,
        roughness: 1.0,
    }
}

fn parse_mtl(
    text: &str,
    ctx: &ImportContext,
    model: &mut ImportedModel,
    ids: &mut HashMap<String, usize>,
) {
    let mut current: Option<usize> = None;
    for raw in text.lines() {
        let mut it = raw.split_whitespace();
        let (Some(key), rest) = (it.next(), it.collect::<Vec<_>>()) else {
            continue;
        };
        match key {
            "newmtl" => {
                let name = rest.join(" ");
                let id = *ids.entry(name.clone()).or_insert_with(|| {
                    model.materials.push(default_material(&name));
                    model.materials.len() - 1
                });
                current = Some(id);
            }
            "Kd" if rest.len() >= 3 => {
                if let (Some(m), Ok(r), Ok(g), Ok(b)) = (
                    current,
                    rest[0].parse::<f32>(),
                    rest[1].parse::<f32>(),
                    rest[2].parse::<f32>(),
                ) {
                    let a = model.materials[m].base_color[3];
                    model.materials[m].base_color = [r, g, b, a];
                }
            }
            "d" if !rest.is_empty() => {
                if let (Some(m), Ok(a)) = (current, rest[0].parse::<f32>()) {
                    model.materials[m].base_color[3] = a;
                }
            }
            "map_Kd" if !rest.is_empty() => {
                let file = rest.last().copied().unwrap_or("");
                if let (Some(m), Some(bytes)) = (current, ctx.resolver.and_then(|r| r(file))) {
                    let mime = if file
                        .to_ascii_lowercase()
                        .ends_with(sentez_types::text::get("import_obj_importer.png"))
                    {
                        sentez_types::text::get("import_obj_importer.image_png")
                    } else {
                        sentez_types::text::get("import_obj_importer.image_jpeg")
                    };
                    model.textures.push(Texture {
                        name: file.to_string(),
                        mime: mime.to_string(),
                        bytes,
                    });
                    model.materials[m].base_color_texture = Some(model.textures.len() - 1);
                }
            }
            _ => {}
        }
    }
}
