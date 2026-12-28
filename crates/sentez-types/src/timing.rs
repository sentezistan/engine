//! Host cadence is independent of the fixed physics substep.
#[derive(serde::Deserialize)]
struct Timing {
    headless_hz: f64,
}
pub fn headless_hz() -> f64 {
    let timing: Timing = toml::from_str(include_str!("../../../data/config/engine/timing.toml"))
        .expect(stringify!(Timing));
    assert!(timing.headless_hz.is_finite() && timing.headless_hz > 0.);
    timing.headless_hz
}
#[test]
fn positive_interval() {
    assert!(headless_hz().recip() > 0.);
}
