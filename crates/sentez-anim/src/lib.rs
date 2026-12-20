//! Animation core: native clips, the AnimationTrack state machine and per-bone priority blending.
//! Pure data and maths; it knows nothing about the DataModel, Luau or rendering.

mod animator;
mod clip;
mod priority;
mod settings;
mod track;

pub use animator::{Animator, TrackId};
pub use clip::{BoneCurve, Clip, ClipError, Keyframe, Pose};
pub use priority::Priority;
pub use track::{Track, TrackConfig, TrackEvent};

#[cfg(test)]
mod tests;
