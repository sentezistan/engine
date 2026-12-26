//! WGSL has no includes, so each module is the concatenation of its building blocks.

const GLOBALS: &str = include_str!("shaders/globals.wgsl");
const INSTANCE: &str = include_str!("shaders/instance.wgsl");
const SHADOW: &str = include_str!("shaders/shadow.wgsl");
const ATMOSPHERE: &str = include_str!("shaders/atmosphere.wgsl");
const BINDINGS: &str = include_str!("shaders/bindings.wgsl");
const SKY: &str = include_str!("shaders/sky.wgsl");
const LIGHTING: &str = include_str!("shaders/lighting.wgsl");
const PART: &str = include_str!("shaders/part.wgsl");
const POST: &str = include_str!("shaders/post.wgsl");
const OUTLINE: &str = include_str!("shaders/outline.wgsl");
const AO: &str = include_str!("shaders/ao.wgsl");
const SURFACE: &str = include_str!("shaders/surface.wgsl");

pub fn shadow_source() -> String {
    [GLOBALS, INSTANCE, SHADOW].join("\n")
}

pub fn scene_source() -> String {
    [
        GLOBALS, INSTANCE, ATMOSPHERE, BINDINGS, SKY, LIGHTING, PART, OUTLINE,
    ]
    .join("\n")
}

/// Separate module: its texture sits in group 1, which the scene module uses for skinning.
pub fn surface_source() -> String {
    [GLOBALS, ATMOSPHERE, BINDINGS, SKY, LIGHTING, SURFACE].join("\n")
}

/// `multisampled` matches the scene depth attachment the pass reads.
pub fn ao_source(multisampled: bool) -> String {
    let source = [GLOBALS, AO].join("\n");
    if multisampled {
        source
    } else {
        source.replace("texture_depth_multisampled_2d", "texture_depth_2d")
    }
}

pub fn post_source() -> String {
    [GLOBALS, POST].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validate(name: &str, source: &str) {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(source)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"));
    }

    #[test]
    fn shadow_module_validates() {
        validate("shadow", &shadow_source());
    }

    #[test]
    fn scene_module_validates() {
        validate("scene", &scene_source());
    }

    #[test]
    fn surface_module_validates() {
        validate("surface", &surface_source());
    }

    #[test]
    fn occlusion_module_validates_for_both_sample_counts() {
        validate("ao", &ao_source(true));
        validate("ao-single", &ao_source(false));
    }

    #[test]
    fn post_module_validates() {
        validate("post", &post_source());
    }

    #[test]
    fn no_function_returns_an_array() {
        for (name, source) in [
            ("shadow", shadow_source()),
            ("scene", scene_source()),
            ("post", post_source()),
        ] {
            let module = naga::front::wgsl::parse_str(&source).unwrap();
            for f in module.functions.iter().map(|(_, f)| f) {
                if let Some(r) = &f.result {
                    assert!(
                        !matches!(module.types[r.ty].inner, naga::TypeInner::Array { .. }),
                        "{name}: {:?} returns an array, which the DX12 HLSL path rejects",
                        f.name
                    );
                }
            }
        }
    }

    #[test]
    fn shadow_module_has_the_skinned_entry_point() {
        let shadow = naga::front::wgsl::parse_str(&shadow_source()).unwrap();
        assert!(shadow
            .entry_points
            .iter()
            .any(|e| e.name == "vs_skin_shadow"));
    }

    #[test]
    fn entry_points_exist() {
        let scene = naga::front::wgsl::parse_str(&scene_source()).unwrap();
        let names: Vec<&str> = scene.entry_points.iter().map(|e| e.name.as_str()).collect();
        for n in [
            "vs_part", "fs_part", "vs_sky", "fs_sky", "vs_skin", "fs_skin",
        ] {
            assert!(names.contains(&n), "{n}");
        }
    }
}
