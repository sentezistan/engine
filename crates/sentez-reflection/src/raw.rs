//! Serde mirror of the Sentez schema files in `data/schema/`.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct RawClasses {
    #[serde(default)]
    pub version: serde_json::Value,
    pub classes: Vec<RawClass>,
}

#[derive(Deserialize)]
pub struct RawEnums {
    pub enums: Vec<RawEnum>,
}

#[derive(Deserialize)]
pub struct RawClass {
    pub name: String,
    pub superclass: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub members: Vec<RawMember>,
}

#[derive(Deserialize)]
pub struct RawValueType {
    pub category: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct RawParam {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: RawValueType,
    pub default: Option<String>,
}

#[derive(Deserialize)]
pub struct RawMember {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub security_read: String,
    #[serde(rename = "type")]
    pub ty: Option<RawValueType>,
    #[serde(default)]
    pub returns: Vec<RawValueType>,
    #[serde(default)]
    pub params: Vec<RawParam>,
    pub category: Option<String>,
    #[serde(default)]
    pub can_save: bool,
}

#[derive(Deserialize)]
pub struct RawEnum {
    pub name: String,
    pub items: Vec<RawEnumItem>,
}

#[derive(Deserialize)]
pub struct RawEnumItem {
    pub name: String,
    pub value: i32,
}

#[derive(Deserialize)]
pub struct RawDefaultsFile {
    pub classes: HashMap<String, HashMap<String, serde_json::Value>>,
}
