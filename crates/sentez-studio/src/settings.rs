//! Render settings the editor persists between sessions: quality level, MSAA clamp, shadow map
//! size, render scale, vsync, FPS limit and the wgpu backend choice. Defaults come from
//! `data/config/engine/render_quality.toml` (quality levels) and `data/config/engine/adapters.toml` (backend
//! preference), so nothing here hard-codes a look.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RenderSettings {
    /// Quality level name (`Low` / `Medium` / `High` / `Ultra`).
    pub quality: String,
    /// `Auto` or one of the level names; `Auto` keeps the adapter's maximum.
    pub msaa: String,
    /// `Auto` or 1024 / 2048 / 4096.
    pub shadow_map: String,
    pub render_scale: f32,
    pub dynamic_resolution: bool,
    pub vsync: bool,
    /// 0 = uncapped.
    pub max_fps: u32,
    /// `Auto`, `Dx12`, `Vulkan`, `Metal` or `Gl`; read at start-up.
    pub backend: String,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            quality: "Auto".into(),
            msaa: "Auto".into(),
            shadow_map: "Auto".into(),
            render_scale: 1.0,
            dynamic_resolution: true,
            vsync: true,
            max_fps: 0,
            backend: "Auto".into(),
        }
    }
}

impl RenderSettings {
    pub fn path() -> Option<PathBuf> {
        let base = std::env::var_os("SENTEZ_CONFIG_DIR")
            .map(PathBuf::from)
            .or_else(dirs_config);
        base.map(|d| d.join(sentez_types::text::get("studio_settings.render_toml")))
    }

    pub fn load() -> Self {
        load_file(Self::path(), None)
    }
    pub fn load_report(s: &EditorSession) -> Self {
        load_file(Self::path(), Some(s))
    }
    pub fn save(&self) -> std::io::Result<()> {
        save_file(Self::path(), self)
    }
    /// Level name to hand to the renderer; `Auto` picks by adapter class.
    pub fn level_name(&self, software: bool) -> &str {
        if self.quality != "Auto" {
            return &self.quality;
        }
        if software {
            "Low"
        } else {
            "High"
        }
    }

    /// The quality level with this session's shadow-map and MSAA choices applied.
    pub fn level(
        &self,
        base: &sentez_render::gpu::QualityLevel,
        software: bool,
    ) -> sentez_render::gpu::QualityLevel {
        let mut level = sentez_render::gpu::level(self.level_name(software))
            .unwrap_or(base)
            .clone();
        let labels = crate::config::settings_labels();
        if labels.shadow_map.choices.contains(&self.shadow_map) {
            level.shadow_map = self.shadow_map.parse().unwrap_or(level.shadow_map);
        }
        match self.msaa.as_str() {
            "Off" | "1" => level.msaa = 1,
            choice if labels.msaa.choices.contains(&self.msaa) => {
                if let Some(samples) = choice.strip_suffix('x') {
                    level.msaa = samples.parse().unwrap_or(level.msaa);
                }
            }
            _ => {}
        }
        level
    }

    /// Backend bitmask for the wgpu instance; `Auto` lets wgpu rank them.
    pub fn backends(&self) -> Option<wgpu::Backends> {
        match self.backend.as_str() {
            "Dx12" => Some(wgpu::Backends::DX12),
            "Vulkan" => Some(wgpu::Backends::VULKAN),
            "Metal" => Some(wgpu::Backends::METAL),
            "Gl" => Some(wgpu::Backends::GL),
            _ => None,
        }
    }

    pub fn frame_interval(&self) -> Option<std::time::Duration> {
        (self.max_fps > 0)
            .then(|| std::time::Duration::from_nanos(1_000_000_000 / u64::from(self.max_fps)))
    }
}

fn dirs_config() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    let base = PathBuf::from(home);
    Some(if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or(base)
            .join(sentez_types::text::get("studio_settings.sentez"))
    } else if cfg!(target_os = "macos") {
        base.join(sentez_types::text::get(
            "studio_settings.library_application_support_sentez",
        ))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| base.join(".config"))
            .join("sentez")
    })
}

use crate::config::settings_labels;
use crate::session::EditorSession;
use serde::de::DeserializeOwned;
use std::io::{self, ErrorKind, Write};
use std::path::Path;

fn missing_dir() -> io::Error {
    io::Error::new(
        ErrorKind::NotFound,
        settings_labels().missing_config.clone(),
    )
}
fn backup(path: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
    let mut dest = path.with_extension(&settings_labels().backup_extension);
    loop {
        match std::fs::File::create_new(&dest) {
            Ok(mut f) => {
                f.write_all(bytes)?;
                f.sync_all()?;
                return Ok(dest);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                if std::fs::read(&dest).is_ok_and(|old| old == bytes) {
                    return Ok(dest);
                }
                dest.as_mut_os_string()
                    .push(&settings_labels().backup_extension);
            }
            Err(e) => return Err(e),
        }
    }
}
fn parse<T: DeserializeOwned>(bytes: &[u8]) -> io::Result<T> {
    let text = std::str::from_utf8(bytes).map_err(io::Error::other)?;
    toml::from_str(text).map_err(io::Error::other)
}
pub(crate) fn load_file<T: DeserializeOwned + Default>(
    path: Option<PathBuf>,
    session: Option<&EditorSession>,
) -> T {
    let Some(path) = path else {
        if let Some(s) = session {
            s.error(missing_dir().to_string());
        }
        return T::default();
    };
    match std::fs::read(&path) {
        Ok(bytes) => match parse(&bytes) {
            Ok(value) => return value,
            Err(err) => {
                if let Some(s) = session {
                    let outcome = match backup(&path, &bytes) {
                        Ok(dest) => dest.display().to_string(),
                        Err(e) => e.to_string(),
                    };
                    s.error(format!("{}: {err} ({outcome})", path.display()));
                }
            }
        },
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => {
            if let Some(s) = session {
                s.error(format!("{}: {e}", path.display()));
            }
        }
    }
    T::default()
}
pub(crate) fn save_file<T: Serialize + DeserializeOwned>(
    path: Option<PathBuf>,
    value: &T,
) -> io::Result<()> {
    let path = path.ok_or_else(missing_dir)?;
    let text = toml::to_string_pretty(value).map_err(io::Error::other)?;
    match std::fs::read(&path) {
        Ok(bytes) => {
            if path.metadata()?.permissions().readonly() {
                return Err(ErrorKind::PermissionDenied.into());
            }
            if parse::<T>(&bytes).is_err() {
                backup(&path, &bytes)?;
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, text)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_the_adapter() {
        let s = RenderSettings::default();
        assert_eq!(s.level_name(false), "High");
        assert_eq!(s.level_name(true), "Low");
        let explicit = RenderSettings {
            quality: "Ultra".into(),
            ..RenderSettings::default()
        };
        assert_eq!(explicit.level_name(true), "Ultra");
    }

    #[test]
    fn overrides_replace_the_level_values() {
        let base = sentez_render::gpu::default_level();
        let s = RenderSettings {
            shadow_map: "4096".into(),
            msaa: "Off".into(),
            ..RenderSettings::default()
        };
        let level = s.level(base, false);
        assert_eq!(level.shadow_map, 4096);
        assert_eq!(level.msaa, 1);
        let auto = RenderSettings::default().level(base, false);
        assert_eq!(auto.shadow_map, base.shadow_map);
        assert_eq!(auto.msaa, base.msaa);
    }

    #[test]
    fn settings_round_trip_through_toml() {
        let s = RenderSettings {
            quality: "Medium".into(),
            max_fps: 60,
            vsync: false,
            ..RenderSettings::default()
        };
        let text = toml::to_string_pretty(&s).unwrap();
        let back: RenderSettings = toml::from_str(&text).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn fps_limit_becomes_a_frame_interval() {
        let s = RenderSettings {
            max_fps: 30,
            ..RenderSettings::default()
        };
        assert_eq!(
            s.frame_interval(),
            Some(std::time::Duration::from_nanos(33_333_333))
        );
        let s = RenderSettings {
            max_fps: 60,
            ..RenderSettings::default()
        };
        assert_eq!(
            s.frame_interval(),
            Some(std::time::Duration::from_nanos(16_666_666))
        );
        assert_eq!(RenderSettings::default().frame_interval(), None);
    }

    #[test]
    fn backend_choice_maps_to_a_mask() {
        let b = |v: &str| {
            RenderSettings {
                backend: v.into(),
                ..RenderSettings::default()
            }
            .backends()
        };
        assert_eq!(b("Auto"), None);
        assert_eq!(b("Dx12"), Some(wgpu::Backends::DX12));
        assert_eq!(b("Vulkan"), Some(wgpu::Backends::VULKAN));
    }
}

#[test]
fn prefs_backup() {
    let s = crate::session::EditorSession::new();
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("render.toml");
    let load = || load_file::<RenderSettings>(Some(p.clone()), Some(&s));
    assert_eq!(load(), RenderSettings::default());
    assert!(s.log.lines().is_empty());
    std::fs::write(&p, b"broken = [").unwrap();
    assert_eq!(load(), RenderSettings::default());
    assert!(s.log.lines().iter().any(|l| l.text.contains("render.toml")));
    let old = p.with_extension("toml.bak");
    assert_eq!(std::fs::read(&old).unwrap(), b"broken = [");
    std::fs::write(&p, b"bad = {").unwrap();
    load();
    assert_eq!(std::fs::read(&old).unwrap(), b"broken = [");
    assert!(std::fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .any(|f| f.path() != p && std::fs::read(f.path()).unwrap() == b"bad = {"));
}
#[test]
fn prefs_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("studio.toml");
    std::fs::write(&p, "step = 0.25").unwrap();
    let mut perms = p.metadata().unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&p, perms).unwrap();
    let mut s = crate::session::EditorSession::new();
    let mut prefs = load_file::<crate::studio_settings::Preferences>(Some(p.clone()), Some(&s));
    prefs.apply(&mut s);
    assert_eq!(s.snap.move_step, 0.25);
    assert!(save_file(Some(p.clone()), &prefs).is_err());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "step = 0.25");
}
#[test]
fn prefs_no_dir() {
    let s = crate::session::EditorSession::new();
    let p = load_file::<RenderSettings>(None, Some(&s));
    assert!(!s.log.lines().is_empty());
    assert!(save_file(None, &p).is_err());
}

#[test]
fn auto_on_software_uses_the_entire_low_preset() {
    let settings = RenderSettings::default();
    let actual = settings.level(sentez_render::gpu::default_level(), true);
    assert_eq!(&actual, sentez_render::gpu::level("Low").unwrap());
}
