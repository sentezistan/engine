use super::*;

#[test]
fn winch_clamps_response_and_respects_contact_slop() {
    let cfg = Config::load();
    let [min, max] = cfg.winch_response_range;
    let tension = |response| {
        let params = [10., 0., 4., 1000., 100000., response];
        pull(&params, 6., 0., 1., 0.01, &cfg)
    };
    assert_eq!(tension(0.), tension(min));
    assert_eq!(tension(max * 2.), tension(max));
    assert!(tension(max) > tension(min));
    let bounce = |gap| pull(&[10., 1.], gap, 2., 1., 0.01, &cfg);
    assert_eq!(bounce(10. - cfg.rope_contact_slop), 4.);
    assert_eq!(bounce(10. - cfg.rope_contact_slop * 2.), 0.);
}
