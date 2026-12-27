class!(Motor: JointInstance [] {
    prop CurrentAngle: Primitive float in "Data" [NotReplicated] (None None) [load];
    prop DesiredAngle: Primitive float in "Data" [] (None None) [save load];
    prop MaxVelocity: Primitive float in "Data" [] (None None) [save load];
    fn SetDesiredAngle(value: Primitive float) -> Primitive null [] (None);
})
