use super::*;
use crate::DataModel;
use sentez_types::{names, Variant};

#[test]
fn part_brick_color_follows_color_both_ways() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let part = dm.create(names::Part).unwrap();
    // The default part colour is "Medium stone grey".
    assert_eq!(
        dm.property(part, names::BrickColor),
        Some(Variant::Int(194))
    );
    dm.set_property(part, names::BrickColor, Variant::Int(21))
        .unwrap();
    assert_eq!(
        dm.property(part, names::Color),
        Some(Variant::Color3(Color3::from_rgb(196, 40, 28)))
    );
    dm.set_property(
        part,
        names::Color,
        Variant::Color3(Color3::from_rgb(14, 104, 170)),
    )
    .unwrap();
    assert_eq!(dm.property(part, names::BrickColor), Some(Variant::Int(23)));
}
