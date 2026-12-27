class!(FormFactorPart: BasePart [NotCreatable] {
    prop FormFactor: Enum FormFactor in "Part" [NotReplicated Deprecated] (None None) [load] = d::item("FormFactor", 1);
    prop formFactor: Enum FormFactor in "Part" [Hidden NotReplicated Deprecated] (None None) [load];
})
