//! Temporary: the code definitions must equal the JSON they replace.
use crate::classes::GROUPS;
use crate::schema::{ClassDef, ParamDef, Security};
use serde_json::Value;

const SEC: fn(Security) -> String = |s| format!("{s:?}");

fn sec(v: &Value) -> &str {
    match v.as_str().unwrap_or("") {
        "" => "None",
        s => s,
    }
}
fn ty(v: &Value) -> (String, String) {
    let c = v["category"].as_str().unwrap();
    let c = match c {
        "Class" | "Enum" | "DataType" | "Group" => c,
        _ => "Primitive",
    };
    (c.into(), v["name"].as_str().unwrap().into())
}
fn tags(v: &Value) -> Vec<&str> {
    v["tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect()
}
fn params(defs: &[ParamDef], raw: &Value) {
    let raw = raw.as_array().cloned().unwrap_or_default();
    assert_eq!(defs.len(), raw.len());
    for (d, r) in defs.iter().zip(&raw) {
        assert_eq!(d.name, r["name"]);
        assert_eq!(
            (format!("{:?}", d.category), d.ty.to_owned()),
            ty(&r["type"])
        );
        assert_eq!(d.default, r["default"].as_str());
    }
}
fn check(def: &ClassDef, raw: &Value) {
    let name = def.name;
    let sup = raw["superclass"].as_str().filter(|s| *s != "<<<ROOT>>>");
    assert_eq!(def.superclass, sup, "{name}");
    assert_eq!(def.tags, tags(raw), "{name}");
    let member = |n: &str, kind: &str| {
        raw["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["name"] == n && m["kind"] == kind)
            .unwrap_or_else(|| panic!("{name}.{n} is not in the old schema"))
    };
    for p in def.properties {
        let m = member(p.name, "Property");
        let at = format!("{name}.{}", p.name);
        assert_eq!(
            (format!("{:?}", p.category), p.ty.to_owned()),
            ty(&m["type"]),
            "{at}"
        );
        assert_eq!(p.tags, tags(m), "{at}");
        assert_eq!(SEC(p.read), sec(&m["security_read"]), "{at}");
        assert_eq!(SEC(p.write), sec(&m["security_write"]), "{at}");
        assert_eq!(p.save, m["can_save"].as_bool().unwrap_or(false), "{at}");
        assert_eq!(p.load, m["can_load"].as_bool().unwrap_or(false), "{at}");
        assert_eq!(p.group, m["category"].as_str().unwrap_or("Data"), "{at}");
    }
    let returns = |r: (crate::ValueCategory, &str), m: &Value| {
        let old = m["returns"].get(0).map(ty);
        let old = old.unwrap_or(("Primitive".into(), "void".into()));
        assert_eq!((format!("{:?}", r.0), r.1.to_owned()), old);
    };
    for (list, kind) in [(def.functions, "Function"), (def.callbacks, "Callback")] {
        for f in list {
            let m = member(f.name, kind);
            assert_eq!(f.tags, tags(m), "{name}.{}", f.name);
            assert_eq!(SEC(f.read), sec(&m["security_read"]), "{name}.{}", f.name);
            params(f.params, &m["params"]);
            returns(f.returns, m);
        }
    }
    for e in def.events {
        let m = member(e.name, "Event");
        assert_eq!(e.tags, tags(m), "{name}.{}", e.name);
        assert_eq!(SEC(e.read), sec(&m["security_read"]), "{name}.{}", e.name);
        params(e.params, &m["params"]);
    }
}

#[test]
fn code_definitions_match_the_json_schema() {
    let json: Value =
        serde_json::from_str(include_str!("../../../data/schema/classes.json")).unwrap();
    let sources = || crate::SchemaSources {
        classes: include_str!("../../../data/schema/classes.json"),
        enums: include_str!("../../../data/schema/enums.json"),
        defaults: include_str!("../../../data/schema/defaults.json"),
        overrides: include_str!("../../../data/schema/default-overrides.json"),
    };
    let old = crate::ClassDb::from_schema(&sources()).unwrap();
    let mut new = crate::ClassDb::from_schema(&sources()).unwrap();
    new.apply(GROUPS);
    for def in GROUPS.iter().flat_map(|g| g.iter()) {
        let raw = json["classes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == def.name)
            .unwrap();
        check(def, raw);
        let concrete = old.is_creatable(def.name)
            || old.is_service(def.name)
            || !old
                .classes()
                .any(|c| c.superclass.as_deref() == Some(def.name));
        if concrete {
            for p in new.properties(def.name) {
                assert_eq!(
                    new.default_value(def.name, &p.name),
                    old.default_value(def.name, &p.name),
                    "{}.{}",
                    def.name,
                    p.name
                );
            }
        }
    }
}

#[test]
fn code_enums_match_the_json_schema() {
    let json: Value =
        serde_json::from_str(include_str!("../../../data/schema/enums.json")).unwrap();
    for def in crate::classes::ENUMS {
        let raw = json["enums"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["name"] == def.name)
            .unwrap();
        let old: Vec<(&str, i32)> = raw["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| {
                (
                    i["name"].as_str().unwrap(),
                    i["value"].as_i64().unwrap() as i32,
                )
            })
            .collect();
        assert_eq!(def.items, old.as_slice(), "{}", def.name);
    }
}
