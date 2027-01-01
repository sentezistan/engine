use super::*;

#[test]
fn schema_fields_use_typed_rows_and_do_not_shadow_real_properties() {
    let mut s = EditorSession::new();
    let (schema, a, b) = {
        let mut dm = s.dm.borrow_mut();
        let schema = dm.create(n::ResourceSchema).unwrap();
        let a = dm.create(n::CustomResource).unwrap();
        let b = dm.create(n::CustomResource).unwrap();
        for id in [a, b] {
            dm.set_property(id, n::Schema, Variant::Ref(Some(schema)))
                .unwrap();
        }
        for value in &config::ui_text().resource.defaults {
            dm.set_resource_field(schema, value.type_name(), Some(value.clone()))
                .unwrap();
        }
        dm.set_resource_field(schema, n::Name, Some(Variant::String("base".into())))
            .unwrap();
        (schema, a, b)
    };
    let mut rows = Vec::new();
    append_rows(&s.dm.borrow(), a, &mut rows);
    assert_eq!(rows.len(), config::ui_text().resource.defaults.len() + 1);
    assert!(rows.iter().any(|r| r.name == "@Name"));
    let edited = Variant::String("edited".into());
    super::super::apply(&mut s, &[a, b], "@Name", Edit::Whole(edited.clone()));
    for id in [a, b] {
        assert_eq!(s.dm.borrow().resource_field(id, n::Name).unwrap(), &edited);
        assert_eq!(s.dm.borrow().name(id), n::CustomResource);
    }
    s.undo();
    assert!(s.dm.borrow().attribute(a, n::Name).is_none());
    assert!(s.dm.borrow().attribute(b, n::Name).is_none());
    s.redo();
    super::super::apply(&mut s, &[a], "@Name", Edit::Reset);
    let dm = s.dm.borrow();
    assert_eq!(dm.attribute(a, n::Name), None);
    assert_eq!(dm.resource_field(a, n::Name).ok(), dm.attribute(schema, n::Name));
    assert_eq!(dm.attribute(b, n::Name), Some(&edited));
}
