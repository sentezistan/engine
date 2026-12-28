use crate::{clip::Clip, settings::SETTINGS, Priority};
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Copy, Debug)]
pub struct TrackConfig {
    pub looped: bool,
    pub priority: Priority,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TrackEvent {
    Keyframe(String),
    Marker(String),
    DidLoop,
    Stopped,
    Ended,
}

/// One loaded animation: playback clock, weight fade and the events it raised while stepping.
#[derive(Debug)]
pub struct Track {
    pub clip: Arc<Clip>,
    pub looped: bool,
    pub priority: Priority,
    pub speed: f32,
    pub(crate) time: f32,
    pub(crate) weight_current: f32,
    pub(crate) weight_target: f32,
    fade_rate: f32,
    fade_time: f32,
    playing: bool,
    pub(crate) listed: bool,
    fire_start: bool,
    pub(crate) destroyed: bool,
    pub(crate) index: HashMap<String, usize>,
}

impl Track {
    pub fn new(clip: Arc<Clip>, config: TrackConfig) -> Self {
        let index = clip
            .bones
            .iter()
            .enumerate()
            .map(|(i, b)| (b.name.clone(), i))
            .collect();
        Track {
            looped: config.looped,
            priority: config.priority,
            clip,
            speed: 1.0,
            time: 0.0,
            weight_current: 0.0,
            weight_target: 0.0,
            fade_rate: f32::INFINITY,
            fade_time: SETTINGS.default_fade,
            playing: false,
            listed: false,
            fire_start: false,
            destroyed: false,
            index,
        }
    }

    pub fn length(&self) -> f32 {
        self.clip.length
    }
    pub fn is_playing(&self) -> bool {
        self.playing
    }
    pub fn is_listed(&self) -> bool {
        self.listed
    }
    pub fn time_position(&self) -> f32 {
        self.time
    }
    pub fn weight_current(&self) -> f32 {
        self.weight_current
    }
    pub fn weight_target(&self) -> f32 {
        self.weight_target
    }

    /// `TimePosition` writes wrap for looped clips and clamp otherwise.
    pub fn set_time_position(&mut self, t: f32) {
        let len = self.clip.length;
        self.time = if len <= 0.0 {
            0.0
        } else if self.looped {
            t.rem_euclid(len)
        } else {
            t.clamp(0.0, len)
        };
    }

    fn start_time(&self) -> f32 {
        if self.speed < 0.0 {
            self.clip.length
        } else {
            0.0
        }
    }

    fn set_fade(&mut self, target: f32, fade: f32) {
        self.weight_target = target;
        self.fade_rate = if fade > 0.0 {
            (target - self.weight_current).abs() / fade
        } else {
            f32::INFINITY
        };
    }

    pub fn play(&mut self, fade: f32, weight: f32, speed: f32) {
        self.speed = speed;
        self.fade_time = fade.max(0.0);
        self.time = self.start_time();
        if !self.listed {
            self.weight_current = 0.0;
        }
        self.playing = true;
        self.listed = true;
        self.fire_start = true;
        self.set_fade(weight, fade);
    }

    pub fn stop_with_own_fade(&mut self, events: &mut Vec<TrackEvent>) {
        let fade = self.fade_time;
        self.stop(fade, events);
    }

    pub fn adjust_weight(&mut self, weight: f32, fade: f32) {
        self.set_fade(weight, fade);
    }

    pub fn stop(&mut self, fade: f32, events: &mut Vec<TrackEvent>) {
        if !self.playing {
            return;
        }
        self.playing = false;
        events.push(TrackEvent::Stopped);
        if fade > 0.0 {
            self.set_fade(0.0, fade);
        } else {
            self.listed = false;
            events.push(TrackEvent::Ended);
        }
    }

    fn fire_range(&self, from: f32, to: f32, include_from: bool, out: &mut Vec<TrackEvent>) {
        let forward = from <= to;
        let inside = |t: f32| {
            if forward {
                (t > from || (include_from && t == from)) && t <= to
            } else {
                (t < from || (include_from && t == from)) && t >= to
            }
        };
        let mut events: Vec<_> = self
            .clip
            .markers
            .iter()
            .filter(|m| inside(m.time))
            .map(|m| (m.time, TrackEvent::Marker(m.name.clone())))
            .collect();
        events.extend(
            self.clip
                .keyframes
                .iter()
                .filter(|k| inside(k.time))
                .map(|k| (k.time, TrackEvent::Keyframe(k.name.clone()))),
        );
        if forward
            && inside(self.clip.length)
            && !self
                .clip
                .keyframes
                .iter()
                .any(|k| k.name == "End" && k.time == self.clip.length)
        {
            events.push((self.clip.length, TrackEvent::Keyframe("End".into())));
        }
        events.sort_by(|a, b| {
            if forward {
                a.0.total_cmp(&b.0)
            } else {
                b.0.total_cmp(&a.0)
            }
        });
        out.extend(events.into_iter().map(|(_, event)| event));
    }

    pub fn step(&mut self, dt: f32, events: &mut Vec<TrackEvent>) {
        if !self.listed {
            return;
        }
        let step = if self.fade_rate.is_infinite() {
            f32::INFINITY
        } else {
            self.fade_rate * dt
        };
        let diff = self.weight_target - self.weight_current;
        self.weight_current = if diff.abs() <= step {
            self.weight_target
        } else {
            self.weight_current + diff.signum() * step
        };

        let len = self.clip.length;
        if self.playing && len > 0.0 {
            if std::mem::take(&mut self.fire_start) {
                let t = self.time;
                self.fire_range(t, t, true, events);
            }
            let mut remaining = dt * self.speed;
            let mut guard = 0;
            while remaining != 0.0 && guard < SETTINGS.max_wraps_per_step {
                guard += 1;
                let from = self.time;
                let target = from + remaining;
                if (0.0..=len).contains(&target) {
                    self.fire_range(from, target, false, events);
                    self.time = target;
                    break;
                }
                let bound = if target > len { len } else { 0.0 };
                self.fire_range(from, bound, false, events);
                if !self.looped {
                    self.time = bound;
                    break;
                }
                events.push(TrackEvent::DidLoop);
                remaining -= bound - from;
                self.time = if bound == len { 0.0 } else { len };
                self.fire_range(self.time, self.time, true, events);
            }
            let at_end =
                (self.speed >= 0.0 && self.time >= len) || (self.speed < 0.0 && self.time <= 0.0);
            if !self.looped && at_end {
                let fade = self.fade_time;
                self.stop(fade, events);
            }
        }
        if !self.playing && self.listed && self.weight_current <= 0.0 && self.weight_target <= 0.0 {
            self.listed = false;
            events.push(TrackEvent::Ended);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_end_fires_once() {
        let mut clip = Clip::empty("test");
        clip.length = 1.;
        clip.frames = 2;
        clip.keyframes.push(crate::clip::Keyframe {
            name: "End".into(),
            time: 1.,
        });
        let track = Track::new(
            Arc::new(clip),
            TrackConfig {
                looped: false,
                priority: Priority::Core,
            },
        );
        let mut events = Vec::new();
        track.fire_range(0., 1., true, &mut events);
        assert_eq!(events, vec![TrackEvent::Keyframe("End".into())]);
    }
}
