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

mod pose;
mod properties;
use pose::write_bones;
use properties::{read_script_writes, sync_properties};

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
    animator::register(r);
    animation_track::register(r);
}

#[test]
fn animation_registry_routes_shared_and_track_methods() {
    let mut registry = Registry::default();
    register(&mut registry);
    for class in [n::Animator, n::Humanoid] {
        assert!(registry
            .lookup(&[class.to_owned()], "LoadAnimation")
            .is_some());
        assert!(registry
            .lookup(&[class.to_owned()], "GetPlayingAnimationTracks")
            .is_some());
    }
    assert!(registry
        .lookup(&[n::AnimationTrack.to_owned()], "Play")
        .is_some());
}
