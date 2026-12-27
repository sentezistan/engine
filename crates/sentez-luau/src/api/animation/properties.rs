use super::*;
/// Mirrors every track's state into its instance's properties.
pub(super) fn sync_properties(shared: &Rc<Shared>) {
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
pub(super) fn read_script_writes(shared: &Rc<Shared>, state: &mut AnimatorState) {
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
