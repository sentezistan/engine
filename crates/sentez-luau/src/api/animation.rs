//! `Animator`, `Animation` and `AnimationTrack`: the bridge between `sentez-anim` and the DOM.
//! Each Animator owns one `sentez_anim::Animator`; tracks are parentless `AnimationTrack`
//! instances whose properties mirror the track state. `step` runs once per frame after physics.

use super::args::*;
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

type R = mlua::Result<MultiValue>;

#[derive(Default)]
pub struct AnimatorState {
    anim: Animator,
    instance_of: HashMap<TrackId, InstanceId>,
    track_of: HashMap<InstanceId, TrackId>,
    written: HashSet<InstanceId>,
    seen_time: HashMap<TrackId, f32>,
}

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

fn priority_value(shared: &Shared, p: Priority) -> Variant {
    let name = &SETTINGS.library.priority_enum;
    let value = shared
        .db
        .enum_info(name)
        .and_then(|e| e.by_name(p.name()))
        .map_or(0, |i| i.value);
    Variant::Enum(EnumValue::new(name.clone(), value))
}

fn priority_of(shared: &Shared, v: &Variant) -> Option<Priority> {
    let Variant::Enum(e) = v else { return None };
    let info = shared.db.enum_info(&e.enum_name)?;
    let item = info.items.iter().find(|i| i.value == e.value)?;
    Priority::from_name(&item.name)
}

fn animation_id(shared: &Shared, animation: InstanceId) -> String {
    match shared.dm.borrow().property(animation, n::AnimationId) {
        Some(Variant::Content(s) | Variant::String(s)) => s,
        _ => String::new(),
    }
}

fn load_track(
    shared: &Rc<Shared>,
    animator: InstanceId,
    animation: InstanceId,
) -> mlua::Result<InstanceId> {
    let id = animation_id(shared, animation);
    let known = shared.animation.borrow().clips.get(&id).cloned();
    let clip = known.or_else(|| library::resolve(&id)).unwrap_or_else(|| {
        shared.log(
            LogKind::Warning,
            SETTINGS.library.unknown_id_warning.replace("{id}", &id),
        );
        Arc::new(Clip::empty(&id))
    });
    let priority =
        Priority::from_name(&SETTINGS.library.default_priority).unwrap_or(Priority::Core);
    let looped = clip.looped;
    let length = clip.length;
    let track = {
        let mut dm = shared.dm.borrow_mut();
        dm.create_unchecked(n::AnimationTrack)
            .map_err(|e| mlua::Error::runtime(e.to_string()))?
    };
    {
        let mut world = shared.animation.borrow_mut();
        let state = world.states.entry(animator).or_default();
        let tid = state.anim.load(clip, TrackConfig { looped, priority });
        state.instance_of.insert(tid, track);
        state.track_of.insert(track, tid);
        world.animator_of.insert(track, animator);
    }
    let mut dm = shared.dm.borrow_mut();
    dm.untracked(|dm| {
        let _ = dm.set_runtime_property(track, n::Animation, Variant::Ref(Some(animation)));
        let _ = dm.set_runtime_property(track, n::Length, Variant::Float(decimal(length)));
        let _ = dm.set_property(track, n::Looped, Variant::Bool(looped));
        let _ = dm.set_property(track, n::Priority, priority_value(shared, priority));
    });
    Ok(track)
}

fn animator_of_humanoid(shared: &Rc<Shared>, humanoid: InstanceId) -> mlua::Result<InstanceId> {
    let mut dm = shared.dm.borrow_mut();
    if let Some(a) = dm.find_first_child_of_class(humanoid, n::Animator) {
        return Ok(a);
    }
    let a = dm
        .create_unchecked(n::Animator)
        .map_err(|e| mlua::Error::runtime(e.to_string()))?;
    let _ = dm.set_parent(a, Some(humanoid));
    Ok(a)
}

fn load_animation(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let animation = instance(&args, 0, "LoadAnimation")?;
    let animator = if shared_is_a(this, n::Humanoid) {
        animator_of_humanoid(&this.shared, this.id)?
    } else {
        this.id
    };
    let track = load_track(&this.shared, animator, animation)?;
    ret(lua, instance_to_lua(lua, &this.shared, track)?)
}

fn shared_is_a(this: &InstanceRef, class: &str) -> bool {
    this.shared.dm.borrow().is_a(this.id, class)
}

fn playing_tracks(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let animator = if shared_is_a(this, n::Humanoid) {
        this.shared
            .dm
            .borrow()
            .find_first_child_of_class(this.id, n::Animator)
    } else {
        Some(this.id)
    };
    let list = lua.create_table()?;
    if let Some(a) = animator {
        let world = this.shared.animation.borrow();
        if let Some(state) = world.states.get(&a) {
            for tid in state.anim.listed() {
                if let Some(inst) = state.instance_of.get(&tid) {
                    list.push(instance_to_lua(lua, &this.shared, *inst)?)?;
                }
            }
        }
    }
    ret(lua, list)
}

fn with_track<T>(
    this: &InstanceRef,
    f: impl FnOnce(&mut sentez_anim::Track, &mut Vec<TrackEvent>) -> T,
) -> mlua::Result<(T, Vec<TrackEvent>)> {
    let mut world = this.shared.animation.borrow_mut();
    let animator = *world
        .animator_of
        .get(&this.id)
        .ok_or_else(|| mlua::Error::runtime(SETTINGS.library.not_loaded_error.clone()))?;
    let state = world
        .states
        .get_mut(&animator)
        .ok_or_else(|| mlua::Error::runtime(SETTINGS.library.not_loaded_error.clone()))?;
    let tid = state.track_of[&this.id];
    let track = state
        .anim
        .track_mut(tid)
        .ok_or_else(|| mlua::Error::runtime(SETTINGS.library.not_loaded_error.clone()))?;
    let mut events = Vec::new();
    let out = f(track, &mut events);
    Ok((out, events))
}

fn dispatch(
    lua: &Lua,
    shared: &Rc<Shared>,
    track: InstanceId,
    event: TrackEvent,
) -> mlua::Result<()> {
    let lib = &SETTINGS.library;
    let (name, args): (String, MultiValue) = match event {
        TrackEvent::Keyframe(k) => (
            lib.keyframe_event.clone(),
            MultiValue::from_iter([Value::String(lua.create_string(&k)?)]),
        ),
        TrackEvent::Marker(m) => (
            format!("{}{m}", lib.marker_prefix),
            MultiValue::from_iter([Value::String(lua.create_string("")?)]),
        ),
        TrackEvent::DidLoop => (lib.did_loop_event.clone(), MultiValue::new()),
        TrackEvent::Stopped => (lib.stopped_event.clone(), MultiValue::new()),
        TrackEvent::Ended => (lib.ended_event.clone(), MultiValue::new()),
    };
    signals::fire(lua, shared, track, &name, args);
    Ok(())
}

fn flush(lua: &Lua, this: &InstanceRef, events: Vec<TrackEvent>) -> mlua::Result<()> {
    for e in events {
        dispatch(lua, &this.shared, this.id, e)?;
    }
    sync_properties(&this.shared);
    Ok(())
}

fn play(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let fade = opt_number(&args, 0, "Play", SETTINGS.default_fade)?;
    let weight = opt_number(&args, 1, "Play", 1.0)?;
    let speed = opt_number(&args, 2, "Play", 1.0)?;
    let (_, events) = with_track(this, |t, _| t.play(fade, weight, speed))?;
    flush(lua, this, events)?;
    ret(lua, ())
}

fn stop(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let fade = opt_number(&args, 0, "Stop", SETTINGS.default_fade)?;
    let (_, events) = with_track(this, |t, ev| t.stop(fade, ev))?;
    flush(lua, this, events)?;
    ret(lua, ())
}

fn adjust_speed(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let speed = opt_number(&args, 0, "AdjustSpeed", 1.0)?;
    with_track(this, |t, _| t.speed = speed)?;
    sync_properties(&this.shared);
    ret(lua, ())
}

fn adjust_weight(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let weight = opt_number(&args, 0, "AdjustWeight", 1.0)?;
    let fade = opt_number(&args, 1, "AdjustWeight", SETTINGS.default_fade)?;
    with_track(this, |t, _| t.adjust_weight(weight, fade))?;
    sync_properties(&this.shared);
    ret(lua, ())
}

fn time_of_keyframe(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "GetTimeOfKeyframe")?;
    let (time, _) = with_track(this, |t, _| t.clip.time_of_keyframe(&name))?;
    match time {
        Some(t) => ret(lua, decimal(t)),
        None => Err(mlua::Error::runtime(
            SETTINGS.library.missing_keyframe_error.clone(),
        )),
    }
}

fn marker_signal(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "GetMarkerReachedSignal")?;
    ret(
        lua,
        Value::UserData(lua.create_userdata(LSignal {
            shared: this.shared.clone(),
            owner: this.id,
            name: format!("{}{name}", SETTINGS.library.marker_prefix),
        })?),
    )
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
            shared.animation.borrow_mut().states.remove(&animator);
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
