use sentez_project::{place, templates};
use sentez_runtime::Game;
mod appearance;
mod character_package;
mod controls;
mod humanoid;
mod places;
mod player_modules;
mod proximity_prompt;
mod starter_character;
fn key(g: &Game, k: &str, pressed: bool) {
    g.runtime
        .input(
            "Keyboard",
            k,
            if pressed { "Begin" } else { "End" },
            0.,
            0.,
            0.,
        )
        .unwrap();
}
fn frames(g: &Game, n: usize) {
    for _ in 0..n {
        g.tick(1. / 60.);
    }
}
fn lua(g: &Game, src: &str) {
    g.runtime.run_source(src, "probe", None).unwrap();
}
fn lines(g: &Game) -> Vec<String> {
    g.log.lines().into_iter().take(6).map(|l| l.text).collect()
}
fn last_line(g: &Game) -> String {
    g.log.lines().last().unwrap().text.trim().to_owned()
}

fn all_lines(g: &Game) -> Vec<String> {
    g.log.lines().into_iter().map(|l| l.text).collect()
}

fn baseplate() -> sentez_dom::DataModel {
    templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap()
}

/// Opts a place into the over-the-shoulder camera preset (the default is Roblox's orbit).
fn shoulder(dm: &mut sentez_dom::DataModel) {
    let players = dm.find_service("StarterPlayer").unwrap();
    let preset = sentez_types::Variant::String("tps_shoulder".into());
    dm.set_attribute(players, "CameraPreset", Some(preset));
}

fn player_scripts(dm: &sentez_dom::DataModel) -> sentez_types::InstanceId {
    sentez_dom::starters::container(dm, false).unwrap()
}

fn set_source(dm: &mut sentez_dom::DataModel, name: &str, from: &str, to: &str) {
    let id = sentez_dom::starters::existing(dm, player_scripts(dm), name).unwrap();
    let src = dm
        .property(id, "Source")
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    assert!(src.contains(from), "{name} lacks {from}");
    dm.set_property(
        id,
        "Source",
        sentez_types::Variant::String(src.replace(from, to)),
    )
    .unwrap();
}

fn start(dm: &sentez_dom::DataModel) -> Game {
    let g = Game::from_json(&place::to_json(dm).unwrap()).unwrap();
    g.start();
    g
}

fn walk_distance(g: &Game) -> f64 {
    let z = |g: &Game| {
        lua(
            g,
            "print(game.Players.LocalPlayer.Character.PrimaryPart.Position.Z)",
        );
        last_line(g).parse::<f64>().unwrap()
    };
    frames(g, 20);
    let before = z(g);
    key(g, "W", true);
    frames(g, 30);
    (z(g) - before).abs()
}
