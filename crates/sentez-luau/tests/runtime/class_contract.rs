//! Run the same lifecycle checks for every reflected class in a real Luau VM.
use super::*;

#[test]
fn reflected_class_lifecycle() {
    let db = sentez_reflection::embedded();
    let (runtime, log) = rt();
    let registry = sentez_luau::coverage_report();
    let mut classes: Vec<_> = db.classes().map(|c| c.name.as_str()).collect();
    classes.sort_unstable();
    for name in classes {
        let service = db.is_service(name);
        let creatable = db.is_creatable(name);
        let mut source = format!(
            r#"
            local name = "{name}"
            local ok, obj = pcall(Instance.new, name)
            assert(ok == {creatable}, name)
            if {service} then
                assert(not ok)
                obj = game:GetService(name)
                assert(game:GetService(name) == obj)
                assert(game:FindService(name) == obj and obj.Parent == game)
            elseif not ok then
                print(name)
                return
            else
                assert(obj.Parent == nil)
            end
            assert(obj.ClassName == name)
        "#
        );
        for base in db.ancestry(name) {
            source.push_str(&format!("assert(obj:IsA({:?}))\n", base.name));
        }
        source.push_str("print(name)");
        log.clear();
        runtime.run_source(&source, name, None).unwrap();
        let lines = log.lines();
        assert_eq!(
            lines.last().map(|l| l.text.as_str()),
            Some(name),
            "{name}: {lines:?}"
        );
        assert!(
            !lines.iter().any(|l| l.kind == LogKind::Error),
            "{name}: {lines:?}"
        );
        let (done, missing) = registry
            .by_class
            .get(name)
            .map_or((0, 0), |c| (c.implemented.len(), c.missing.len()));
        println!("LIFECYCLE {name} {service} {creatable} {done} {missing}");
    }
}
