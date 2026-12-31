use crate::*;
use std::sync::Arc;

#[test]
fn simultaneous_fades_return_weight_to_core_and_preserve_event_order() {
    let mut a = Animator::default();
    let core = load(&mut a, ramp("base", 4., 4., 2., true), Priority::Core);
    let one = load(&mut a, ramp("one", 8., 8., 2., true), Priority::Action4);
    let two = load(&mut a, ramp("two", 16., 16., 2., true), Priority::Action4);
    a.track_mut(core).unwrap().play(0., 1., 1.);
    for id in [one, two] {
        a.track_mut(id).unwrap().play(0.5, 0.5, 1.);
    }
    a.step(0.5);
    near(x(&a).unwrap(), 12.);
    let mut events = Vec::new();
    a.destroy(one, &mut events);
    a.destroy(two, &mut events);
    a.step(0.25);
    near(x(&a).unwrap(), 8.);
    assert_eq!(
        a.step(0.25),
        vec![(one, TrackEvent::Ended), (two, TrackEvent::Ended)]
    );
    assert_eq!(a.listed(), vec![core]);
    assert!(a.track(one).is_none() && a.track(two).is_none());
    near(x(&a).unwrap(), 4.);
}

fn ramp(name: &str, from: f32, to: f32, length: f32, looped: bool) -> Clip {
    Clip {
        name: name.into(),
        length,
        looped,
        frames: 2,
        keyframes: vec![],
        markers: vec![],
        bones: vec![BoneCurve {
            name: "b".into(),
            rotation: vec![],
            position: vec![from, 0.0, 0.0, to, 0.0, 0.0],
        }],
    }
}

fn load(a: &mut Animator, clip: Clip, priority: Priority) -> TrackId {
    let looped = clip.looped;
    a.load(Arc::new(clip), TrackConfig { looped, priority })
}

fn x(a: &Animator) -> Option<f32> {
    a.evaluate().get("b").map(|p| p.position.x)
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-3, "{a} != {b}");
}

#[test]
fn playing_changes_the_bone_and_stop_returns_to_rest() {
    let mut a = Animator::default();
    let id = load(&mut a, ramp("r", 0.0, 10.0, 1.0, true), Priority::Idle);
    assert_eq!(x(&a), None);
    a.track_mut(id).unwrap().play(0.0, 1.0, 1.0);
    a.step(0.5);
    near(x(&a).unwrap(), 5.0);
    a.step(0.25);
    near(x(&a).unwrap(), 7.5);
    let mut ev = Vec::new();
    a.track_mut(id).unwrap().stop(0.0, &mut ev);
    assert_eq!(x(&a), None);
    assert_eq!(ev, vec![TrackEvent::Stopped, TrackEvent::Ended]);
}

#[test]
fn fade_in_is_linear_and_adjust_weight_follows() {
    let mut a = Animator::default();
    let id = load(&mut a, ramp("r", 5.0, 5.0, 1.0, true), Priority::Idle);
    a.track_mut(id).unwrap().play(0.4, 1.0, 1.0);
    a.step(0.2);
    near(a.track(id).unwrap().weight_current(), 0.5);
    a.step(0.3);
    near(a.track(id).unwrap().weight_current(), 1.0);
    a.track_mut(id).unwrap().adjust_weight(0.2, 1.0);
    a.step(0.5);
    near(a.track(id).unwrap().weight_current(), 0.6);
    near(x(&a).unwrap(), 5.0 * 0.6);
}

#[test]
fn stop_with_fade_stays_listed_until_the_fade_ends() {
    let mut a = Animator::default();
    let id = load(&mut a, ramp("r", 5.0, 5.0, 1.0, true), Priority::Idle);
    a.track_mut(id).unwrap().play(0.0, 1.0, 1.0);
    a.step(0.1);
    let mut ev = Vec::new();
    a.track_mut(id).unwrap().stop(1.0, &mut ev);
    assert_eq!(ev, vec![TrackEvent::Stopped]);
    assert!(!a.track(id).unwrap().is_playing());
    a.step(0.5);
    assert_eq!(a.listed(), vec![id]);
    near(a.track(id).unwrap().weight_current(), 0.5);
    let ended = a.step(0.6);
    assert!(ended.contains(&(id, TrackEvent::Ended)));
    assert!(a.listed().is_empty());
}

#[test]
fn higher_priority_takes_weight_first() {
    let mut a = Animator::default();
    let core = load(&mut a, ramp("c", 10.0, 10.0, 1.0, true), Priority::Core);
    let idle = load(&mut a, ramp("i", 20.0, 20.0, 1.0, true), Priority::Idle);
    let action = load(&mut a, ramp("a", 30.0, 30.0, 1.0, true), Priority::Action);
    a.track_mut(core).unwrap().play(0.0, 1.0, 1.0);
    a.track_mut(idle).unwrap().play(0.0, 0.5, 1.0);
    a.track_mut(action).unwrap().play(0.0, 0.5, 1.0);
    a.step(0.01);
    near(x(&a).unwrap(), 25.0);
}

#[test]
fn same_priority_is_a_weighted_average_of_partial_weights() {
    let mut a = Animator::default();
    let one = load(&mut a, ramp("1", 10.0, 10.0, 1.0, true), Priority::Idle);
    let two = load(&mut a, ramp("2", 20.0, 20.0, 1.0, true), Priority::Idle);
    a.track_mut(one).unwrap().play(0.0, 0.2, 1.0);
    a.track_mut(two).unwrap().play(0.0, 0.3, 1.0);
    a.step(0.01);
    near(x(&a).unwrap(), 8.0);
}

#[test]
fn rotations_blend_towards_rest_with_remaining_weight() {
    let q = glam::Quat::from_rotation_y(1.0);
    let clip = Clip {
        name: "rot".into(),
        length: 1.0,
        looped: true,
        frames: 2,
        keyframes: vec![],
        markers: vec![],
        bones: vec![BoneCurve {
            name: "b".into(),
            rotation: [q.to_array(), q.to_array()].concat(),
            position: vec![],
        }],
    };
    let mut a = Animator::default();
    let id = load(&mut a, clip, Priority::Idle);
    a.track_mut(id).unwrap().play(0.0, 0.5, 1.0);
    a.step(0.01);
    let r = a.evaluate()["b"].rotation;
    near(r.angle_between(glam::Quat::IDENTITY), 0.5);
}

#[test]
fn looped_tracks_wrap_and_report_did_loop() {
    let mut a = Animator::default();
    let id = load(&mut a, ramp("r", 0.0, 1.0, 1.0, true), Priority::Idle);
    a.track_mut(id).unwrap().play(0.0, 1.0, 1.0);
    let ev = a.step(1.25);
    assert!(ev.contains(&(id, TrackEvent::DidLoop)));
    near(a.track(id).unwrap().time_position(), 0.25);
    assert!(a.track(id).unwrap().is_playing());
}

#[test]
fn non_looped_ends_with_stopped_then_ended_after_the_fade() {
    let mut a = Animator::default();
    let id = load(&mut a, ramp("r", 0.0, 1.0, 1.0, false), Priority::Idle);
    a.track_mut(id).unwrap().play(0.3, 1.0, 1.0);
    a.step(0.5);
    let ev = a.step(0.6);
    assert_eq!(
        ev,
        vec![
            (id, TrackEvent::Keyframe("End".into())),
            (id, TrackEvent::Stopped)
        ]
    );
    assert!(!a.track(id).unwrap().is_playing());
    assert_eq!(a.listed(), vec![id]);
    near(a.track(id).unwrap().time_position(), 1.0);
    let ev = a.step(0.35);
    assert_eq!(ev, vec![(id, TrackEvent::Ended)]);
    assert!(a.listed().is_empty());
}

#[test]
fn keyframes_fire_in_time_order_including_start_end_and_loop() {
    let mut clip = ramp("k", 0.0, 1.0, 1.0, true);
    clip.keyframes = vec![
        Keyframe {
            time: 0.5,
            name: "K1".into(),
        },
        Keyframe {
            time: 0.0,
            name: "K0".into(),
        },
    ];
    clip.markers = vec![Keyframe {
        time: 0.5,
        name: "M".into(),
    }];
    let mut a = Animator::default();
    let id = load(&mut a, clip, Priority::Idle);
    a.track_mut(id).unwrap().play(0.0, 1.0, 1.0);
    let mut seen = Vec::new();
    for _ in 0..21 {
        seen.extend(a.step(0.05).into_iter().map(|(_, e)| e));
    }
    let k = |s: &str| TrackEvent::Keyframe(s.into());
    assert_eq!(
        seen,
        vec![
            k("K0"),
            TrackEvent::Marker("M".into()),
            k("K1"),
            k("End"),
            TrackEvent::DidLoop,
            k("K0")
        ]
    );
}

#[test]
fn speed_scales_progress_and_negative_speed_runs_backwards() {
    let mut a = Animator::default();
    let fast = load(&mut a, ramp("f", 0.0, 10.0, 1.0, false), Priority::Idle);
    a.track_mut(fast).unwrap().play(0.0, 1.0, 2.0);
    a.step(0.25);
    near(a.track(fast).unwrap().time_position(), 0.5);
    let back = load(&mut a, ramp("b", 0.0, 10.0, 1.0, false), Priority::Idle);
    a.track_mut(back).unwrap().play(0.0, 1.0, -1.0);
    near(a.track(back).unwrap().time_position(), 1.0);
    a.step(0.25);
    near(a.track(back).unwrap().time_position(), 0.75);
    a.track_mut(back).unwrap().speed = 0.0;
    a.step(0.25);
    near(a.track(back).unwrap().time_position(), 0.75);
}

#[test]
fn two_tracks_on_different_bones_run_together() {
    let mut other = ramp("o", 0.0, 4.0, 1.0, true);
    other.bones[0].name = "c".into();
    let mut a = Animator::default();
    let one = load(&mut a, ramp("r", 0.0, 10.0, 1.0, true), Priority::Idle);
    let two = load(&mut a, other, Priority::Idle);
    a.track_mut(one).unwrap().play(0.0, 1.0, 1.0);
    a.track_mut(two).unwrap().play(0.0, 1.0, 1.0);
    a.step(0.5);
    let pose = a.evaluate();
    near(pose["b"].position.x, 5.0);
    near(pose["c"].position.x, 2.0);
    assert_eq!(a.listed().len(), 2);
}

#[test]
fn time_position_writes_wrap_when_looped_and_clamp_otherwise() {
    let mut a = Animator::default();
    let looped = load(&mut a, ramp("l", 0.0, 1.0, 1.0, true), Priority::Idle);
    let once = load(&mut a, ramp("o", 0.0, 1.0, 1.0, false), Priority::Idle);
    a.track_mut(looped).unwrap().set_time_position(-0.3);
    near(a.track(looped).unwrap().time_position(), 0.7);
    a.track_mut(looped).unwrap().set_time_position(2.3);
    near(a.track(looped).unwrap().time_position(), 0.3);
    a.track_mut(once).unwrap().set_time_position(2.3);
    near(a.track(once).unwrap().time_position(), 1.0);
}

#[test]
fn unresolved_clip_plays_without_affecting_bones() {
    let mut a = Animator::default();
    let id = a.load(
        Arc::new(Clip::empty("missing")),
        TrackConfig {
            looped: false,
            priority: Priority::Idle,
        },
    );
    a.track_mut(id).unwrap().play(0.1, 1.0, 1.0);
    a.step(0.05);
    assert_eq!(a.track(id).unwrap().length(), 0.0);
    assert!(a.track(id).unwrap().is_playing());
    assert!(a.evaluate().is_empty());
}

#[test]
fn destroy_fades_out_then_drops_the_track() {
    let mut a = Animator::default();
    let id = load(&mut a, ramp("r", 1.0, 1.0, 1.0, true), Priority::Idle);
    a.track_mut(id).unwrap().play(0.2, 1.0, 1.0);
    a.step(0.3);
    let mut ev = Vec::new();
    a.destroy(id, &mut ev);
    assert!(a.track(id).is_some());
    a.step(0.1);
    assert!(a.track(id).is_some());
    a.step(0.2);
    assert!(a.track(id).is_none());
}

#[test]
fn clip_round_trips_through_toml_and_rejects_bad_lengths() {
    let clip = ramp("r", 1.0, 2.0, 1.5, true);
    let back = Clip::from_toml(&clip.to_toml()).unwrap();
    assert_eq!(back.name, "r");
    near(back.sample(0, 0.75).position.x, 1.5);
    let mut bad = clip.clone();
    bad.bones[0].position.pop();
    assert!(Clip::from_toml(&bad.to_toml()).is_err());
    assert_eq!(clip.time_of_keyframe("End"), Some(1.5));
    assert_eq!(clip.time_of_keyframe("nope"), None);
}

#[test]
fn invalid_clip_samples_are_rejected() {
    let mut clip = ramp("bad", 0., 1., 1., false);
    clip.bones[0].rotation = vec![0.; 8];
    assert!(Clip::from_toml(&clip.to_toml()).is_err());
    clip.bones[0].rotation.clear();
    clip.length = f32::INFINITY;
    assert!(Clip::from_toml(&clip.to_toml()).is_err());
}
