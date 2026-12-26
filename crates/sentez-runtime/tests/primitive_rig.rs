//! The block character and the default player scripts take their values from `data/**`.
use sentez_project::{place, templates};
use sentez_runtime::Game;

fn spawned() -> Game {
    let mut dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let starter = dm.find_service("StarterPlayer").unwrap();
    let old = dm
        .find_first_child(starter, "StarterCharacter", false)
        .unwrap();
    dm.destroy(old);
    let block = sentez_dom::block_character::build(&mut dm).unwrap();
    dm.set_parent(block, Some(starter)).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    g.runtime
        .run_source("game.Players.LocalPlayer:LoadCharacter()", "probe", None)
        .unwrap();
    for _ in 0..10 {
        g.tick(1. / 60.);
    }
    g
}

fn eval(g: &Game, expr: &str) -> String {
    let before = g.log.lines().len();
    g.runtime
        .run_source(&format!("print({expr})"), "probe", None)
        .unwrap();
    g.log.lines()[before..]
        .last()
        .unwrap()
        .text
        .trim()
        .to_owned()
}

#[test]
fn rig_matches_the_data_table() {
    let g = spawned();
    let c = "game.Players.LocalPlayer.Character";
    assert_eq!(eval(&g, &format!("#{c}:GetChildren()")), "18");
    assert_eq!(eval(&g, &format!("{c}.RightFoot.Size")), "0.72, 0.38, 1.1");
    assert_eq!(eval(&g, &format!("{c}.Head.Color.R*255")), "255");
    assert_eq!(
        eval(&g, &format!("{c}.LeftUpperArm.Motor6D.Part0.Name")),
        "UpperTorso"
    );
    assert_eq!(
        eval(&g, &format!("{c}.HumanoidRootPart.Size")),
        "1.8, 2, 0.9"
    );
    assert_eq!(
        eval(&g, &format!("{c}.LeftHand.Motor6D.Part0.Name")),
        "LeftLowerArm"
    );
}

#[test]
fn movement_keys_come_from_config() {
    let g = spawned();
    g.runtime
        .input("Keyboard", "W", "Begin", 0., 0., 0.)
        .unwrap();
    let z0: f64 = eval(
        &g,
        "game.Players.LocalPlayer.Character.PrimaryPart.Position.Z",
    )
    .parse()
    .unwrap();
    for _ in 0..30 {
        g.tick(1. / 60.);
    }
    let z1: f64 = eval(
        &g,
        "game.Players.LocalPlayer.Character.PrimaryPart.Position.Z",
    )
    .parse()
    .unwrap();
    assert!((z1 - z0).abs() > 1., "W moved {z0} -> {z1}");
}
