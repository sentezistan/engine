use crate::{
    clip::{Clip, Pose},
    track::{Track, TrackConfig, TrackEvent},
    Priority,
};
use glam::{Quat, Vec3, Vec4};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TrackId(pub u32);

/// Owns every track loaded on one character and blends them per bone.
#[derive(Default)]
pub struct Animator {
    tracks: HashMap<TrackId, Track>,
    order: Vec<TrackId>,
    next: u32,
}

impl Animator {
    pub fn load(&mut self, clip: Arc<Clip>, config: TrackConfig) -> TrackId {
        let id = TrackId(self.next);
        self.next += 1;
        self.tracks.insert(id, Track::new(clip, config));
        self.order.push(id);
        id
    }

    pub fn track(&self, id: TrackId) -> Option<&Track> {
        self.tracks.get(&id)
    }

    pub fn track_mut(&mut self, id: TrackId) -> Option<&mut Track> {
        self.tracks.get_mut(&id)
    }

    /// Fades the track out with its own fade time, then forgets it.
    pub fn destroy(&mut self, id: TrackId, events: &mut Vec<(TrackId, TrackEvent)>) {
        if let Some(t) = self.tracks.get_mut(&id) {
            t.destroyed = true;
            let mut ev = Vec::new();
            t.stop_with_own_fade(&mut ev);
            events.extend(ev.into_iter().map(|e| (id, e)));
        }
    }

    /// Tracks that count as playing for `GetPlayingAnimationTracks`, in load order.
    pub fn listed(&self) -> Vec<TrackId> {
        self.order
            .iter()
            .copied()
            .filter(|id| self.tracks[id].listed)
            .collect()
    }

    pub fn step(&mut self, dt: f32) -> Vec<(TrackId, TrackEvent)> {
        let mut out = Vec::new();
        for id in self.order.clone() {
            let mut ev = Vec::new();
            if let Some(t) = self.tracks.get_mut(&id) {
                t.step(dt, &mut ev);
            }
            out.extend(ev.into_iter().map(|e| (id, e)));
            if self
                .tracks
                .get(&id)
                .is_some_and(|t| t.destroyed && !t.listed)
            {
                self.tracks.remove(&id);
                self.order.retain(|x| *x != id);
            }
        }
        out
    }

    /// Blended pose of every bone some listed track animates. Other bones are at rest.
    pub fn evaluate(&self) -> HashMap<String, Pose> {
        let active: Vec<&Track> = self
            .order
            .iter()
            .map(|id| &self.tracks[id])
            .filter(|t| t.listed && t.weight_current > 0.0)
            .collect();
        let bones: BTreeSet<&str> = active
            .iter()
            .flat_map(|t| t.clip.bones.iter().map(|b| b.name.as_str()))
            .collect();
        bones
            .into_iter()
            .map(|name| (name.to_owned(), blend_bone(&active, name)))
            .collect()
    }
}

fn blend_bone(tracks: &[&Track], bone: &str) -> Pose {
    let mut remaining = 1.0f32;
    let mut rot = Vec4::ZERO;
    let mut pos = Vec3::ZERO;
    let add_rot = |q: Quat, w: f32, rot: &mut Vec4| {
        let v = Vec4::from(q);
        let v = if rot.dot(v) < 0.0 { -v } else { v };
        *rot += v * w;
    };
    for priority in Priority::ALL.iter().copied().rev() {
        let members: Vec<(&Track, usize)> = tracks
            .iter()
            .filter(|t| t.priority == priority)
            .filter_map(|t| t.index.get(bone).map(|i| (*t, *i)))
            .collect();
        let total: f32 = members.iter().map(|(t, _)| t.weight_current).sum();
        if total <= 0.0 {
            continue;
        }
        let used = total.min(remaining);
        for (t, i) in members {
            let share = used * t.weight_current / total;
            let pose = t.clip.sample(i, t.time);
            add_rot(pose.rotation, share, &mut rot);
            pos += pose.position * share;
        }
        remaining -= used;
        if remaining <= 1e-6 {
            break;
        }
    }
    if remaining > 1e-6 {
        add_rot(Quat::IDENTITY, remaining, &mut rot);
    }
    let rotation = if rot.length_squared() > 1e-12 {
        Quat::from_vec4(rot).normalize()
    } else {
        Quat::IDENTITY
    };
    Pose {
        rotation,
        position: pos,
    }
}
