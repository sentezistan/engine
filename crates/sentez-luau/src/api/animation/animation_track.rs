//! `AnimationTrack`: playback control and markers.

use super::*;

pub(super) fn with_track<T>(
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

pub(super) fn dispatch(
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

pub(super) fn flush(lua: &Lua, this: &InstanceRef, events: Vec<TrackEvent>) -> mlua::Result<()> {
    for e in events {
        dispatch(lua, &this.shared, this.id, e)?;
    }
    sync_properties(&this.shared);
    Ok(())
}

pub(super) fn play(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let fade = opt_number(&args, 0, "Play", SETTINGS.default_fade)?;
    let weight = opt_number(&args, 1, "Play", 1.0)?;
    let speed = opt_number(&args, 2, "Play", 1.0)?;
    let (_, events) = with_track(this, |t, _| t.play(fade, weight, speed))?;
    flush(lua, this, events)?;
    ret(lua, ())
}

pub(super) fn stop(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let fade = opt_number(&args, 0, "Stop", SETTINGS.default_fade)?;
    let (_, events) = with_track(this, |t, ev| t.stop(fade, ev))?;
    flush(lua, this, events)?;
    ret(lua, ())
}

pub(super) fn adjust_speed(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let speed = opt_number(&args, 0, "AdjustSpeed", 1.0)?;
    with_track(this, |t, _| t.speed = speed)?;
    sync_properties(&this.shared);
    ret(lua, ())
}

pub(super) fn adjust_weight(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let weight = opt_number(&args, 0, "AdjustWeight", 1.0)?;
    let fade = opt_number(&args, 1, "AdjustWeight", SETTINGS.default_fade)?;
    with_track(this, |t, _| t.adjust_weight(weight, fade))?;
    sync_properties(&this.shared);
    ret(lua, ())
}

pub(super) fn time_of_keyframe(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "GetTimeOfKeyframe")?;
    let (time, _) = with_track(this, |t, _| t.clip.time_of_keyframe(&name))?;
    match time {
        Some(t) => ret(lua, decimal(t)),
        None => Err(mlua::Error::runtime(
            SETTINGS.library.missing_keyframe_error.clone(),
        )),
    }
}

pub(super) fn marker_signal(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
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

pub(super) fn register(r: &mut Registry) {
    r.method(n::AnimationTrack, "Play", play);
    r.method(n::AnimationTrack, "Stop", stop);
    r.method(n::AnimationTrack, "AdjustSpeed", adjust_speed);
    r.method(n::AnimationTrack, "AdjustWeight", adjust_weight);
    r.method(n::AnimationTrack, "GetTimeOfKeyframe", time_of_keyframe);
    r.method(n::AnimationTrack, "GetMarkerReachedSignal", marker_signal);
}
