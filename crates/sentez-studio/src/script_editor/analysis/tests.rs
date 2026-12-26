use super::*;

fn run(src: &str) -> Analysis {
    analyze(src, &sentez_reflection::embedded())
}

fn messages(a: &Analysis) -> Vec<String> {
    a.diagnostics.iter().map(|d| d.message.clone()).collect()
}

#[test]
fn clean_code_has_no_diagnostics() {
    let a = run("local Players = game:GetService(\"Players\")\nlocal function greet(name)\n  print(\"hi \" .. name)\nend\nfor i = 1, 3 do greet(i) end\nPlayers.PlayerAdded:Connect(function(p) greet(p.Name) end)\n");
    assert!(messages(&a).is_empty(), "{:?}", messages(&a));
}

#[test]
fn syntax_errors_use_luau_wording_and_point_at_the_line() {
    let a = run("local x = 1\nif x then\n  print(x)\n");
    let e = a
        .diagnostics
        .iter()
        .find(|d| d.severity == Severity::Error)
        .unwrap();
    assert!(e.message.contains("'end'") && e.line >= 2, "{e:?}");
}

#[test]
fn unused_locals_and_unknown_globals_warn() {
    let a = run("local unused = 1\nlocal _skip = 2\nprint(missing)\n");
    let m = messages(&a);
    assert!(
        m.contains(&"Variable 'unused' is never used; prefix with '_' to silence".to_owned()),
        "{m:?}"
    );
    assert!(m.contains(&"Unknown global 'missing'".to_owned()), "{m:?}");
    assert_eq!(m.len(), 2, "{m:?}");
}

#[test]
fn scopes_hide_locals_after_their_block() {
    let a = run("do\n  local inner = 1\n  print(inner)\nend\nprint(inner)\n");
    assert!(messages(&a).contains(&"Unknown global 'inner'".to_owned()));
}

#[test]
fn params_loop_variables_and_assigned_globals_are_known() {
    let a = run("function Add(a, b) return a + b end\ncounter = 0\nfor k, v in pairs({}) do print(k, v, counter, Add) end\n");
    assert!(messages(&a).is_empty(), "{:?}", messages(&a));
}

#[test]
fn visible_locals_follow_the_cursor_position() {
    let a = run("local a = 1\nlocal function f(x)\n  local y = 2\n  return x + y\nend\n");
    let at = a.tokens.len() - 3;
    let names: Vec<&str> = a
        .visible_locals(at)
        .iter()
        .map(|l| l.name.as_str())
        .collect();
    assert!(
        names.contains(&"a")
            && names.contains(&"f")
            && names.contains(&"x")
            && names.contains(&"y"),
        "{names:?}"
    );
}
