//! `Animator`: loading animations and listing playing tracks (also `Humanoid:LoadAnimation`).

use super::*;

#[derive(Default)]
pub struct AnimatorState {
    pub(super) anim: Animator,
    pub(super) instance_of: HashMap<TrackId, InstanceId>,
    pub(super) track_of: HashMap<InstanceId, TrackId>,
    pub(super) written: HashSet<InstanceId>,
    pub(super) seen_time: HashMap<TrackId, f32>,
}

pub(super) fn priority_value(shared: &Shared, p: Priority) -> Variant {
    let name = &SETTINGS.library.priority_enum;
    let value = shared
        .db
        .enum_info(name)
        .and_then(|e| e.by_name(p.name()))
        .map_or(0, |i| i.value);
    Variant::Enum(EnumValue::new(name.clone(), value))
}

pub(super) fn priority_of(shared: &Shared, v: &Variant) -> Option<Priority> {
    let Variant::Enum(e) = v else { return None };
    let info = shared.db.enum_info(&e.enum_name)?;
    let item = info.items.iter().find(|i| i.value == e.value)?;
    Priority::from_name(&item.name)
}

pub(super) fn animation_id(shared: &Shared, animation: InstanceId) -> String {
    match shared.dm.borrow().property(animation, n::AnimationId) {
        Some(Variant::Content(s) | Variant::String(s)) => s,
        _ => String::new(),
    }
}

pub(super) fn load_track(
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

pub(super) fn animator_of_humanoid(
    shared: &Rc<Shared>,
    humanoid: InstanceId,
) -> mlua::Result<InstanceId> {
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

pub(super) fn load_animation(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let animation = instance(&args, 0, "LoadAnimation")?;
    let animator = if shared_is_a(this, n::Humanoid) {
        animator_of_humanoid(&this.shared, this.id)?
    } else {
        this.id
    };
    let track = load_track(&this.shared, animator, animation)?;
    ret(lua, instance_to_lua(lua, &this.shared, track)?)
}

pub(super) fn shared_is_a(this: &InstanceRef, class: &str) -> bool {
    this.shared.dm.borrow().is_a(this.id, class)
}

pub(super) fn playing_tracks(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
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

pub(super) fn register(r: &mut Registry) {
    for class in [n::Animator, n::Humanoid] {
        r.method(class, "LoadAnimation", load_animation);
        r.method(class, "GetPlayingAnimationTracks", playing_tracks);
    }
}
