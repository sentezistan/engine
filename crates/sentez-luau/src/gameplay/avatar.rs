//! Spawn templates and per-join/per-character script copies.
use super::humanoid::{engine, service};
use crate::datatypes::{LCFrame, LColor3, LVector3};
use mlua::{AnyUserData as U, Lua, ObjectLike, Result, Table};
use sentez_types::{CFrame, Color3, Vector3 as V};

pub(super) fn config(lua: &Lua) -> Result<Table> {
    engine(lua)?.get::<Table>("config")?.get("player")
}
pub(super) fn create(lua: &Lua, class: &str, parent: &U) -> Result<U> {
    let o = engine(lua)?.call_function::<U>("create", class)?;
    o.set("Parent", parent)?;
    Ok(o)
}
pub(super) fn children(o: &U, recursive: bool) -> Result<Vec<U>> {
    o.call_method::<Table>(
        if recursive {
            "GetDescendants"
        } else {
            "GetChildren"
        },
        (),
    )?
    .sequence_values()
    .collect()
}
pub(super) fn find(o: &U, class: &str) -> Result<Option<U>> {
    o.call_method("FindFirstChildOfClass", class)
}
pub(super) fn copy(lua: &Lua, group: &str, dest: &U) -> Result<()> {
    let Some(src) =
        service(lua, "StarterPlayer")?.call_method::<Option<U>>("FindFirstChild", group)?
    else {
        return Ok(());
    };
    for item in children(&src, false)?.into_iter().rev() {
        if item.get::<bool>("Archivable")?
            && dest
                .call_method::<Option<U>>("FindFirstChild", item.get::<String>("Name")?)?
                .is_none()
        {
            item.call_method::<U>("Clone", ())?.set("Parent", dest)?
        }
    }
    Ok(())
}
pub(super) fn scripts(lua: &Lua, dest: &U) -> Result<()> {
    run_scripts(lua, children(dest, true)?)
}
pub(super) fn run_scripts(lua: &Lua, items: Vec<U>) -> Result<()> {
    for o in items {
        if (o.call_method::<bool>("IsA", "LocalScript")?
            || o.call_method::<bool>("IsA", "Script")?)
            && !o.get::<bool>("Disabled")?
        {
            engine(lua)?.call_function::<()>("run", (&o, o.get::<String>("Source")?))?
        }
    }
    Ok(())
}
fn triple<T: mlua::FromLua>(t: Table) -> Result<(T, T, T)> {
    let mut values = t.sequence_values();
    let mut next = || {
        values
            .next()
            .transpose()?
            .ok_or_else(|| mlua::Error::runtime("primitive_rig"))
    };
    Ok((next()?, next()?, next()?))
}
fn vector(t: Table) -> Result<V> {
    let (x, y, z) = triple(t)?;
    Ok(V::new(x, y, z))
}
fn primitive(lua: &Lua, cf: CFrame, layout: &Table) -> Result<(U, U)> {
    let model = engine(lua)?.call_function::<U>("create", "Model")?;
    let root = create(lua, "Part", &model)?;
    let spec = layout.get::<Table>("root")?;
    root.set("Name", spec.get::<String>("name")?)?;
    root.set("Size", LVector3(vector(spec.get("size")?)?))?;
    root.set("CFrame", LCFrame(cf))?;
    root.set("Transparency", 1)?;
    model.set("PrimaryPart", root)?;
    let defaults = layout.get::<Table>("part_defaults")?;
    let palette = layout.get::<Table>("palette")?;
    let add = |row: &Table, prefix: &str, offset: V, size: V| -> Result<()> {
        let part = create(lua, "Part", &model)?;
        part.set("Name", format!("{prefix}{}", row.get::<String>("name")?))?;
        part.set("Size", LVector3(size))?;
        let (r, g, b) = triple(palette.get(row.get::<String>("color")?)?)?;
        part.set("Color", LColor3(Color3::from_rgb(r, g, b)))?;
        part.set("CanCollide", defaults.get::<bool>("can_collide")?)?;
        part.set("Massless", defaults.get::<bool>("massless")?)?;
        let at = cf.mul_cframe(CFrame::from_position(offset));
        part.set("CFrame", LCFrame(at))?;
        let joint = create(lua, "Motor6D", &part)?;
        let parent = row.get::<String>("parent")?;
        let name = if row.get::<bool>("sided_parent")? {
            format!("{prefix}{parent}")
        } else {
            parent
        };
        let base = model.call_method::<U>("FindFirstChild", name)?;
        joint.set("Part0", &base)?;
        joint.set("Part1", part)?;
        joint.set(
            "C0",
            LCFrame(super::motion::frame(&base)?.inverse().mul_cframe(at)),
        )
    };
    for row in layout.get::<Table>("core")?.sequence_values::<Table>() {
        let row = row?;
        add(
            &row,
            "",
            vector(row.get("offset")?)?,
            vector(row.get("size")?)?,
        )?
    }
    let width = layout.get::<Table>("limb_defaults")?.get("width")?;
    for side in layout.get::<Table>("sides")?.sequence_values::<Table>() {
        let side = side?;
        for row in layout.get::<Table>("limb")?.sequence_values::<Table>() {
            let row = row?;
            add(
                &row,
                &side.get::<String>("prefix")?,
                V::new(
                    side.get::<f32>("sign")? * row.get::<f32>("x")?,
                    row.get("y")?,
                    row.get("z")?,
                ),
                V::new(width, row.get("length")?, row.get("depth")?),
            )?
        }
    }
    let h = create(lua, "Humanoid", &model)?;
    create(lua, "Animator", &h)?;
    Ok((model, h))
}
pub(super) fn spawn(lua: &Lua, cf: CFrame) -> Result<Option<(U, U)>> {
    let starter = service(lua, "StarterPlayer")?;
    let player = config(lua)?;
    let layout = engine(lua)?
        .get::<Table>("config")?
        .get::<Table>("primitive_rig")?;
    let settings = &*sentez_dom::character::CONFIG;
    let message = player
        .get::<Table>("messages")?
        .get::<String>("invalid_character")?;
    let invalid = || mlua::Error::runtime(message.clone());
    let Some(t) =
        starter.call_method::<Option<U>>("FindFirstChild", settings.starter_character.as_str())?
    else {
        return Ok(None);
    };
    if !t.call_method::<bool>("IsA", "Model")? || !t.get::<bool>("Archivable")? {
        return Err(invalid());
    }
    let source = find(&t, "Humanoid")?.ok_or_else(invalid)?;
    let key = settings.rig_attribute.as_str();
    if starter
        .call_method::<Option<String>>("GetAttribute", key)?
        .as_ref()
        == Some(&settings.primitive_rig)
        && source
            .call_method::<Option<String>>("GetAttribute", key)?
            .as_ref()
            == Some(&settings.default_rig)
    {
        let (c, h) = primitive(lua, cf, &layout)?;
        h.call_method::<()>("SetAttribute", (key, settings.primitive_rig.as_str()))?;
        return Ok(Some((c, h)));
    }
    let c = t.call_method::<U>("Clone", ())?;
    let h = find(&c, "Humanoid")?;
    let root = c
        .call_method::<Option<U>>("FindFirstChild", settings.root_name.as_str())?
        .or(c.get::<Option<U>>("PrimaryPart")?);
    if let (Some(h), Some(root)) = (h, root) {
        if root.call_method::<bool>("IsA", "BasePart")?
            && root.call_method::<bool>("IsDescendantOf", &c)?
        {
            if c.get::<Option<U>>("PrimaryPart")?.is_none() {
                c.set("PrimaryPart", root)?;
            }
            c.call_method::<()>("PivotTo", LCFrame(cf))?;
            return Ok(Some((c, h)));
        }
    }
    c.call_method::<()>("Destroy", ())?;
    Err(invalid())
}
