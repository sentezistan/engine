//! Native engine API. One file per service or class family.
//!
//! To implement a member from Roblox's API: find (or create) the file for its class, write a
//! `fn(&Lua, &InstanceRef, MultiValue) -> Result<MultiValue>` and register it in that file's
//! `register`. `cargo run -p sentez-cli -- parity` then shows it as implemented.

pub(crate) mod animation;
mod arguments;
pub(crate) mod base_part;
mod bindable_event;
pub(crate) mod camera;
pub(crate) mod collection_service;
mod custom_resource;
pub mod coverage;
mod data_model;
mod file_system_service;
mod http_service;
mod instance;
mod model;
mod physics_service;
mod prefab;
pub(crate) mod pv_instance;
mod run_service;
mod scene_service;
mod selector;
mod service_provider;
mod teams;
mod workspace;
mod world_root;
pub(crate) use run_service::render_step;

use crate::instance::InstanceRef;
use mlua::{IntoLuaMulti, Lua, MultiValue};
use std::collections::HashMap;
use std::sync::OnceLock;

pub type MethodFn = fn(&Lua, &InstanceRef, MultiValue) -> mlua::Result<MultiValue>;

#[derive(Default)]
pub struct Registry {
    methods: HashMap<&'static str, HashMap<&'static str, MethodFn>>,
}

impl Registry {
    pub fn method(&mut self, class: &'static str, name: &'static str, f: MethodFn) {
        self.methods.entry(class).or_default().insert(name, f);
    }

    /// `chain` is the class followed by its superclasses.
    pub fn lookup(&self, chain: &[String], name: &str) -> Option<MethodFn> {
        chain
            .iter()
            .find_map(|c| self.methods.get(c.as_str())?.get(name).copied())
    }

    pub fn implemented(&self) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        self.methods
            .iter()
            .flat_map(|(c, m)| m.keys().map(move |n| (*c, *n)))
    }
}

pub fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut r = Registry::default();
        instance::register(&mut r);
        service_provider::register(&mut r);
        teams::register(&mut r);
        data_model::register(&mut r);
        file_system_service::register(&mut r);
        run_service::register(&mut r);
        scene_service::register(&mut r);
        collection_service::register(&mut r);
        custom_resource::register(&mut r);
        prefab::register(&mut r);
        bindable_event::register(&mut r);
        world_root::register(&mut r);
        physics_service::register(&mut r);
        workspace::register(&mut r);
        base_part::register(&mut r);
        pv_instance::register(&mut r);
        model::register(&mut r);
        http_service::register(&mut r);
        animation::register(&mut r);
        camera::register(&mut r);
        r
    })
}

/// Shorthand for handlers: convert a Rust value into the multi-value return.
pub(crate) fn ret<T: IntoLuaMulti>(lua: &Lua, v: T) -> mlua::Result<MultiValue> {
    v.into_lua_multi(lua)
}
