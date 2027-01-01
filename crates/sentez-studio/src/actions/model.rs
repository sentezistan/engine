use crate::session::{EditorSession, Tab};
use sentez_types::{names as n, InstanceId, Variant};
pub(crate) fn parts(s: &EditorSession) -> Vec<InstanceId> {
    let dm = s.dm.borrow();
    let mut ids = Vec::new();
    for &root in &s.selection {
        for id in std::iter::once(root).chain(dm.descendants(root)) {
            if dm.is_a(id, n::BasePart) && !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    ids
}
pub fn apply(s: &mut EditorSession, action: &str) {
    if s.is_playing() {
        return;
    }
    if action == "edit.all" {
        let dm = s.dm.borrow();
        if let Some(ws) = dm.find_service(n::Workspace) {
            s.selection = dm
                .children(ws)
                .iter()
                .copied()
                .filter(|&id| !dm.is_a(id, n::Terrain) && !dm.is_a(id, n::Camera))
                .collect();
        }
        return;
    }
    if action == "edit.format" {
        if let Tab::Script(id) = s.tab {
            let text = crate::script_editor::source_of(s, id);
            match stylua_lib::format_code(
                &text,
                Default::default(),
                None,
                stylua_lib::OutputVerification::Full,
            ) {
                Ok(output) => s.set_property(id, n::Source, Variant::String(output)),
                Err(e) => s.error(e.to_string()),
            }
        } else {
            s.error(sentez_types::text::get(
                "studio_model.open_a_script_document",
            ));
        }
        return;
    }
    let ids = parts(s);
    if ids.is_empty() || (ids.len() < 2 && action != "model.attachment") {
        s.error(sentez_types::text::get(
            "studio_model.select_the_required_parts",
        ));
        return;
    }
    let mut created = Vec::new();
    let result = s.try_edit(action, |dm| -> Result<(), sentez_dom::DomError> {
        let first = ids[0];
        let cf = |dm: &sentez_dom::DataModel, id| {
            dm.property(id, n::CFrame)
                .and_then(|v| v.as_cframe())
                .unwrap_or_default()
        };
        let attachment = |dm: &mut sentez_dom::DataModel, id| -> Result<_, sentez_dom::DomError> {
            let a = dm.create(n::Attachment)?;
            dm.set_parent(a, Some(id))?;
            Ok(a)
        };
        if action == "model.attachment" {
            for id in ids {
                created.push(attachment(dm, id)?);
            }
            return Ok(());
        }
        for &other in &ids[1..] {
            match action {
                "model.weld" | "model.rope" => {
                    let rope = action == "model.rope";
                    let joint = dm.create(if rope {
                        n::RopeConstraint
                    } else {
                        n::WeldConstraint
                    })?;
                    let links = if rope {
                        let length = (cf(dm, first).position - cf(dm, other).position).magnitude();
                        dm.set_property(joint, n::Length, Variant::Float(length.into()))?;
                        [
                            (n::Attachment0, attachment(dm, first)?),
                            (n::Attachment1, attachment(dm, other)?),
                        ]
                    } else {
                        [(n::Part0, first), (n::Part1, other)]
                    };
                    for (k, id) in links {
                        dm.set_property(joint, k, Variant::Ref(Some(id)))?;
                    }
                    dm.set_parent(joint, Some(first))?;
                }
                _ => {
                    let anchor = cf(dm, first).position;
                    let mut c = cf(dm, other);
                    match action {
                        "model.align_x" => c.position.x = anchor.x,
                        "model.align_y" => c.position.y = anchor.y,
                        _ => c.position.z = anchor.z,
                    };
                    dm.set_property(other, n::CFrame, Variant::CFrame(c))?;
                }
            }
        }
        Ok(())
    });
    if let Err(e) = result {
        s.error(e.to_string());
    } else if !created.is_empty() {
        s.selection = created;
    }
}
#[test]
fn model_commands_undo() {
    let mut s = EditorSession::new();
    apply(&mut s, "edit.all");
    assert!(s.selection.len() >= 2);
    let count_live = |s: &EditorSession| {
        let dm = s.dm.borrow();
        dm.descendants(dm.root()).len()
    };
    let before = count_live(&s);
    for (cmd, count) in [
        ("model.weld", 1),
        ("model.rope", 3),
        ("model.attachment", 2),
    ] {
        s.selection.truncate(2);
        apply(&mut s, cmd);
        assert_eq!(count_live(&s), before + count);
        if cmd == "model.attachment" {
            assert!(s
                .selection
                .iter()
                .all(|&id| s.dm.borrow().is_a(id, n::Attachment)));
        }
        s.undo();
        assert_eq!(count_live(&s), before);
    }
}
#[test]
fn format_luau_and_undo() {
    let mut s = EditorSession::new();
    let folder = sentez_dom::starters::container(&s.dm.borrow(), false).unwrap();
    let id = sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule").unwrap();
    let input = "local x:number=1;return x";
    s.set_property(id, n::Source, Variant::String(input.into()));
    s.open_script(id);
    s.history = Default::default();
    apply(&mut s, "edit.format");
    assert!(crate::script_editor::source_of(&s, id).contains("x: number = 1"));
    s.undo();
    assert_eq!(crate::script_editor::source_of(&s, id), input);
}
