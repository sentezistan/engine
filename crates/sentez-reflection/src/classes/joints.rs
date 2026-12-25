//! Attachments, joints, constraints and body movers.

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
    class!(Attachment: Instance [] {
        prop Axis: DataType Vector3 in "Derived Data" [NotReplicated] (None None) [load];
        prop CFrame: DataType CFrame in "Transform" [] (None None) [save load];
        prop Orientation: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop Position: DataType Vector3 in "Transform" [Hidden NotReplicated] (None None) [];
        prop Rotation: DataType Vector3 in "Transform" [Hidden NotReplicated Deprecated] (None None) [];
        prop SecondaryAxis: DataType Vector3 in "Derived Data" [NotReplicated] (None None) [load];
        prop Visible: Primitive bool in "Appearance" [] (None None) [save load];
        prop WorldAxis: DataType Vector3 in "Derived World Data" [NotReplicated] (None None) [load];
        prop WorldCFrame: DataType CFrame in "Derived World Data" [NotReplicated] (None None) [load];
        prop WorldOrientation: DataType Vector3 in "Derived World Data" [Hidden NotReplicated] (None None) [];
        prop WorldPosition: DataType Vector3 in "Derived World Data" [Hidden NotReplicated] (None None) [];
        prop WorldRotation: DataType Vector3 in "Derived World Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop WorldSecondaryAxis: DataType Vector3 in "Derived World Data" [NotReplicated] (None None) [load];
        fn GetAxis() -> DataType Vector3 [Deprecated] (None);
        fn GetConstraints() -> DataType Instances [] (None);
        fn GetSecondaryAxis() -> DataType Vector3 [Deprecated] (None);
        fn SetAxis(axis: DataType Vector3) -> Primitive null [Deprecated] (None);
        fn SetSecondaryAxis(axis: DataType Vector3) -> Primitive null [Deprecated] (None);
    }),
    class!(BodyMover: Instance [NotCreatable Deprecated] {
    }),
    class!(Constraint: Instance [NotCreatable] {
        prop Active: Primitive bool in "Behavior" [ReadOnly NotReplicated] (None None) [];
        prop Attachment0: Class Attachment in "Attachments" [] (None None) [save load];
        prop Attachment1: Class Attachment in "Attachments" [] (None None) [save load];
        prop Color: DataType BrickColor in "Appearance" [] (None None) [save load] = d::int(23);
        prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop Visible: Primitive bool in "Appearance" [] (None None) [save load];
        fn GetDebugAppliedForce(bodyId: Primitive int) -> DataType Vector3 [Deprecated] (None);
        fn GetDebugAppliedTorque(bodyId: Primitive int) -> DataType Vector3 [Deprecated] (None);
    }),
    class!(JointInstance: Instance [NotCreatable] {
        prop Active: Primitive bool in "Behavior" [ReadOnly NotReplicated] (None None) [];
        prop C0: DataType CFrame in "Data" [] (None None) [save load];
        prop C1: DataType CFrame in "Data" [] (None None) [save load];
        prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop Part0: Class BasePart in "Data" [] (None None) [save load];
        prop Part1: Class BasePart in "Data" [] (None None) [save load];
        prop part1: Class BasePart in "Data" [Hidden NotReplicated Deprecated] (None None) [];
    }),
    class!(NoCollisionConstraint: Instance [] {
        prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop Part0: Class BasePart in "Parts" [] (None None) [save load];
        prop Part1: Class BasePart in "Parts" [] (None None) [save load];
    }),
    class!(WeldConstraint: Instance [] {
        prop Active: Primitive bool in "Behavior" [ReadOnly NotReplicated] (None None) [save];
        prop Enabled: Primitive bool in "Behavior" [NotReplicated] (None None) [load] = d::boolean(true);
        prop Part0: Class BasePart in "Parts" [NotReplicated] (None None) [load];
        prop Part1: Class BasePart in "Parts" [NotReplicated] (None None) [load];
    }),
    class!(AlignOrientation: Constraint [] {
        prop AlignType: Enum AlignType in "AlignOrientation" [] (None None) [save load] = d::item("AlignType", 5);
        prop CFrame: DataType CFrame in "TargetOrientation" [] (None None) [save load];
        prop LookAtPosition: DataType Vector3 in "TargetOrientation" [NotReplicated] (None None) [];
        prop MaxAngularVelocity: Primitive float in "Compliance" [] (None None) [save load];
        prop MaxTorque: Primitive float in "Compliance" [] (None None) [save load] = d::float(10000.0);
        prop Mode: Enum OrientationAlignmentMode in "AlignmentMode" [] (None None) [save load] = d::item("OrientationAlignmentMode", 1);
        prop PrimaryAxis: DataType Vector3 in "TargetOrientation" [NotReplicated] (None None) [];
        prop PrimaryAxisOnly: Primitive bool in "AlignOrientation" [] (None None) [save load];
        prop ReactionTorqueEnabled: Primitive bool in "AlignOrientation" [] (None None) [save load];
        prop Responsiveness: Primitive float in "Compliance" [] (None None) [save load] = d::float(10.0);
        prop RigidityEnabled: Primitive bool in "AlignOrientation" [] (None None) [save load];
        prop SecondaryAxis: DataType Vector3 in "TargetOrientation" [NotReplicated] (None None) [];
    }),
    class!(AlignPosition: Constraint [] {
        default Color = d::int(194);
        prop ApplyAtCenterOfMass: Primitive bool in "AlignPosition" [] (None None) [save load];
        prop ForceLimitMode: Enum ForceLimitMode in "Compliance" [] (None None) [save load];
        prop ForceRelativeTo: Enum ActuatorRelativeTo in "Compliance" [] (None None) [save load] = d::item("ActuatorRelativeTo", 2);
        prop MaxAxesForce: DataType Vector3 in "Compliance" [] (None None) [save load] = d::vector3(10000.0, 10000.0, 10000.0);
        prop MaxForce: Primitive float in "Compliance" [] (None None) [save load] = d::float(10000.0);
        prop MaxVelocity: Primitive float in "Compliance" [] (None None) [save load];
        prop Mode: Enum PositionAlignmentMode in "AlignmentMode" [] (None None) [save load] = d::item("PositionAlignmentMode", 1);
        prop Position: DataType Vector3 in "AlignPosition" [] (None None) [save load];
        prop ReactionForceEnabled: Primitive bool in "AlignPosition" [] (None None) [save load];
        prop Responsiveness: Primitive float in "Compliance" [] (None None) [save load] = d::float(10.0);
        prop RigidityEnabled: Primitive bool in "AlignPosition" [] (None None) [save load];
    }),
    class!(AngularVelocity: Constraint [] {
        prop AngularVelocity: DataType Vector3 in "Torque" [] (None None) [save load];
        prop MaxTorque: Primitive float in "Torque" [] (None None) [save load];
        prop ReactionTorqueEnabled: Primitive bool in "Torque" [] (None None) [save load];
        prop RelativeTo: Enum ActuatorRelativeTo in "Torque" [] (None None) [save load] = d::item("ActuatorRelativeTo", 2);
    }),
    class!(AnimationConstraint: Constraint [] {
        prop AngularDamping: Primitive float in "Compliance" [] (None None) [save load] = d::float(1.0);
        prop AngularStrength: Primitive float in "Compliance" [] (None None) [save load] = d::float(1.0);
        prop C0: DataType CFrame in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop C1: DataType CFrame in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop IsKinematic: Primitive bool in "Data" [] (None None) [save load];
        prop LinearDamping: Primitive float in "Compliance" [] (None None) [save load] = d::float(1.0);
        prop LinearStrength: Primitive float in "Compliance" [] (None None) [save load] = d::float(1.0);
        prop MaxForce: Primitive float in "Compliance" [] (None None) [save load] = d::float(10000.0);
        prop MaxTorque: Primitive float in "Compliance" [] (None None) [save load] = d::float(10000.0);
        prop Part0: Class BasePart in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop Part1: Class BasePart in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop Transform: DataType CFrame in "Data" [] (None None) [save load];
    }),
    class!(BallSocketConstraint: Constraint [] {
        default Color = d::int(1009);
        prop LimitsEnabled: Primitive bool in "BallSocket" [] (None None) [save load];
        prop MaxFrictionTorque: Primitive float in "Friction" [] (None None) [];
        prop Radius: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
        prop Restitution: Primitive float in "Limits" [] (None None) [save load];
        prop TwistLimitsEnabled: Primitive bool in "Limits" [] (None None) [save load];
        prop TwistLowerAngle: Primitive float in "TwistLimits" [] (None None) [save load] = d::float(-45.0);
        prop TwistUpperAngle: Primitive float in "TwistLimits" [] (None None) [save load] = d::float(45.0);
        prop UpperAngle: Primitive float in "Limits" [] (None None) [save load] = d::float(45.0);
    }),
    class!(BodyAngularVelocity: BodyMover [Deprecated] {
        prop AngularVelocity: DataType Vector3 in "Goals" [] (None None) [save load] = d::vector3(0.0, 2.0, 0.0);
        prop MaxTorque: DataType Vector3 in "Goals" [] (None None) [save load] = d::vector3(4000.0, 4000.0, 4000.0);
        prop P: Primitive float in "Goals" [] (None None) [save load] = d::float(1250.0);
        prop angularvelocity: DataType Vector3 in "Goals" [NotReplicated Deprecated] (None None) [load];
        prop maxTorque: DataType Vector3 in "Goals" [NotReplicated Deprecated] (None None) [load];
    }),
    class!(BodyForce: BodyMover [Deprecated] {
        prop Force: DataType Vector3 in "Goals" [] (None None) [save load] = d::vector3(0.0, 1.0, 0.0);
        prop force: DataType Vector3 in "Goals" [NotReplicated Deprecated] (None None) [load];
    }),
    class!(BodyGyro: BodyMover [Deprecated] {
        prop CFrame: DataType CFrame in "Goals" [] (None None) [save load];
        prop D: Primitive float in "Goals" [] (None None) [save load] = d::float(500.0);
        prop MaxTorque: DataType Vector3 in "Goals" [] (None None) [save load] = d::vector3(400000.0, 0.0, 400000.0);
        prop P: Primitive float in "Goals" [] (None None) [save load] = d::float(3000.0);
        prop cframe: DataType CFrame in "Goals" [NotReplicated Deprecated] (None None) [load];
        prop maxTorque: DataType Vector3 in "Goals" [NotReplicated Deprecated] (None None) [load];
    }),
    class!(BodyPosition: BodyMover [Deprecated] {
        prop D: Primitive float in "Goals" [] (None None) [save load] = d::float(1250.0);
        prop MaxForce: DataType Vector3 in "Goals" [] (None None) [save load] = d::vector3(4000.0, 4000.0, 4000.0);
        prop P: Primitive float in "Goals" [] (None None) [save load] = d::float(10000.0);
        prop Position: DataType Vector3 in "Goals" [] (None None) [save load] = d::vector3(0.0, 50.0, 0.0);
        prop maxForce: DataType Vector3 in "Goals" [NotReplicated Deprecated] (None None) [load];
        prop position: DataType Vector3 in "Goals" [NotReplicated Deprecated] (None None) [load];
        fn GetLastForce() -> DataType Vector3 [] (None);
        fn lastForce() -> DataType Vector3 [Deprecated] (None);
        event ReachedTarget() [] (None);
    }),
    class!(BodyVelocity: BodyMover [Deprecated] {
        prop MaxForce: DataType Vector3 in "Goals" [] (None None) [save load] = d::vector3(4000.0, 4000.0, 4000.0);
        prop P: Primitive float in "Goals" [] (None None) [save load] = d::float(1250.0);
        prop Velocity: DataType Vector3 in "Goals" [] (None None) [save load] = d::vector3(0.0, 2.0, 0.0);
        prop maxForce: DataType Vector3 in "Goals" [NotReplicated Deprecated] (None None) [load];
        prop velocity: DataType Vector3 in "Goals" [NotReplicated Deprecated] (None None) [load];
        fn GetLastForce() -> DataType Vector3 [] (None);
        fn lastForce() -> DataType Vector3 [] (None);
    }),
    class!(Bone: Attachment [] {
        prop Transform: DataType CFrame in "Transform" [NotReplicated] (None None) [load];
        prop TransformedCFrame: DataType CFrame in "Derived Data" [Hidden ReadOnly NotReplicated] (None None) [];
        prop TransformedWorldCFrame: DataType CFrame in "Derived World Data" [ReadOnly NotReplicated] (None None) [];
    }),
    class!(DynamicRotate: JointInstance [NotCreatable] {
        prop BaseAngle: Primitive float in "Data" [] (None None) [save load];
    }),
    class!(Glue: JointInstance [Deprecated] {
        prop F0: DataType Vector3 in "Data" [] (None None) [save load];
        prop F1: DataType Vector3 in "Data" [] (None None) [save load];
        prop F2: DataType Vector3 in "Data" [] (None None) [save load];
        prop F3: DataType Vector3 in "Data" [] (None None) [save load];
    }),
    class!(HingeConstraint: Constraint [] {
        default Color = d::int(1009);
        prop ActuatorType: Enum ActuatorType in "Hinge" [] (None None) [save load];
        prop AngularResponsiveness: Primitive float in "Servo" [] (None None) [save load] = d::float(45.0);
        prop AngularSpeed: Primitive float in "Servo" [] (None None) [save load];
        prop AngularVelocity: Primitive float in "Motor" [] (None None) [save load];
        prop CurrentAngle: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
        prop LimitsEnabled: Primitive bool in "Hinge" [] (None None) [save load];
        prop LowerAngle: Primitive float in "Limits" [] (None None) [save load] = d::float(-45.0);
        prop MotorMaxAcceleration: Primitive float in "Motor" [] (None None) [save load] = d::float(500000.0);
        prop MotorMaxTorque: Primitive float in "Motor" [] (None None) [save load];
        prop Radius: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
        prop Restitution: Primitive float in "Limits" [] (None None) [save load];
        prop ServoMaxTorque: Primitive float in "Servo" [] (None None) [save load];
        prop SoftlockServoUponReachingTarget: Primitive bool in "Servo" [Deprecated] (None None) [save load];
        prop TargetAngle: Primitive float in "Servo" [] (None None) [save load];
        prop UpperAngle: Primitive float in "Limits" [] (None None) [save load] = d::float(45.0);
    }),
    class!(LineForce: Constraint [] {
        prop ApplyAtCenterOfMass: Primitive bool in "LineForce" [] (None None) [save load];
        prop InverseSquareLaw: Primitive bool in "LineForce" [] (None None) [save load];
        prop Magnitude: Primitive float in "LineForce" [] (None None) [save load] = d::float(1000.0);
        prop MaxForce: Primitive float in "LineForce" [] (None None) [save load];
        prop ReactionForceEnabled: Primitive bool in "LineForce" [] (None None) [save load];
    }),
    class!(LinearVelocity: Constraint [] {
        default Color = d::int(26);
        prop ForceLimitMode: Enum ForceLimitMode in "Limits" [] (None None) [save load];
        prop ForceLimitsEnabled: Primitive bool in "Mode" [] (None None) [save load] = d::boolean(true);
        prop LineDirection: DataType Vector3 in "Line" [] (None None) [save load] = d::vector3(1.0, 0.0, 0.0);
        prop LineVelocity: Primitive float in "Line" [] (None None) [save load] = d::float(-0.0);
        prop MaxAxesForce: DataType Vector3 in "Limits" [] (None None) [save load] = d::vector3(1000.0, 1000.0, 1000.0);
        prop MaxForce: Primitive float in "Limits" [] (None None) [save load] = d::float(1000.0);
        prop MaxPlanarAxesForce: DataType Vector2 in "Limits" [] (None None) [save load] = d::vector2(1000.0, 1000.0);
        prop PlaneVelocity: DataType Vector2 in "Plane" [] (None None) [save load];
        prop PrimaryTangentAxis: DataType Vector3 in "Plane" [] (None None) [save load] = d::vector3(1.0, 0.0, 0.0);
        prop ReactionForceEnabled: Primitive bool in "Mode" [] (None None) [save load] = d::boolean(true);
        prop RelativeTo: Enum ActuatorRelativeTo in "Mode" [] (None None) [save load] = d::item("ActuatorRelativeTo", 2);
        prop SecondaryTangentAxis: DataType Vector3 in "Plane" [] (None None) [save load] = d::vector3(0.0, 1.0, 0.0);
        prop VectorVelocity: DataType Vector3 in "Vector" [] (None None) [save load];
        prop VelocityConstraintMode: Enum VelocityConstraintMode in "Mode" [] (None None) [save load] = d::item("VelocityConstraintMode", 2);
    }),
    class!(ManualSurfaceJointInstance: JointInstance [NotCreatable Deprecated] {
    }),
    class!(Motor: JointInstance [] {
        prop CurrentAngle: Primitive float in "Data" [NotReplicated] (None None) [load];
        prop DesiredAngle: Primitive float in "Data" [] (None None) [save load];
        prop MaxVelocity: Primitive float in "Data" [] (None None) [save load];
        fn SetDesiredAngle(value: Primitive float) -> Primitive null [] (None);
    }),
    class!(PlaneConstraint: Constraint [] {
        default Color = d::int(194);
    }),
    class!(RigidConstraint: Constraint [] {
        default Color = d::int(194);
    }),
    class!(RodConstraint: Constraint [] {
        default Color = d::int(26);
        prop CurrentDistance: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
        prop Length: Primitive float in "Rod" [] (None None) [save load] = d::float(5.0);
        prop LimitAngle0: Primitive float in "Limits" [] (None None) [save load] = d::float(90.0);
        prop LimitAngle1: Primitive float in "Limits" [] (None None) [save load] = d::float(90.0);
        prop LimitsEnabled: Primitive bool in "Rod" [] (None None) [save load];
        prop Thickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.1);
    }),
    class!(RopeConstraint: Constraint [] {
        default Color = d::int(25);
        prop CurrentDistance: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
        prop Length: Primitive float in "Rope" [] (None None) [save load] = d::float(5.0);
        prop Restitution: Primitive float in "Rope" [] (None None) [save load];
        prop Thickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.1);
        prop WinchEnabled: Primitive bool in "Rope" [] (None None) [save load];
        prop WinchForce: Primitive float in "Winch" [] (None None) [save load] = d::float(10000.0);
        prop WinchResponsiveness: Primitive float in "Winch" [] (None None) [save load] = d::float(45.0);
        prop WinchSpeed: Primitive float in "Winch" [] (None None) [save load] = d::float(2.0);
        prop WinchTarget: Primitive float in "Winch" [] (None None) [save load] = d::float(5.0);
    }),
    class!(Rotate: JointInstance [Deprecated] {
    }),
    class!(SlidingBallConstraint: Constraint [NotCreatable] {
        prop ActuatorType: Enum ActuatorType in "Slider" [] (None None) [save load];
        prop CurrentPosition: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
        prop LimitsEnabled: Primitive bool in "Slider" [] (None None) [save load];
        prop LinearResponsiveness: Primitive float in "Servo" [] (None None) [save load] = d::float(45.0);
        prop LowerLimit: Primitive float in "Limits" [] (None None) [save load];
        prop MotorMaxAcceleration: Primitive float in "Motor" [] (None None) [save load];
        prop MotorMaxForce: Primitive float in "Motor" [] (None None) [save load];
        prop Restitution: Primitive float in "Limits" [] (None None) [save load];
        prop ServoMaxForce: Primitive float in "Servo" [] (None None) [save load];
        prop Size: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.15);
        prop SoftlockServoUponReachingTarget: Primitive bool in "Servo" [Deprecated] (None None) [save load];
        prop Speed: Primitive float in "Servo" [] (None None) [save load];
        prop TargetPosition: Primitive float in "Servo" [] (None None) [save load];
        prop UpperLimit: Primitive float in "Limits" [] (None None) [save load] = d::float(5.0);
        prop Velocity: Primitive float in "Motor" [] (None None) [save load];
    }),
    class!(Snap: JointInstance [Deprecated] {
    }),
    class!(SpringConstraint: Constraint [] {
        default Color = d::int(200);
        prop Coils: Primitive float in "Appearance" [] (None None) [save load] = d::float(3.0);
        prop CurrentLength: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
        prop Damping: Primitive float in "Spring" [] (None None) [save load];
        prop FreeLength: Primitive float in "Spring" [] (None None) [save load] = d::float(1.0);
        prop LimitsEnabled: Primitive bool in "Spring" [] (None None) [save load];
        prop MaxForce: Primitive float in "Spring" [] (None None) [save load];
        prop MaxLength: Primitive float in "Limits" [] (None None) [save load] = d::float(5.0);
        prop MinLength: Primitive float in "Limits" [] (None None) [save load];
        prop Radius: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.4);
        prop Stiffness: Primitive float in "Spring" [] (None None) [save load];
        prop Thickness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.1);
    }),
    class!(Torque: Constraint [] {
        prop RelativeTo: Enum ActuatorRelativeTo in "Torque" [] (None None) [save load];
        prop Torque: DataType Vector3 in "Torque" [] (None None) [save load];
    }),
    class!(TorsionSpringConstraint: Constraint [] {
        default Color = d::int(200);
        prop Coils: Primitive float in "Appearance" [] (None None) [save load] = d::float(8.0);
        prop CurrentAngle: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
        prop Damping: Primitive float in "Spring" [] (None None) [save load] = d::float(0.01);
        prop LimitEnabled: Primitive bool in "Spring" [Hidden Deprecated] (None None) [save load];
        prop LimitsEnabled: Primitive bool in "Spring" [] (None None) [save load];
        prop MaxAngle: Primitive float in "Limits" [] (None None) [save load] = d::float(45.0);
        prop MaxTorque: Primitive float in "Spring" [] (None None) [save load];
        prop Radius: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.4);
        prop Restitution: Primitive float in "Limits" [] (None None) [save load];
        prop Stiffness: Primitive float in "Spring" [] (None None) [save load] = d::float(100.0);
    }),
    class!(UniversalConstraint: Constraint [] {
        default Color = d::int(1009);
        prop LimitsEnabled: Primitive bool in "Universal" [] (None None) [save load];
        prop MaxAngle: Primitive float in "Limits" [] (None None) [save load] = d::float(45.0);
        prop Radius: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.2);
        prop Restitution: Primitive float in "Limits" [] (None None) [save load];
    }),
    class!(VectorForce: Constraint [] {
        prop ApplyAtCenterOfMass: Primitive bool in "VectorForce" [] (None None) [save load];
        prop Force: DataType Vector3 in "VectorForce" [] (None None) [save load] = d::vector3(1000.0, 0.0, 0.0);
        prop RelativeTo: Enum ActuatorRelativeTo in "VectorForce" [] (None None) [save load];
    }),
    class!(VelocityMotor: JointInstance [] {
        prop CurrentAngle: Primitive float in "Data" [] (None None) [save load];
        prop DesiredAngle: Primitive float in "Data" [] (None None) [save load];
        prop Hole: Class Hole in "Data" [] (None None) [save load];
        prop MaxVelocity: Primitive float in "Data" [] (None None) [save load];
    }),
    class!(Weld: JointInstance [] {
    }),
    class!(CylindricalConstraint: SlidingBallConstraint [] {
        default Color = d::int(1009);
        prop AngularActuatorType: Enum ActuatorType in "Cylinder" [] (None None) [save load];
        prop AngularLimitsEnabled: Primitive bool in "Cylinder" [] (None None) [save load];
        prop AngularResponsiveness: Primitive float in "AngularServo" [] (None None) [save load] = d::float(45.0);
        prop AngularRestitution: Primitive float in "AngularLimits" [] (None None) [save load];
        prop AngularSpeed: Primitive float in "AngularServo" [] (None None) [save load];
        prop AngularVelocity: Primitive float in "AngularMotor" [] (None None) [save load];
        prop CurrentAngle: Primitive float in "Derived" [ReadOnly NotReplicated] (None None) [save];
        prop InclinationAngle: Primitive float in "Cylinder" [] (None None) [save load];
        prop LowerAngle: Primitive float in "AngularLimits" [] (None None) [save load] = d::float(-45.0);
        prop MotorMaxAngularAcceleration: Primitive float in "AngularMotor" [] (None None) [save load] = d::float(500000.0);
        prop MotorMaxTorque: Primitive float in "AngularMotor" [] (None None) [save load];
        prop RotationAxisVisible: Primitive bool in "Appearance" [] (None None) [save load];
        prop ServoMaxTorque: Primitive float in "AngularServo" [] (None None) [save load];
        prop SoftlockAngularServoUponReachingTarget: Primitive bool in "AngularServo" [Deprecated] (None None) [save load];
        prop TargetAngle: Primitive float in "AngularServo" [] (None None) [save load];
        prop UpperAngle: Primitive float in "AngularLimits" [] (None None) [save load] = d::float(45.0);
        prop WorldRotationAxis: DataType Vector3 in "Derived" [ReadOnly NotReplicated] (None None) [save];
    }),
    class!(ManualWeld: ManualSurfaceJointInstance [Deprecated] {
    }),
    class!(Motor6D: Motor [] {
        prop ChildName: Primitive string in "Animatable" [ReadOnly NotReplicated NotScriptable] (None None) [];
        prop ParentName: Primitive string in "Animatable" [ReadOnly NotReplicated NotScriptable] (None None) [];
        prop Transform: DataType CFrame in "Data" [Hidden NotReplicated] (None None) [];
    }),
    class!(PrismaticConstraint: SlidingBallConstraint [] {
        default Color = d::int(1009);
    }),
];
