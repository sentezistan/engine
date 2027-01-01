//! Welds and constraints: reading them from the DataModel and turning them into rapier joints.

mod axis_drive;
pub(crate) mod ball_socket_constraint;
mod cylindrical_constraint;
mod hinge_constraint;
mod prismatic_constraint;
pub(crate) mod rod_constraint;
pub(crate) mod rope_constraint;
mod spring_constraint;
mod weld;
mod weld_constraint;

use crate::attachment::attachment;
use crate::config::Config;
use crate::convert::iso;
use crate::part_state::{float_prop, ref_prop};
use axis_drive::AxisDrive;
use rapier3d::math::Point;
use rapier3d::prelude::*;
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId, Variant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JointKind {
    Weld,
    WeldConstraint,
    Hinge,
    Ball,
    Prismatic,
    Cylindrical,
    Spring,
    Rope,
    Rod,
}

impl JointKind {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "weld" => Self::Weld,
            "weld_constraint" => Self::WeldConstraint,
            "hinge" => Self::Hinge,
            "ball" => Self::Ball,
            "prismatic" => Self::Prismatic,
            "cylindrical" => Self::Cylindrical,
            "spring" => Self::Spring,
            "rope" => Self::Rope,
            "rod" => Self::Rod,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct JointSpec {
    pub kind: JointKind,
    pub part0: InstanceId,
    pub part1: InstanceId,
    pub frame0: CFrame,
    pub frame1: CFrame,
    pub params: Vec<f32>,
    drives: Vec<AxisDrive>,
    pub(crate) socket: Option<ball_socket_constraint::Socket>,
}

fn enum_name(dm: &DataModel, id: InstanceId, prop: &str) -> Option<String> {
    let v = dm.property(id, prop)?;
    let Variant::Enum(e) = v else { return None };
    dm.db()
        .enum_info(&e.enum_name)
        .and_then(|i| i.by_value(e.value))
        .map(|i| i.name.clone())
}

fn flag(dm: &DataModel, id: InstanceId, name: &str) -> bool {
    dm.property(id, name)
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn frame_prop(dm: &DataModel, id: InstanceId, prop: &str) -> CFrame {
    dm.property(id, prop)
        .and_then(|v| v.as_cframe())
        .unwrap_or_default()
}

pub fn is_joint_class(dm: &DataModel, id: InstanceId, cfg: &Config) -> Option<JointKind> {
    let class = dm.class(id)?;
    JointKind::parse(cfg.joint_classes.get(class)?)
}

/// Returns `None` when the joint is disabled or incomplete.
pub fn read_spec(dm: &DataModel, id: InstanceId, kind: JointKind) -> Option<JointSpec> {
    if dm
        .property(id, sentez_types::names::Enabled)
        .and_then(|v| v.as_bool())
        == Some(false)
    {
        return None;
    }
    let (part0, part1, frame0, frame1, params) = match kind {
        JointKind::Weld | JointKind::WeldConstraint => {
            let p0 = ref_prop(dm, id, sentez_types::names::Part0)?;
            let p1 = ref_prop(dm, id, sentez_types::names::Part1)?;
            let (c0, c1) = if kind == JointKind::Weld {
                (
                    frame_prop(dm, id, sentez_types::names::C0),
                    frame_prop(dm, id, sentez_types::names::C1),
                )
            } else {
                (CFrame::IDENTITY, CFrame::IDENTITY)
            };
            (p0, p1, c0, c1, vec![])
        }
        _ => {
            let (p0, c0) = attachment(dm, id, sentez_types::names::Attachment0)?;
            let (p1, c1) = attachment(dm, id, sentez_types::names::Attachment1)?;
            let params = match kind {
                JointKind::Hinge | JointKind::Prismatic => vec![],
                JointKind::Cylindrical => {
                    vec![float_prop(dm, id, sentez_types::names::InclinationAngle, 0.).to_radians()]
                }
                JointKind::Ball => vec![],
                JointKind::Spring => spring_constraint::params(dm, id),
                JointKind::Rope => rope_constraint::params(dm, id),
                JointKind::Rod => rod_constraint::params(dm, id),
                JointKind::Weld | JointKind::WeldConstraint => unreachable!(),
            };
            (p0, p1, c0, c1, params)
        }
    };
    let drives = match kind {
        JointKind::Hinge => vec![hinge_constraint::angular(dm, id, false)],
        JointKind::Prismatic => vec![prismatic_constraint::linear(dm, id)],
        JointKind::Cylindrical => vec![
            prismatic_constraint::linear(dm, id),
            hinge_constraint::angular(dm, id, true),
        ],
        _ => Vec::new(),
    };
    Some(JointSpec {
        socket: (kind == JointKind::Ball).then(|| ball_socket_constraint::Socket::read(dm, id)),
        drives,
        kind,
        part0,
        part1,
        frame0,
        frame1,
        params,
    })
}

fn anchor(cf: CFrame) -> Point<Real> {
    Point::new(cf.position.x, cf.position.y, cf.position.z)
}

fn motor_force(max: f32) -> f32 {
    if max.is_finite() {
        max
    } else {
        f32::MAX
    }
}

/// `relative` is `part0.cframe:inverse() * part1.cframe`, used by `WeldConstraint`, which keeps
/// the offset the parts have when it starts.
pub fn build(spec: &JointSpec, relative: CFrame, cfg: &Config) -> GenericJoint {
    let mut joint = match spec.kind {
        JointKind::Weld => weld::build(spec),
        JointKind::WeldConstraint => weld_constraint::build(relative),
        JointKind::Hinge => hinge_constraint::build(spec),
        JointKind::Ball => ball_socket_constraint::build(spec),
        JointKind::Prismatic => prismatic_constraint::build(spec),
        JointKind::Cylindrical => cylindrical_constraint::build(spec),
        JointKind::Spring => spring_constraint::build(spec),
        JointKind::Rope => rope_constraint::build(spec),
        JointKind::Rod => rod_constraint::build(spec),
    };
    for drive in &spec.drives {
        if spec.inclined() && drive.axis == JointAxis::AngX {
            continue;
        }
        drive.apply(&mut joint, cfg.motor_velocity_gain);
    }
    joint
}
