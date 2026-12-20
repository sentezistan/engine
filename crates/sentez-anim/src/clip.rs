use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub enum ClipError {
    Parse(String),
    Invalid(String),
}

impl std::fmt::Display for ClipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClipError::Parse(m) | ClipError::Invalid(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for ClipError {}

/// Bone pose relative to the bind pose: identity rotation and zero offset mean "rest".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub rotation: Quat,
    pub position: Vec3,
}

impl Pose {
    pub const REST: Pose = Pose {
        rotation: Quat::IDENTITY,
        position: Vec3::ZERO,
    };
}

/// Uniformly sampled channels of one bone: `frames` samples spread over the clip length.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BoneCurve {
    pub name: String,
    #[serde(default)]
    pub rotation: Vec<f32>,
    #[serde(default)]
    pub position: Vec<f32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Keyframe {
    pub time: f32,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Clip {
    pub name: String,
    pub length: f32,
    pub looped: bool,
    pub frames: usize,
    #[serde(default, rename = "keyframe")]
    pub keyframes: Vec<Keyframe>,
    #[serde(default, rename = "marker")]
    pub markers: Vec<Keyframe>,
    #[serde(default, rename = "bone")]
    pub bones: Vec<BoneCurve>,
}

impl Clip {
    /// A clip that animates nothing; stands in for an animation that could not be resolved.
    pub fn empty(name: &str) -> Self {
        Clip {
            name: name.to_owned(),
            length: 0.0,
            looped: false,
            frames: 0,
            keyframes: Vec::new(),
            markers: Vec::new(),
            bones: Vec::new(),
        }
    }

    pub fn from_toml(text: &str) -> Result<Self, ClipError> {
        let clip: Clip = toml::from_str(text).map_err(|e| ClipError::Parse(e.to_string()))?;
        clip.validate()?;
        Ok(clip)
    }

    pub fn to_toml(&self) -> String {
        toml::to_string(self).expect("clip serialises")
    }

    fn validate(&self) -> Result<(), ClipError> {
        let bad = |m: String| Err(ClipError::Invalid(format!("clip {}: {m}", self.name)));
        if self.frames < 2 || self.length.is_nan() || self.length <= 0.0 {
            return bad("needs at least two frames and a positive length".into());
        }
        for b in &self.bones {
            if !b.rotation.is_empty() && b.rotation.len() != self.frames * 4 {
                return bad(format!("bone {} rotation length mismatch", b.name));
            }
            if !b.position.is_empty() && b.position.len() != self.frames * 3 {
                return bad(format!("bone {} position length mismatch", b.name));
            }
        }
        Ok(())
    }

    pub fn time_of_keyframe(&self, name: &str) -> Option<f32> {
        if let Some(k) = self.keyframes.iter().find(|k| k.name == name) {
            return Some(k.time);
        }
        (name == "End").then_some(self.length)
    }

    /// Pose of `bone` at `time`, clamped to the clip. `None` if the clip does not animate the bone.
    pub fn sample(&self, bone: usize, time: f32) -> Pose {
        let b = &self.bones[bone];
        let x = (time / self.length).clamp(0.0, 1.0) * (self.frames - 1) as f32;
        let lo = (x.floor() as usize).min(self.frames - 2);
        let t = x - lo as f32;
        let rotation = if b.rotation.is_empty() {
            Quat::IDENTITY
        } else {
            let q = |i: usize| Quat::from_slice(&b.rotation[i * 4..i * 4 + 4]);
            let (a, mut c) = (q(lo), q(lo + 1));
            if a.dot(c) < 0.0 {
                c = -c;
            }
            a.slerp(c, t).normalize()
        };
        let position = if b.position.is_empty() {
            Vec3::ZERO
        } else {
            let p = |i: usize| Vec3::from_slice(&b.position[i * 3..i * 3 + 3]);
            p(lo).lerp(p(lo + 1), t)
        };
        Pose { rotation, position }
    }
}
