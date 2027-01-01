//! Immutable palette values. Project files keep the numeric identifier.

use super::{num, LColor3};
use mlua::{
    Function, Lua, MetaMethod, Table, UserData, UserDataFields, UserDataMethods, UserDataRef,
    Value, Variadic,
};
use sentez_dom::brick_color as palette;
use sentez_types::{names as n, text, Color3};

#[derive(Clone, Copy)]
pub struct LBrickColor(pub i64);

impl LBrickColor {
    fn entry(self) -> &'static sentez_dom::BrickColorChoice {
        palette::resolve(self.0)
    }
}

impl UserData for LBrickColor {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, n::BrickColor);
        for key in [n::Name, "name"] {
            fields.add_field_method_get(key, |lua, v| lua.create_string(&v.entry().name));
        }
        for key in [n::Number, "number"] {
            fields.add_field_method_get(key, |_, v| Ok(v.0));
        }
        fields.add_field_method_get(n::Color, |_, v| Ok(LColor3(v.entry().color())));
        fields.add_field_method_get("r", |_, v| Ok(v.entry().color().r));
        fields.add_field_method_get("g", |_, v| Ok(v.entry().color().g));
        fields.add_field_method_get("b", |_, v| Ok(v.entry().color().b));
    }

    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_meta_method(MetaMethod::ToString, |lua, v, ()| {
            lua.create_string(&v.entry().name)
        });
        methods.add_meta_method(MetaMethod::Eq, |_, v, other: UserDataRef<Self>| {
            Ok(v.0 == other.0)
        });
    }
}

fn construct(lua: &Lua, args: Variadic<Value>) -> mlua::Result<LBrickColor> {
    let invalid = || mlua::Error::runtime(text::get("luau_brick_color.expected"));
    let number = match args.as_slice() {
        [] => palette::fallback(),
        [Value::UserData(v)] => palette::nearest(v.borrow::<LColor3>().map_err(|_| invalid())?.0),
        [v] => {
            if let Some(number) = lua.coerce_number(v.clone())? {
                palette::resolve(number as i64).number
            } else if let Value::String(name) = v {
                palette::by_name(name.to_str()?.as_ref())
                    .map_or_else(palette::fallback, |c| c.number)
            } else {
                return Err(invalid());
            }
        }
        [r, g, b] => {
            let component = |v| num(v).map(|x| x as f32).ok_or_else(invalid);
            palette::nearest(Color3::new(component(r)?, component(g)?, component(b)?))
        }
        _ => return Err(invalid()),
    };
    Ok(LBrickColor(number))
}

pub(super) fn install(lua: &Lua) -> mlua::Result<()> {
    let api = lua.create_table()?;
    let new = lua.create_function(construct)?;
    api.set("new", new.clone())?;
    api.set(n::New, new)?;
    api.set(
        "palette",
        lua.create_function(|_, index: usize| {
            palette::palette()
                .get(index)
                .map(|c| LBrickColor(c.number))
                .ok_or_else(|| mlua::Error::runtime(text::get("luau_brick_color.index")))
        })?,
    )?;
    let random = lua
        .globals()
        .get::<Table>("math")?
        .get::<Function>("random")?;
    let choose = lua.create_function(move |_, ()| {
        let entries = palette::palette();
        let index = random.call::<usize>((0, entries.len() - 1))?;
        Ok(LBrickColor(entries[index].number))
    })?;
    api.set(n::Random, choose.clone())?;
    api.set("random", choose)?;
    for (name, &number) in palette::constructors() {
        api.set(
            name.as_str(),
            lua.create_function(move |_, ()| Ok(LBrickColor(number)))?,
        )?;
    }
    lua.globals().set(n::BrickColor, api)
}
