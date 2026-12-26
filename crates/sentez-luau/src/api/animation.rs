//! `Animator`, `Animation` and `AnimationTrack`: the bridge between `sentez-anim` and the DOM.
//! Each Animator owns one `sentez_anim::Animator`; tracks are parentless `AnimationTrack`
//! instances whose properties mirror the track state. `step` runs once per frame after physics.

use super::arguments::*;
use super::{ret, Registry};
use crate::instance::{instance_to_lua, InstanceRef};
use crate::log::LogKind;
use crate::shared::{RunMode, Shared};
use crate::signals::{self, LSignal};
use mlua::{Lua, MultiValue, Value};
use sentez_anim::{
    library, Animator, Clip, Pose, Priority, TrackConfig, TrackEvent, TrackId, SETTINGS,
};
use sentez_types::{
    glam::{Mat3, Quat},
    names as n, CFrame, EnumValue, InstanceId, Variant, Vector3,
};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
mod animator;
pub use animator::AnimatorState;
use animator::*;
mod animation_track;
use animation_track::*;

type R = mlua::Result<MultiValue>;

#[derive(Default)]
pub struct AnimationWorld {
    pub states: HashMap<InstanceId, AnimatorState>,
    /// Clips registered at run time, keyed by the `AnimationId` that resolves to them.
    pub clips: HashMap<String, Arc<Clip>>,
    animator_of: HashMap<InstanceId, InstanceId>,
}

/// The shortest decimal that round-trips the `f32`, so scripts see 0.2 rather than 0.20000000298.
fn decimal(v: f32) -> f64 {
    v.to_string().parse().unwrap_or(f64::from(v))
}

/// Mirrors every track's state into its instance's properties.
fn sync_properties(shared: &Rc<Shared>) {
    let world = shared.animation.borrow();
    let mut dm = shared.dm.borrow_mut();
    dm.untracked(|dm| {
        for state in world.states.values() {
            for (tid, inst) in &state.instance_of {
                let Some(t) = state.anim.track(*tid) else {
                    continue;
                };
                let set = |dm: &mut sentez_dom::DataModel, k: &str, v: Variant| {
                    if dm.property(*inst, k).as_ref() != Some(&v) {
                        let _ = dm.set_runtime_property(*inst, k, v);
                    }
                };
                set(dm, n::IsPlaying, Variant::Bool(t.is_playing()));
                set(
                    dm,
                    n::TimePosition,
                    Variant::Float(decimal(t.time_position())),
                );
                set(dm, n::Speed, Variant::Float(t.speed as f64));
                set(
                    dm,
                    n::WeightCurrent,
                    Variant::Float(decimal(t.weight_current())),
                );
                set(
                    dm,
                    n::WeightTarget,
                    Variant::Float(decimal(t.weight_target())),
                );
            }
        }
    });
}

/// Applies script writes to `Looped`, `Priority` and `TimePosition` before stepping.
fn read_script_writes(shared: &Rc<Shared>, state: &mut AnimatorState) {
    let dm = shared.dm.borrow();
    for (tid, inst) in &state.instance_of {
        let Some(t) = state.anim.track_mut(*tid) else {
            continue;
        };
        if let Some(Variant::Bool(b)) = dm.property(*inst, n::Looped) {
            t.looped = b;
        }
        if let Some(p) = dm
            .property(*inst, n::Priority)
            .and_then(|v| priority_of(shared, &v))
        {
            t.priority = p;
        }
        if let Some(Variant::Float(time)) = dm.property(*inst, n::TimePosition) {
            let time = time as f32;
            if state.seen_time.get(tid).is_none_or(|s| *s != time) && time != t.time_position() {
                t.set_time_position(time);
            }
        }
    }
}

fn character_model(shared: &Shared, animator: InstanceId) -> Option<InstanceId> {
    shared
        .dm
        .borrow()
        .find_first_ancestor_which_is_a(animator, n::Model)
}

fn to_cframe(p: &Pose) -> CFrame {
    CFrame {
        position: Vector3::from_glam(p.position),
        rotation: Mat3::from_quat(p.rotation),
    }
}

fn write_bones(shared: &Rc<Shared>, animator: InstanceId, state: &mut AnimatorState) {
    let poses = state.anim.evaluate();
    let Some(model) = character_model(shared, animator) else {
        return;
    };
    let mut dm = shared.dm.borrow_mut();
    let mut now = HashSet::new();
    for bone in dm.descendants(model) {
        if !dm.is_a(bone, n::Bone) {
            continue;
        }
        let Some(pose) = poses.get(dm.name(bone)) else {
            continue;
        };
        now.insert(bone);
        let _ = dm.set_property(bone, n::Transform, Variant::CFrame(to_cframe(pose)));
    }
    let rest = to_cframe(&Pose {
        rotation: Quat::IDENTITY,
        position: Default::default(),
    });
    for bone in state.written.difference(&now) {
        if dm.exists(*bone) {
            let _ = dm.set_property(*bone, n::Transform, Variant::CFrame(rest));
        }
    }
    state.written = now;
}

pub fn step(lua: &Lua, shared: &Rc<Shared>, dt: f64) {
    if shared.mode.get() == RunMode::Edit {
        return;
    }
    let animators: Vec<InstanceId> = shared.animation.borrow().states.keys().copied().collect();
    for animator in animators {
        if !shared.dm.borrow().exists(animator) {
            // Tracks are parentless, so nothing else would ever destroy them.
            let tracks: Vec<InstanceId> = {
                let mut world = shared.animation.borrow_mut();
                world.animator_of.retain(|_, a| *a != animator);
                let state = world.states.remove(&animator);
                state.map_or_else(Vec::new, |s| s.instance_of.values().copied().collect())
            };
            let mut dm = shared.dm.borrow_mut();
            for track in tracks {
                dm.destroy(track);
            }
            continue;
        }
        let (events, instances) = {
            let mut world = shared.animation.borrow_mut();
            let Some(state) = world.states.get_mut(&animator) else {
                continue;
            };
            read_script_writes(shared, state);
            let events = state.anim.step(dt as f32);
            write_bones(shared, animator, state);
            for tid in state.instance_of.keys() {
                if let Some(t) = state.anim.track(*tid) {
                    state.seen_time.insert(*tid, t.time_position());
                }
            }
            (events, state.instance_of.clone())
        };
        sync_properties(shared);
        for (tid, event) in events {
            if let Some(inst) = instances.get(&tid) {
                let _ = dispatch(lua, shared, *inst, event);
            }
        }
    }
}

pub fn register(r: &mut Registry) {
    r.method(n::Animator, "LoadAnimation", load_animation);
    r.method(n::Animator, "GetPlayingAnimationTracks", playing_tracks);
    r.method(n::Humanoid, "LoadAnimation", load_animation);
    r.method(n::Humanoid, "GetPlayingAnimationTracks", playing_tracks);
    r.method(n::AnimationTrack, "Play", play);
    r.method(n::AnimationTrack, "Stop", stop);
    r.method(n::AnimationTrack, "AdjustSpeed", adjust_speed);
    r.method(n::AnimationTrack, "AdjustWeight", adjust_weight);
    r.method(n::AnimationTrack, "GetTimeOfKeyframe", time_of_keyframe);
    r.method(n::AnimationTrack, "GetMarkerReachedSignal", marker_signal);
}
