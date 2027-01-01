//! One simulation test per constraint class (the hinge has its own in `world.rs`).

use sentez_dom::DataModel;
use sentez_physics::PhysicsWorld;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

struct Rig {
    constraint: InstanceId,
    dm: DataModel,
    world: PhysicsWorld,
    anchor: InstanceId,
    body: InstanceId,
}

fn part(dm: &mut DataModel, pos: Vector3, size: Vector3, anchored: bool) -> InstanceId {
    let ws = dm.get_service("Workspace").unwrap();
    let p = dm.create("Part").unwrap();
    dm.set_property(p, "Size", Variant::Vector3(size)).unwrap();
    dm.set_property(p, "CFrame", Variant::CFrame(CFrame::from_position(pos)))
        .unwrap();
    dm.set_property(p, "Anchored", Variant::Bool(anchored))
        .unwrap();
    dm.set_property(p, "CanCollide", Variant::Bool(false))
        .unwrap();
    dm.set_parent(p, Some(ws)).unwrap();
    p
}

fn attach(dm: &mut DataModel, to: InstanceId, at: Vector3) -> InstanceId {
    let a = dm.create("Attachment").unwrap();
    dm.set_property(a, "CFrame", Variant::CFrame(CFrame::from_position(at)))
        .unwrap();
    dm.set_parent(a, Some(to)).unwrap();
    a
}

/// An anchored part at `anchor_at` and a free 1-stud part at `body_at`; attachments sit at the
/// anchor's origin and at `body_offset` in the body's space.
fn rig(
    class: &str,
    anchor_at: Vector3,
    body_at: Vector3,
    body_offset: Vector3,
    props: &[(&str, Variant)],
) -> Rig {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let anchor = part(&mut dm, anchor_at, Vector3::ONE, true);
    let body = part(&mut dm, body_at, Vector3::ONE, false);
    let a0 = attach(&mut dm, anchor, Vector3::ZERO);
    let a1 = attach(&mut dm, body, body_offset);
    let c = dm.create(class).unwrap();
    dm.set_property(c, "Attachment0", Variant::Ref(Some(a0)))
        .unwrap();
    dm.set_property(c, "Attachment1", Variant::Ref(Some(a1)))
        .unwrap();
    for (k, v) in props {
        dm.set_property(c, k, v.clone()).unwrap();
    }
    let ws = dm.get_service("Workspace").unwrap();
    dm.set_parent(c, Some(ws)).unwrap();
    Rig {
        constraint: c,
        dm,
        world: PhysicsWorld::new(),
        anchor,
        body,
    }
}

impl Rig {
    fn measurement(&self, key: &str) -> f64 {
        self.dm
            .property(self.constraint, key)
            .unwrap()
            .as_f64()
            .unwrap()
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            self.world.step(&mut self.dm, 1.0 / 60.0);
        }
    }
    fn cframe(&self, id: InstanceId) -> CFrame {
        self.dm.property(id, "CFrame").unwrap().as_cframe().unwrap()
    }
    fn gap(&self) -> f32 {
        (self.cframe(self.body).position - self.cframe(self.anchor).position).magnitude()
    }
    fn spin(&self) -> Vector3 {
        self.dm
            .property(self.body, "AssemblyAngularVelocity")
            .unwrap()
            .as_vector3()
            .unwrap()
    }

    fn push(&mut self, linear: Vector3, angular: Vector3) {
        let b = self.body;
        self.dm
            .set_property(b, "AssemblyLinearVelocity", Variant::Vector3(linear))
            .unwrap();
        self.dm
            .set_property(b, "AssemblyAngularVelocity", Variant::Vector3(angular))
            .unwrap();
    }
}

fn v(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

#[test]
fn ball_socket_swings_but_keeps_its_distance_to_the_pivot() {
    let mut r = rig(
        "BallSocketConstraint",
        v(0.0, 30.0, 0.0),
        v(3.0, 30.0, 0.0),
        v(-3.0, 0.0, 0.0),
        &[],
    );
    let mut lowest = f32::MAX;
    for _ in 0..90 {
        r.run(1.0 / 60.0);
        lowest = lowest.min(r.cframe(r.body).position.y);
        assert!((r.gap() - 3.0).abs() < 0.3, "gap {}", r.gap());
    }
    assert!(lowest < 27.5, "should have swung down, lowest y = {lowest}");
}

#[test]
fn ball_socket_twist_limits_stop_rotation_about_the_axis() {
    let limits = [
        ("TwistLimitsEnabled", Variant::Bool(true)),
        ("TwistLowerAngle", Variant::Float(-10.0)),
        ("TwistUpperAngle", Variant::Float(10.0)),
    ];
    let mut r = rig(
        "BallSocketConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 30.0, 0.0),
        Vector3::ZERO,
        &limits,
    );
    r.dm.set_property(r.body, "Anchored", Variant::Bool(false))
        .unwrap();
    r.push(Vector3::ZERO, v(6.0, 0.0, 0.0));
    r.run(1.0);
    let twist = r.cframe(r.body).rotation.y_axis.y.clamp(-1.0, 1.0).acos();
    assert!(
        twist < 0.5,
        "twist limited to about 10 degrees, got {twist} rad"
    );
}

#[test]
fn socket_friction_can_be_enabled_live_and_stops_without_reversing() {
    let origin = Vector3::ZERO;
    let mut r = rig("BallSocketConstraint", origin, origin, origin, &[]);
    r.push(origin, v(6.0, 0.0, 0.0));
    r.run(0.1);
    let free = r.spin().x;
    assert!(free > 4.0);
    for torque in [1.0, 1000.0] {
        r.dm.set_property(r.constraint, "MaxFrictionTorque", Variant::Float(torque))
            .unwrap();
        r.run(0.1);
        let rate = r.spin().x;
        if torque == 1.0 {
            assert!(rate > 0.0 && rate < free - 0.1, "{rate} vs {free}");
        } else {
            assert!(rate.abs() < 0.01, "{rate}");
        }
    }
}

#[test]
fn socket_rebounds_at_the_cone_and_reversed_twist_bounds() {
    for twist in [false, true] {
        let props = [
            ("TwistLimitsEnabled", Variant::Bool(twist)),
            ("TwistLowerAngle", Variant::Float(15.0)),
            ("TwistUpperAngle", Variant::Float(-15.0)),
            ("LimitsEnabled", Variant::Bool(!twist)),
            ("UpperAngle", Variant::Float(15.0)),
            ("Restitution", Variant::Float(0.75)),
        ];
        let zero = Vector3::ZERO;
        let axis = if twist { v(1., 0., 0.) } else { v(0., 0., 1.) };
        for sign in [-1., 1.] {
            let mut r = rig("BallSocketConstraint", zero, zero, zero, &props);
            r.push(zero, axis * (sign * 6.0));
            r.run(1.0 / 60.0);
            assert!(r.spin().dot(axis) * sign > 4.0, "blocked at centre: {twist} {sign}");
            r.run(4.0 / 60.0);
            let rate = r.spin().dot(axis) * sign;
            assert!(rate < -2.0 && rate > -6.0, "{twist} {sign}: {rate}");
        }
    }
}

#[test]
fn prismatic_slides_along_its_axis_inside_its_limits_and_never_rotates() {
    let props = [
        ("LimitsEnabled", Variant::Bool(true)),
        ("LowerLimit", Variant::Float(0.0)),
        ("UpperLimit", Variant::Float(5.0)),
    ];
    let mut r = rig(
        "PrismaticConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 30.0, 3.0),
        v(0.0, 0.0, -3.0),
        &props,
    );
    r.push(v(10.0, 0.0, 0.0), v(4.0, 0.0, 0.0));
    r.run(2.0);
    let cf = r.cframe(r.body);
    assert!(
        cf.position.x > 3.0 && cf.position.x < 5.3,
        "x = {}",
        cf.position.x
    );
    assert!((cf.position.y - 30.0).abs() < 0.2, "y = {}", cf.position.y);
    assert!(cf.rotation.y_axis.y > 0.99, "prismatic must not rotate");
}

fn mode(name: &str) -> Variant {
    let db = sentez_reflection::embedded();
    let kind = db.enum_info("ActuatorType").unwrap();
    Variant::Enum(sentez_types::EnumValue::new(
        "ActuatorType",
        kind.by_name(name).unwrap().value,
    ))
}

#[test]
fn cylinder_readouts_use_signed_world_frames_before_simulation() {
    let mut r = rig(
        "CylindricalConstraint",
        Vector3::ZERO,
        v(-3., 4., 0.),
        Vector3::ZERO,
        &[],
    );
    assert_eq!(r.measurement("CurrentPosition"), -3.);
    let mut cf = CFrame::from_euler_angles_xyz(-60_f32.to_radians(), 0., 0.);
    cf.position = v(2., 0., 0.);
    r.dm.set_property(r.body, "CFrame", Variant::CFrame(cf))
        .unwrap();
    assert!((r.measurement("CurrentAngle") + 60.).abs() < 0.001);
    assert_eq!(r.measurement("CurrentPosition"), 2.);
    r.dm.set_property(r.constraint, "Attachment1", Variant::Ref(None))
        .unwrap();
    assert_eq!(r.measurement("CurrentAngle"), 0.);
    assert_eq!(r.measurement("CurrentPosition"), 0.);
}

#[test]
fn cylinder_limits_linear_acceleration_and_angular_servo_speed() {
    let mut r = rig(
        "CylindricalConstraint",
        v(0., 30., 0.),
        v(0., 30., 0.),
        Vector3::ZERO,
        &[
            ("ActuatorType", mode("Motor")),
            ("Velocity", Variant::Float(20.)),
            ("MotorMaxAcceleration", Variant::Float(4.)),
            ("MotorMaxForce", Variant::Float(10000.)),
            ("AngularActuatorType", mode("Servo")),
            ("AngularSpeed", Variant::Float(0.5)),
            ("TargetAngle", Variant::Float(90.)),
            ("ServoMaxTorque", Variant::Float(10000.)),
        ],
    );
    r.run(0.5);
    let position = r.measurement("CurrentPosition");
    let angle = r.measurement("CurrentAngle").to_radians();
    assert!((0.45..0.55).contains(&position), "{position}");
    assert!((0.22..0.27).contains(&angle), "{angle}");
}

#[test]
fn cylinder_drives_translation_and_rotation_independently() {
    let mut r = rig(
        "CylindricalConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 30.0, 0.0),
        Vector3::ZERO,
        &[
            ("ActuatorType", mode("Motor")),
            ("Velocity", Variant::Float(2.0)),
            ("MotorMaxForce", Variant::Float(10000.0)),
            ("MotorMaxAcceleration", Variant::Float(1000.0)),
            ("AngularActuatorType", mode("Servo")),
            ("TargetAngle", Variant::Float(30.0)),
            ("AngularSpeed", Variant::Float(5.0)),
            ("ServoMaxTorque", Variant::Float(10000.0)),
        ],
    );
    r.run(1.0);
    let cf = r.cframe(r.body);
    assert!((cf.position.x - 2.0).abs() < 0.1, "{cf:?}");
    assert!((cf.rotation.y_axis.z - 0.5).abs() < 0.05, "{cf:?}");
}

#[test]
fn cylinder_orders_reversed_limits_on_both_axes() {
    let mut r = rig(
        "CylindricalConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 30.0, 0.0),
        Vector3::ZERO,
        &[
            ("LimitsEnabled", Variant::Bool(true)),
            ("LowerLimit", Variant::Float(1.0)),
            ("UpperLimit", Variant::Float(-1.0)),
            ("AngularLimitsEnabled", Variant::Bool(true)),
            ("LowerAngle", Variant::Float(20.0)),
            ("UpperAngle", Variant::Float(-20.0)),
        ],
    );
    r.push(v(5.0, 0.0, 0.0), v(3.0, 0.0, 0.0));
    r.run(0.5);
    let cf = r.cframe(r.body);
    assert!((0.8..1.1).contains(&cf.position.x), "{cf:?}");
    assert!((0.25..0.4).contains(&cf.rotation.y_axis.z), "{cf:?}");
}

#[test]
fn cylindrical_slides_like_a_prismatic_but_also_spins_about_the_axis() {
    let props = [
        ("LimitsEnabled", Variant::Bool(true)),
        ("LowerLimit", Variant::Float(0.0)),
        ("UpperLimit", Variant::Float(5.0)),
    ];
    let mut r = rig(
        "CylindricalConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 30.0, 0.0),
        Vector3::ZERO,
        &props,
    );
    r.push(v(10.0, 0.0, 0.0), v(4.0, 0.0, 0.0));
    r.run(1.0);
    let cf = r.cframe(r.body);
    assert!(cf.position.x < 5.3, "x = {}", cf.position.x);
    assert!((cf.position.y - 30.0).abs() < 0.2, "y = {}", cf.position.y);
    assert!(
        cf.rotation.y_axis.y < 0.9,
        "spun about the sliding axis, up.y = {}",
        cf.rotation.y_axis.y
    );
}

#[test]
fn spring_pulls_a_stretched_part_back_to_near_its_free_length() {
    let props = [
        ("FreeLength", Variant::Float(4.0)),
        ("Stiffness", Variant::Float(5000.0)),
        ("Damping", Variant::Float(100.0)),
    ];
    let mut r = rig(
        "SpringConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 24.0, 0.0),
        Vector3::ZERO,
        &props,
    );
    r.run(6.0);
    assert!(r.gap() > 3.7 && r.gap() < 4.5, "gap {}", r.gap());
}

#[test]
fn spring_force_cap_and_measured_length_follow_live_edits() {
    let mut r = rig(
        "SpringConstraint",
        v(0., 30., 0.),
        v(0., 24., 0.),
        v(0., 1., 0.),
        &[
            ("MaxForce", Variant::Float(0.)),
            ("Stiffness", Variant::Float(1000.)),
            ("Damping", Variant::Float(50.)),
        ],
    );
    let spring =
        r.dm.instances()
            .find(|i| r.dm.is_a(i.id, "SpringConstraint"))
            .unwrap()
            .id;
    let ws = r.dm.find_service("Workspace").unwrap();
    r.dm.set_property(ws, "Gravity", Variant::Float(0.))
        .unwrap();
    let length = |r: &Rig| {
        r.dm.property(spring, "CurrentLength")
            .unwrap()
            .as_f64()
            .unwrap()
    };
    assert_eq!(length(&r), 5.);
    r.run(0.2);
    assert!((length(&r) - 5.).abs() < 0.01);
    r.dm.set_property(spring, "MaxForce", Variant::Float(10.))
        .unwrap();
    r.run(0.2);
    assert!((4.5..5.).contains(&length(&r)));
    r.dm.set_property(spring, "Attachment1", Variant::Ref(None))
        .unwrap();
    assert_eq!(length(&r), 0.);
}

#[test]
fn spring_limits_resist_both_compression_and_extension() {
    for (length, expected) in [(1.0, 3.0), (8.0, 5.0)] {
        let mut r = rig(
            "SpringConstraint",
            v(0., 30., 0.),
            v(0., 26., 0.),
            Vector3::ZERO,
            &[
                ("FreeLength", Variant::Float(length)),
                ("Damping", Variant::Float(50.)),
                ("Stiffness", Variant::Float(1000.)),
                ("LimitsEnabled", Variant::Bool(true)),
                ("MinLength", Variant::Float(3.)),
                ("MaxLength", Variant::Float(5.)),
            ],
        );
        r.run(2.);
        assert!((r.gap() - expected).abs() < 0.1, "limited gap {}", r.gap());
        let spring =
            r.dm.instances()
                .find(|i| r.dm.is_a(i.id, "SpringConstraint"))
                .unwrap()
                .id;
        r.dm.set_property(spring, "LimitsEnabled", Variant::Bool(false))
            .unwrap();
        r.run(2.);
        assert!(
            (r.gap() - length as f32).abs() < 0.5,
            "free gap {}",
            r.gap()
        );
    }
}

#[test]
fn passive_limits_reverse_outward_motion() {
    for (class, angular) in [
        ("PrismaticConstraint", false),
        ("HingeConstraint", true),
        ("CylindricalConstraint", true),
    ] {
        let cylinder = class == "CylindricalConstraint";
        let (enabled, bounce) = if cylinder {
            ("AngularLimitsEnabled", "AngularRestitution")
        } else {
            ("LimitsEnabled", "Restitution")
        };
        let (lower, upper, bound) = if angular {
            ("LowerAngle", "UpperAngle", 30.)
        } else {
            ("LowerLimit", "UpperLimit", 0.5)
        };
        for sign in [-1.0_f32, 1.] {
            let mut r = rig(
                class,
                v(0., 30., 0.),
                v(0., 30., 0.),
                Vector3::ZERO,
                &[
                    (enabled, Variant::Bool(true)),
                    (bounce, Variant::Float(0.75)),
                    (lower, Variant::Float(-bound)),
                    (upper, Variant::Float(bound)),
                ],
            );
            let velocity = v(sign * 4., 0., 0.);
            if angular {
                r.push(Vector3::ZERO, velocity);
            } else {
                r.push(velocity, Vector3::ZERO);
            }
            r.run(0.2);
            let key = if angular {
                "AssemblyAngularVelocity"
            } else {
                "AssemblyLinearVelocity"
            };
            let speed = r.dm.property(r.body, key).unwrap().as_vector3().unwrap().x;
            assert!(speed * sign < -1., "{class}: {speed}");
        }
    }
}

#[test]
fn inclination_tilts_the_wheel_but_preserves_slider_travel() {
    let mut r = rig(
        "CylindricalConstraint",
        v(0., 30., 0.),
        v(0., 30., 0.),
        Vector3::ZERO,
        &[("InclinationAngle", Variant::Float(30.))],
    );
    r.push(v(2., 0., 0.), Vector3::ZERO);
    r.run(0.5);
    let cf = r.cframe(r.body);
    assert!((cf.right_vector().y - 0.5).abs() < 0.05, "{cf:?}");
    assert!((cf.position.y - 30.).abs() < 0.05);
    assert!(cf.position.x > 0.7);
    r.dm.set_property(r.constraint, "InclinationAngle", Variant::Float(0.))
        .unwrap();
    r.run(0.5);
    assert!(r.cframe(r.body).right_vector().x > 0.99);
}

#[test]
fn rod_conserves_midpoint_motion_with_two_dynamic_ends() {
    let mut r = rig(
        "RodConstraint",
        v(0., 30., 0.),
        v(5., 30., 0.),
        Vector3::ZERO,
        &[
            ("Length", Variant::Float(5.)),
            ("LimitsEnabled", Variant::Bool(true)),
            ("LimitAngle0", Variant::Float(25.)),
            ("LimitAngle1", Variant::Float(25.)),
        ],
    );
    let ws = r.dm.find_service("Workspace").unwrap();
    r.dm.set_property(ws, "Gravity", Variant::Float(0.))
        .unwrap();
    r.dm.set_property(r.anchor, "Anchored", Variant::Bool(false))
        .unwrap();
    let Variant::Ref(Some(at)) = r.dm.property(r.constraint, "Attachment1").unwrap() else {
        panic!()
    };
    r.dm.set_property(
        at,
        "CFrame",
        Variant::CFrame(CFrame::from_euler_angles_xyz(0., 0., std::f32::consts::PI)),
    )
    .unwrap();
    r.push(v(-2., 6., 0.), Vector3::ZERO);
    r.run(0.5);
    let a = r.cframe(r.anchor);
    let b = r.cframe(r.body);
    let direction = (b.position - a.position) / r.gap();
    assert!((r.gap() - 5.).abs() < 0.1);
    assert!(((a.position.y + b.position.y) / 2. - 31.5).abs() < 0.1);
    for end in [a, b] {
        assert!(end.right_vector().dot(direction) > 30_f32.to_radians().cos());
    }
}

#[test]
fn rod_cone_limits_swing_under_gravity() {
    let mut r = rig(
        "RodConstraint",
        v(0.0, 30.0, 0.0),
        v(5.0, 30.0, 0.0),
        Vector3::ZERO,
        &[
            ("Length", Variant::Float(5.0)),
            ("LimitsEnabled", Variant::Bool(true)),
            ("LimitAngle0", Variant::Float(20.0)),
            ("LimitAngle1", Variant::Float(180.0)),
        ],
    );
    r.run(1.0);
    let offset = r.cframe(r.body).position - r.cframe(r.anchor).position;
    let angle = (-offset.y).atan2(offset.x).to_degrees();
    assert!((15.0..22.0).contains(&angle), "angle {angle}");
}

#[test]
fn winch_reels_in_without_pushing_or_exceeding_speed() {
    for (target, force, expected) in [(3.0, 1000.0, 5.0), (8.0, 1000.0, 6.0), (3.0, 0.0, 6.0)] {
        let mut r = rig(
            "RopeConstraint",
            v(0.0, 30.0, 0.0),
            v(6.0, 30.0, 0.0),
            Vector3::ZERO,
            &[
                ("Length", Variant::Float(10.0)),
                ("WinchEnabled", Variant::Bool(true)),
                ("WinchTarget", Variant::Float(target)),
                ("WinchSpeed", Variant::Float(2.0)),
                ("WinchForce", Variant::Float(force)),
            ],
        );
        let ws = r.dm.find_service("Workspace").unwrap();
        r.dm.set_property(ws, "Gravity", Variant::Float(0.0))
            .unwrap();
        r.run(0.5);
        assert!((r.gap() - expected).abs() < 0.1, "gap {}", r.gap());
    }
}

#[test]
fn taut_rope_rebounds_only_when_separating() {
    for (speed, expected) in [(10.0, 4.5), (-10.0, 4.0)] {
        let mut r = rig(
            "RopeConstraint",
            v(0.0, 30.0, 0.0),
            v(5.0, 30.0, 0.0),
            Vector3::ZERO,
            &[
                ("Length", Variant::Float(5.0)),
                ("Restitution", Variant::Float(0.5)),
            ],
        );
        let ws = r.dm.find_service("Workspace").unwrap();
        r.dm.set_property(ws, "Gravity", Variant::Float(0.0))
            .unwrap();
        r.push(v(speed, 0.0, 0.0), Vector3::ZERO);
        r.run(0.1);
        assert!((r.gap() - expected).abs() < 0.1, "gap {}", r.gap());
    }
}

#[test]
fn rope_lets_a_part_fall_until_taut_then_holds_its_length() {
    let mut r = rig(
        "RopeConstraint",
        v(0.0, 30.0, 0.0),
        v(4.0, 30.0, 0.0),
        Vector3::ZERO,
        &[("Length", Variant::Float(5.0))],
    );
    r.run(0.1);
    assert!(r.gap() < 5.05);
    r.run(2.0);
    assert!(r.gap() < 5.3, "gap {}", r.gap());
    assert!(r.cframe(r.body).position.y < 29.0, "should have fallen");
}

#[test]
fn rod_supports_a_body_above_the_anchor_under_compression() {
    let mut r = rig(
        "RodConstraint",
        v(0.0, 30.0, 0.0),
        v(0.0, 35.0, 0.0),
        Vector3::ZERO,
        &[("Length", Variant::Float(5.0))],
    );
    r.push(v(0.0, -10.0, 0.0), Vector3::ZERO);
    r.run(0.2);
    let height = r.cframe(r.body).position.y;
    assert!((height - 35.0).abs() < 0.1, "height {height}");
}

#[test]
fn rod_keeps_an_exact_distance() {
    let mut r = rig(
        "RodConstraint",
        v(0.0, 30.0, 0.0),
        v(5.0, 30.0, 0.0),
        Vector3::ZERO,
        &[("Length", Variant::Float(5.0))],
    );
    r.run(2.0);
    assert!((r.gap() - 5.0).abs() < 0.3, "gap {}", r.gap());
    assert!(r.cframe(r.body).position.y < 29.0, "should have swung down");
}

#[test]
fn massless_part_welded_to_a_massful_one_adds_no_mass() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let heavy = part(&mut dm, v(0.0, 50.0, 0.0), Vector3::ONE, false);
    let light = part(&mut dm, v(3.0, 50.0, 0.0), v(2.0, 2.0, 2.0), false);
    let alone = part(&mut dm, v(20.0, 50.0, 0.0), v(2.0, 2.0, 2.0), false);
    for id in [light, alone] {
        dm.set_property(id, "Massless", Variant::Bool(true))
            .unwrap();
    }
    let weld = dm.create("WeldConstraint").unwrap();
    dm.set_property(weld, "Part0", Variant::Ref(Some(heavy)))
        .unwrap();
    dm.set_property(weld, "Part1", Variant::Ref(Some(light)))
        .unwrap();
    let ws = dm.get_service("Workspace").unwrap();
    dm.set_parent(weld, Some(ws)).unwrap();
    let mut w = PhysicsWorld::new();
    w.sync(&mut dm);
    assert!(w.mass(light).unwrap() < 0.001, "welded massless part");
    assert!((w.mass(heavy).unwrap() - 0.7).abs() < 0.01);
    assert!(
        (w.mass(alone).unwrap() - 5.6).abs() < 0.01,
        "lone part keeps mass"
    );
    dm.set_property(light, "Massless", Variant::Bool(false))
        .unwrap();
    w.sync(&mut dm);
    assert!((w.mass(light).unwrap() - 5.6).abs() < 0.01, "mass restored");
}

#[test]
fn ball_cone_limits_diagonal_swing_without_locking_twist() {
    let swing = |enabled, velocity| {
        let mut r = rig(
            "BallSocketConstraint",
            v(0., 30., 0.),
            v(0., 30., 0.),
            Vector3::ZERO,
            &[
                ("LimitsEnabled", Variant::Bool(enabled)),
                ("UpperAngle", Variant::Float(20.)),
            ],
        );
        r.push(Vector3::ZERO, velocity);
        let mut peak = 0.0_f32;
        for _ in 0..30 {
            r.run(1. / 60.);
            let rot = r.cframe(r.body).rotation;
            peak = peak.max(rot.x_axis.x.clamp(-1., 1.).acos().to_degrees());
        }
        (peak, r.cframe(r.body).rotation.y_axis.y)
    };
    let diagonal = v(0., 2., 2.);
    assert!(swing(false, diagonal).0 > 50.);
    let limited = swing(true, diagonal).0;
    assert!((18.0..23.0).contains(&limited), "{limited}");
    assert!(swing(true, v(3., 0., 0.)).1 < 0.5);
}
