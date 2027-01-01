//! Project input configuration. Pressed buttons and runtime overrides belong to the VM.
use crate::DataModel;
use sentez_types::{names as n, Variant};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Devices {
    pub keyboard: Vec<String>,
    pub mouse: Vec<String>,
    pub controller: String,
    pub middle: String,
    pub control: String,
    pub begin: String,
    pub end: String,
    pub cancel: String,
    pub retry_ms: u64,
    pub buttons: BTreeMap<String, u32>,
    pub invalid_name: String,
    pub invalid_context: String,
    pub invalid_input: String,
}

pub static DEVICES: LazyLock<Devices> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/config/engine/input_actions.toml"))
        .expect(stringify!(DEVICES))
});

impl Devices {
    pub fn inputs(&self) -> impl Iterator<Item = &String> {
        self.keyboard
            .iter()
            .chain(&self.mouse)
            .chain(self.buttons.keys())
    }
}

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct ActionMap {
    pub initial: String,
    pub contexts: BTreeMap<String, BTreeMap<String, String>>,
}

fn valid(name: &str) -> bool {
    !name.is_empty() && name.trim() == name && !name.chars().any(char::is_control)
}

impl ActionMap {
    pub fn read(dm: &DataModel) -> Result<Self, String> {
        let Some(Variant::String(source)) = dm
            .find_service(n::ContextActionService)
            .and_then(|id| dm.property(id, n::ActionMap))
        else {
            return Ok(Self::default());
        };
        if source.is_empty() {
            return Ok(Self::default());
        }
        let map: Self = toml::from_str(&source).map_err(|e| e.to_string())?;
        if !map.initial.is_empty() && !map.contexts.contains_key(&map.initial) {
            return Err(DEVICES.invalid_context.clone());
        }
        for (context, actions) in &map.contexts {
            if !valid(context) {
                return Err(DEVICES.invalid_name.clone());
            }
            for (input, action) in actions {
                Self::validate(context, input, action)?;
            }
        }
        Ok(map)
    }

    fn validate(context: &str, input: &str, action: &str) -> Result<(), String> {
        if !valid(context) || !valid(action) {
            return Err(DEVICES.invalid_name.clone());
        }
        if !DEVICES.inputs().any(|button| button == input) {
            return Err(DEVICES.invalid_input.clone());
        }
        Ok(())
    }

    pub fn bind(&mut self, context: &str, input: &str, action: &str) -> Result<(), String> {
        Self::validate(context, input, action)?;
        if self.contexts.is_empty() {
            self.initial = context.into();
        }
        self.contexts
            .entry(context.into())
            .or_default()
            .insert(input.into(), action.into());
        Ok(())
    }

    pub fn action(&self, context: &str, input: &str) -> Option<&str> {
        self.contexts.get(context)?.get(input).map(String::as_str)
    }

    pub fn write(&self, dm: &mut DataModel) -> Result<(), String> {
        let source = toml::to_string(self).map_err(|e| e.to_string())?;
        let id = dm
            .get_service(n::ContextActionService)
            .map_err(|e| e.to_string())?;
        dm.set_property(id, n::ActionMap, Variant::String(source))
            .map_err(|e| e.to_string())
    }
}
