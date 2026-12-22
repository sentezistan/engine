//! Spatial queries from scripts see edits made just before the call, across Play restarts.

use sentez_dom::DataModel;
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use std::cell::RefCell;
use std::rc::Rc;

const SETUP: &str = r#"
    local part = Instance.new("Part")
    part.Name = "Target"
    part.Anchored = true
    part.Size = Vector3.new(4, 4, 4)
    part.Position = Vector3.new(0, 0, 0)
    part.Parent = workspace
"#;

const PROBE: &str = r#"
    local function hit()
        local r = workspace:Raycast(Vector3.new(-10, 0, 0), Vector3.new(100, 0, 0))
        return r and r.Instance.Name or "none"
    end
    local p = workspace.Target
    local out = {hit()}
    p.Position = Vector3.new(0, 50, 0)
    table.insert(out, hit())
    p.Position = Vector3.new(0, 0, 0)
    table.insert(out, hit())
    p.CanQuery = false
    table.insert(out, hit())
    p.CanQuery = true
    p.Parent = nil
    table.insert(out, hit())
    p.Parent = workspace
    p.Size = Vector3.new(8, 4, 4)
    local r = workspace:Raycast(Vector3.new(-10, 0, 0), Vector3.new(100, 0, 0))
    table.insert(out, string.format("%.1f", r.Distance))
    print(table.concat(out, ","))
"#;

const EXPECTED: &str = "Target,none,Target,none,none,6.0";

fn play(dm: Rc<RefCell<DataModel>>, src: &str) -> Vec<String> {
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm, log.clone(), RunMode::Play).unwrap();
    rt.run_source(src, "test", None).ok();
    rt.step(1.0 / 60.0);
    log.lines().into_iter().map(|l| l.text).collect()
}

#[test]
fn queries_see_edits_made_just_before_them() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    play(dm.clone(), SETUP);
    assert_eq!(play(dm, PROBE), vec![EXPECTED]);
}

#[test]
fn stopping_and_starting_play_again_gives_the_same_answers() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    play(dm.clone(), SETUP);
    let saved = dm.borrow().clone();
    assert_eq!(play(dm, PROBE), vec![EXPECTED]);
    let again = Rc::new(RefCell::new(saved));
    assert_eq!(play(again, PROBE), vec![EXPECTED]);
}
