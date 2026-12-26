//! End-to-end animation: Luau scripts drive AnimationTracks and the character's Bone.Transform.

use sentez_anim::{BoneCurve, Clip, Keyframe};
use sentez_dom::{character::mannequin, DataModel};
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use sentez_types::{names as n, CFrame, InstanceId, Variant};
use std::cell::RefCell;
use std::f32::consts::FRAC_1_SQRT_2;
use std::rc::Rc;

const STEP: f64 = 1.0 / 60.0;
const TEST_ID: &str = "test://keys";

struct World {
    rt: LuauRuntime,
    log: OutputLog,
}

fn world(mode: RunMode) -> World {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    {
        let mut d = dm.borrow_mut();
        let (model, _) = mannequin(&mut d, CFrame::IDENTITY).unwrap();
        let ws = d.get_service(n::Workspace).unwrap();
        d.set_parent(model, Some(ws)).unwrap();
    }
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm, log.clone(), mode).unwrap();
    rt.register_animation(TEST_ID, keyed_clip());
    World { rt, log }
}

fn keyed_clip() -> Clip {
    let key = |time: f32, name: &str| Keyframe {
        time,
        name: name.to_owned(),
    };
    Clip {
        name: "keys".into(),
        length: 1.0,
        looped: false,
        frames: 2,
        keyframes: vec![key(0.1, "a"), key(0.2, "b"), key(0.3, "c")],
        markers: vec![key(0.4, "hit")],
        bones: vec![BoneCurve {
            name: "thigh_l".into(),
            rotation: vec![0.0, 0.0, 0.0, 1.0, FRAC_1_SQRT_2, 0.0, 0.0, FRAC_1_SQRT_2],
            position: Vec::new(),
        }],
    }
}

impl World {
    fn run(&self, src: &str) {
        self.rt.run_source(src, "test", None).unwrap();
    }
    fn steps(&self, seconds: f64) {
        for _ in 0..(seconds / STEP).round() as usize {
            self.rt.step(STEP);
        }
    }
    fn out(&self) -> Vec<String> {
        self.log.lines().into_iter().map(|l| l.text).collect()
    }
    fn bones(&self) -> Vec<(String, CFrame)> {
        let dm = self.rt.data_model().borrow();
        dm.descendants(dm.root())
            .into_iter()
            .filter(|b| dm.is_a(*b, n::Bone))
            .filter_map(|b| match dm.property(b, n::Transform) {
                Some(Variant::CFrame(c)) => Some((dm.name(b).to_owned(), c)),
                _ => None,
            })
            .collect()
    }
    fn bone(&self, name: &str) -> CFrame {
        self.bones().into_iter().find(|(b, _)| b == name).unwrap().1
    }
    fn moved(&self) -> usize {
        self.bones()
            .iter()
            .filter(|(_, c)| *c != CFrame::IDENTITY)
            .count()
    }
}

const SETUP: &str = r#"
    local char = workspace:FindFirstChildWhichIsA("Model")
    local humanoid = char:FindFirstChildWhichIsA("Humanoid")
    local function load(id)
        local a = Instance.new("Animation")
        a.AnimationId = id
        return humanoid:LoadAnimation(a)
    end
"#;

fn close(a: CFrame, b: CFrame) -> bool {
    (a.position.to_glam() - b.position.to_glam()).length() < 1e-4
        && a.rotation.abs_diff_eq(b.rotation, 1e-4)
}

#[test]
fn playing_moves_bones_and_stopping_returns_to_the_bind_pose() {
    let w = world(RunMode::Play);
    assert_eq!(w.moved(), 0);
    w.run(&format!(
        "{SETUP} _G.t = load('sentez://anim/Walk_Loop'); _G.t:Play(0)"
    ));
    w.steps(0.3);
    assert!(w.moved() > 10, "only {} bones moved", w.moved());
    w.run("_G.t:Stop(0)");
    w.steps(0.05);
    assert_eq!(w.moved(), 0);
}

#[test]
fn track_properties_looping_speed_weight_and_listing() {
    let w = world(RunMode::Play);
    w.run(&format!(
        "{SETUP}
        local t = load('sentez://anim/Walk_Loop')
        print(t.Looped, t.Length > 1, t.IsPlaying, t.Priority == Enum.AnimationPriority.Core)
        t:Play(0, 0.5, 2)
        task.wait(0.5)
        print(t.IsPlaying, t.Speed, math.floor(t.TimePosition * 10 + 0.5) / 10, t.WeightCurrent, t.WeightTarget)
        print(#humanoid:GetPlayingAnimationTracks(), humanoid:GetPlayingAnimationTracks()[1] == t)
        t.Priority = Enum.AnimationPriority.Action
        t:AdjustWeight(1, 0)
        t:AdjustSpeed(1)
        task.wait(0.1)
        print(t.Priority, t.WeightCurrent, t.Speed)
        t:Stop(0)
        task.wait(0.1)
        print(#humanoid:GetPlayingAnimationTracks(), t.IsPlaying)
        local u = load('sentez://anim/Nope')
        print(u.Length)"
    ));
    w.steps(1.0);
    let all = w.out();
    let out: Vec<String> = all
        .iter()
        .filter(|l| !l.contains("sanitized"))
        .cloned()
        .collect();
    assert_eq!(out[0], "true true false true");
    assert_eq!(out[1], "true 2 1 0.5 0.5");
    assert_eq!(out[2], "1 true");
    assert_eq!(out[3], "Enum.AnimationPriority.Action 1 1");
    assert_eq!(out[4], "0 false");
    assert_eq!(out[5], "0");
    assert!(all
        .iter()
        .any(|l| l.contains("sentez://anim/Nope") && l.contains("not found")));
}

#[test]
fn keyframes_fire_in_order_markers_loops_and_end_events() {
    let w = world(RunMode::Play);
    w.run(&format!(
        "{SETUP}
        local t = load('{TEST_ID}')
        local seen = {{}}
        t.KeyframeReached:Connect(function(k) table.insert(seen, k) end)
        t:GetMarkerReachedSignal('hit'):Connect(function() table.insert(seen, 'hit') end)
        t.Stopped:Connect(function() table.insert(seen, 'stopped') end)
        t.Ended:Connect(function() table.insert(seen, 'ended') end)
        print(t:GetTimeOfKeyframe('b'), t:GetTimeOfKeyframe('End'))
        print(pcall(t.GetTimeOfKeyframe, t, 'nope'))
        t:Play(0)
        task.wait(1.5)
        print(table.concat(seen, ','))
        local walk = load('sentez://anim/Walk_Loop')
        local loops = 0
        walk.DidLoop:Connect(function() loops += 1 end)
        walk:Play(0)
        task.wait(3)
        print(loops)"
    ));
    w.steps(5.0);
    let out = w.out();
    assert_eq!(out[0], "0.2 1");
    assert!(
        out[1].starts_with("false") && out[1].contains("Could not find a keyframe by that name!")
    );
    assert_eq!(out[2], "a,b,c,hit,End,stopped,ended");
    assert_eq!(out[3], "2");
}

fn two_track_pose(second_priority: &str, second: bool) -> CFrame {
    let w = world(RunMode::Play);
    let second_play = if second {
        format!("local b = load('sentez://anim/Jog_Fwd_Loop'); b.Priority = Enum.AnimationPriority.{second_priority}; b:Play(0)")
    } else {
        String::new()
    };
    w.run(&format!(
        "{SETUP}
        local a = load('sentez://anim/Walk_Loop'); a.Priority = Enum.AnimationPriority.Action; a:Play(0)
        {second_play}"
    ));
    w.steps(0.4);
    w.bone("thigh_l")
}

#[test]
fn higher_priority_track_wins_a_bone_and_equal_priority_blends() {
    let alone = two_track_pose("Idle", false);
    assert!(close(alone, two_track_pose("Idle", true)));
    assert!(!close(alone, two_track_pose("Action", true)));
    assert!(!close(alone, CFrame::IDENTITY));
}

#[test]
fn two_tracks_animating_different_bones_both_apply() {
    let w = world(RunMode::Play);
    w.run(&format!(
        "{SETUP}
        local k = load('{TEST_ID}'); k:Play(0)
        local w = load('sentez://anim/Walk_Loop'); w:Play(0)"
    ));
    w.steps(0.5);
    assert!(w.moved() > 10);
    assert!(!close(w.bone("thigh_l"), CFrame::IDENTITY));
}

#[test]
fn nothing_runs_in_edit_mode() {
    let w = world(RunMode::Edit);
    w.run(&format!("{SETUP} load('sentez://anim/Walk_Loop'):Play(0)"));
    w.steps(0.3);
    assert_eq!(w.moved(), 0);
    let _ = InstanceId(0);
}

#[test]
fn an_animator_drives_the_bones_of_any_skinned_model() {
    let w = world(RunMode::Server);
    let mut clip = keyed_clip();
    clip.bones[0].name = "tip".into();
    w.rt.register_animation("test://tip", clip);
    w.run(
        r#"
        local model = Instance.new("Model", workspace)
        local mesh = Instance.new("MeshPart", model)
        mesh.MeshId = "project://flag.glb"
        Instance.new("Bone", mesh).Name = "tip"
        local controller = Instance.new("AnimationController", model)
        local animator = Instance.new("Animator", controller)
        local animation = Instance.new("Animation")
        animation.AnimationId = "test://tip"
        animator:LoadAnimation(animation):Play(0)
    "#,
    );
    w.steps(0.5);
    assert_ne!(w.bone("tip"), CFrame::IDENTITY, "{:?}", w.out());
}
