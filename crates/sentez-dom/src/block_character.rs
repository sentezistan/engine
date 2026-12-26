//! The block `StarterCharacter`: an ordinary, editable model built from its data table on request.

use crate::character::CONFIG;
use crate::{DataModel, DomError};
use sentez_types::{names as n, CFrame, Color3, InstanceId, Variant, Vector3};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Table {
    root: Root,
    part_defaults: Defaults,
    palette: HashMap<String, (u8, u8, u8)>,
    core: Vec<Core>,
    sides: Vec<Side>,
    limb_defaults: LimbDefaults,
    limb: Vec<Limb>,
}
#[derive(Deserialize)]
struct Root {
    name: String,
    size: (f32, f32, f32),
}
#[derive(Deserialize)]
struct Defaults {
    can_collide: bool,
    massless: bool,
}
#[derive(Deserialize)]
struct Core {
    name: String,
    parent: String,
    offset: (f32, f32, f32),
    size: (f32, f32, f32),
    color: String,
}
#[derive(Deserialize)]
struct Side {
    prefix: String,
    sign: f32,
}
#[derive(Deserialize)]
struct LimbDefaults {
    width: f32,
}
#[derive(Deserialize)]
struct Limb {
    name: String,
    parent: String,
    sided_parent: bool,
    x: f32,
    y: f32,
    z: f32,
    length: f32,
    depth: f32,
    color: String,
}

struct Piece<'a> {
    name: String,
    parent: String,
    offset: Vector3,
    size: Vector3,
    color: &'a str,
}

fn vector((x, y, z): (f32, f32, f32)) -> Vector3 {
    Vector3::new(x, y, z)
}

/// Builds the block character, unparented, standing at the origin.
pub fn build(dm: &mut DataModel) -> Result<InstanceId, DomError> {
    let table: Table = toml::from_str(include_str!("../../../data/characters/primitive/rig.toml"))
        .map_err(|e| DomError::Rig(e.to_string()))?;
    let core = table.core.iter().map(|c| Piece {
        name: c.name.clone(),
        parent: c.parent.clone(),
        offset: vector(c.offset),
        size: vector(c.size),
        color: &c.color,
    });
    let limbs = table.sides.iter().flat_map(|side| {
        let width = table.limb_defaults.width;
        table.limb.iter().map(move |l| Piece {
            name: format!("{}{}", side.prefix, l.name),
            parent: if l.sided_parent {
                format!("{}{}", side.prefix, l.parent)
            } else {
                l.parent.clone()
            },
            offset: Vector3::new(side.sign * l.x, l.y, l.z),
            size: Vector3::new(width, l.length, l.depth),
            color: &l.color,
        })
    });
    let model = dm.create(n::Model)?;
    dm.set_property(
        model,
        n::Name,
        Variant::String(CONFIG.starter_character.clone()),
    )?;
    let root = part(dm, model, &table.root.name, vector(table.root.size))?;
    dm.set_property(root, n::Transparency, Variant::Float(1.0))?;
    dm.set_property(model, n::PrimaryPart, Variant::Ref(Some(root)))?;
    let mut placed = HashMap::from([(table.root.name.clone(), (root, Vector3::ZERO))]);
    for piece in core.chain(limbs) {
        let (base, at) = *placed
            .get(&piece.parent)
            .ok_or_else(|| DomError::Rig(format!("{} has no parent", piece.name)))?;
        let id = part(dm, model, &piece.name, piece.size)?;
        let &(r, g, b) = table
            .palette
            .get(piece.color)
            .ok_or_else(|| DomError::Rig(format!("unknown colour {}", piece.color)))?;
        dm.set_property(id, n::Color, Variant::Color3(Color3::from_rgb(r, g, b)))?;
        dm.set_property(
            id,
            n::CanCollide,
            Variant::Bool(table.part_defaults.can_collide),
        )?;
        dm.set_property(id, n::Massless, Variant::Bool(table.part_defaults.massless))?;
        let cf = CFrame::from_position(piece.offset);
        dm.set_property(id, n::CFrame, Variant::CFrame(cf))?;
        let joint = dm.create(n::Motor6D)?;
        dm.set_parent(joint, Some(id))?;
        dm.set_property(joint, n::Part0, Variant::Ref(Some(base)))?;
        dm.set_property(joint, n::Part1, Variant::Ref(Some(id)))?;
        let c0 = CFrame::from_position(at).inverse().mul_cframe(cf);
        dm.set_property(joint, n::C0, Variant::CFrame(c0))?;
        placed.insert(piece.name, (id, piece.offset));
    }
    let humanoid = dm.create(n::Humanoid)?;
    dm.set_parent(humanoid, Some(model))?;
    let animator = dm.create(n::Animator)?;
    dm.set_parent(animator, Some(humanoid))?;
    Ok(model)
}

fn part(
    dm: &mut DataModel,
    model: InstanceId,
    name: &str,
    size: Vector3,
) -> Result<InstanceId, DomError> {
    let id = dm.create(n::Part)?;
    dm.set_property(id, n::Name, Variant::String(name.to_owned()))?;
    dm.set_property(id, n::Size, Variant::Vector3(size))?;
    dm.set_parent(id, Some(model))?;
    Ok(id)
}
