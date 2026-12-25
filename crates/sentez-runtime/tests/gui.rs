use sentez_dom::gui::{layout, screens};
use sentez_project::{place, templates};
use sentez_runtime::Game;
use sentez_types::{names, Rect, UDim2, Variant, Vector2};

#[test]
fn play_lays_out_the_player_copy_of_starter_gui() {
    let t = templates::builtin()
        .into_iter()
        .find(|t| t.name == "Baseplate")
        .unwrap();
    let mut dm = templates::instantiate(sentez_reflection::embedded(), &t).unwrap();
    let starter = dm.get_service(names::StarterGui).unwrap();
    let gui = dm.create(names::ScreenGui).unwrap();
    dm.set_parent(gui, Some(starter)).unwrap();
    let frame = dm.create(names::Frame).unwrap();
    dm.set_parent(frame, Some(gui)).unwrap();
    let size = UDim2::new(0.5, 0, 0.0, 40);
    dm.set_property(frame, names::Size, Variant::UDim2(size))
        .unwrap();

    let game = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    assert!(screens(&game.dm.borrow(), true).is_empty());
    game.start();
    game.tick(1. / 60.);
    let dm = game.dm.borrow();
    let shown = screens(&dm, true);
    assert_eq!(shown.len(), 1);
    assert_ne!(shown, screens(&dm, false));
    for (width, height) in [(800.0, 600.0), (1280.0, 720.0)] {
        let elements = layout(&dm, &shown, Vector2::new(width, height));
        assert_eq!(elements.len(), 1);
        let expected = Rect::new(Vector2::ZERO, Vector2::new(width / 2.0, 40.0));
        assert_eq!(elements[0].rect, expected);
    }
}
