//! Files with classes or properties this build does not support lose nothing.
use sentez_project::place::{from_json, import_model, selection_to_json, to_json};
use serde_json::{json, Value};

fn place() -> String {
    json!({
        "format": "sentez-engine-place", "version": 1, "api_version": "1",
        "children": [
            {"key": 1, "class": "Workspace", "children": [
                {"key": 2, "class": "Model", "props": {"PrimaryPart": {"Ref": 4}, "FutureLink": {"Ref": 3}}, "children": [
                    {"key": 3, "class": "Part", "props": {"FutureFlag": {"Bool": true}}},
                    {"key": 4, "class": "FutureClass", "props": {"Power": {"Int": 7}, "Target": {"Ref": 3}},
                     "children": [{"key": 5, "class": "Part"}]}
                ]}
            ]},
            {"key": 6, "class": "FutureService"}
        ]
    })
    .to_string()
}

fn find<'a>(node: &'a Value, class: &str) -> Option<&'a Value> {
    if node["class"] == class {
        return Some(node);
    }
    node["children"]
        .as_array()?
        .iter()
        .find_map(|c| find(c, class))
}

fn check(text: &str) {
    let file: Value = serde_json::from_str(text).unwrap();
    let model = find(&file, "Model").unwrap();
    let part = find(model, "Part").unwrap();
    let future = find(&file, "FutureClass").unwrap();
    assert_eq!(part["props"]["FutureFlag"], json!({"Bool": true}));
    assert_eq!(future["props"]["Power"], json!({"Int": 7}));
    assert_eq!(future["props"]["Target"]["Ref"], part["key"]);
    assert_eq!(model["props"]["PrimaryPart"]["Ref"], future["key"]);
    assert_eq!(model["props"]["FutureLink"]["Ref"], part["key"]);
    assert_eq!(future["children"][0]["class"], "Part");
}

#[test]
fn unsupported_content_survives_save_and_reload() {
    let db = sentez_reflection::embedded();
    let (dm, warnings) = from_json(db.clone(), &place()).unwrap();
    assert!(!warnings.is_empty());
    let saved = to_json(&dm).unwrap();
    check(&saved);
    let file: Value = serde_json::from_str(&saved).unwrap();
    assert!(
        find(&file["children"][1], "FutureService").is_some()
            || find(&file["children"][0], "FutureService").is_some()
    );
    let (again, _) = from_json(db, &saved).unwrap();
    assert_eq!(saved, to_json(&again).unwrap());
}

#[test]
fn copied_models_keep_unsupported_content() {
    let db = sentez_reflection::embedded();
    let (mut dm, _) = from_json(db, &place()).unwrap();
    let ws = dm.get_service("Workspace").unwrap();
    let model = dm.children(ws)[0];
    let text = selection_to_json(&dm, &[model]).unwrap();
    check(&text);
    import_model(&mut dm, &text, ws).unwrap();
    let saved: Value = serde_json::from_str(&to_json(&dm).unwrap()).unwrap();
    let copies = &find(&saved, "Workspace").unwrap()["children"];
    assert_eq!(copies.as_array().unwrap().len(), 2);
    for copy in copies.as_array().unwrap() {
        assert!(find(copy, "FutureClass").is_some());
    }
}

#[test]
fn unsupported_classes_cannot_be_created() {
    let mut dm = sentez_dom::DataModel::new(sentez_reflection::embedded());
    let error = dm.create("FutureClass").unwrap_err().to_string();
    assert!(error.contains("FutureClass"), "{error}");
}

#[test]
fn clipboard_and_duplicate_remap_opaque_links() {
    let (mut dm, _) = from_json(sentez_reflection::embedded(), &place()).unwrap();
    let ws = dm.get_service("Workspace").unwrap();
    let original = dm.children(ws)[0];
    let clip = dm.clone_forest(&[original]).unwrap();
    let copy = dm.clone_forest(&clip).unwrap()[0];
    dm.set_parent(copy, Some(ws)).unwrap();
    let saved: Value = serde_json::from_str(&to_json(&dm).unwrap()).unwrap();
    let models = find(&saved, "Workspace").unwrap()["children"]
        .as_array()
        .unwrap();
    assert_eq!(models.len(), 2);
    for model in models {
        check(&model.to_string());
    }
    assert_ne!(models[0]["key"], models[1]["key"]);
    assert_ne!(
        models[0]["children"][1]["key"],
        models[1]["children"][1]["key"]
    );
}

#[test]
fn exhausted_keys_fail_without_wrapping() {
    let (mut dm, _) = from_json(sentez_reflection::embedded(), &place()).unwrap();
    let ws = dm.get_service("Workspace").unwrap();
    let model = selection_to_json(&dm, &[dm.children(ws)[0]]).unwrap();
    dm.preserved_mut(ws).unwrap().max_key = u64::MAX;
    let id = dm.create("Part").unwrap();
    dm.set_parent(id, Some(ws)).unwrap();
    let before = dm.len();
    let error = import_model(&mut dm, &model, ws).unwrap_err();
    assert!(error.to_string().contains("Model key range exhausted"));
    assert_eq!(dm.len(), before);
    let error = to_json(&dm).unwrap_err();
    assert!(error.to_string().contains("Place key range exhausted"));
    assert!(dm.clone_forest(&[ws]).is_err());
}
