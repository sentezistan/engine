use super::*;

#[test]
fn constructors_and_reflected_properties_share_the_palette() {
    let out = run(r#"
        local red = BrickColor.new(21)
        assert(typeof(red) == "BrickColor" and red.Name == "Bright red")
        assert(red == BrickColor.Red() and red == BrickColor.new(red.Name))
        assert(red == BrickColor.new(red.Color) and red == BrickColor.new(red.r, red.g, red.b))
        assert(red.Color == Color3.fromRGB(196, 40, 28))
        assert(BrickColor.palette(0) == BrickColor.White())
        assert(not pcall(function() BrickColor.palette(10000) end))
        assert(typeof(BrickColor.Random()) == "BrickColor")
        assert(BrickColor.new("missing") == BrickColor.Gray())
        local part = Instance.new("Part")
        assert(not part:IsPropertyModified("BrickColor"))
        part.BrickColor = red
        assert(part.Color == red.Color and part.brickColor == red)
        assert(part:IsPropertyModified("BrickColor"))
        part:ResetPropertyToDefault("BrickColor")
        assert(part.BrickColor == BrickColor.Gray())
        part.BrickColor = 23
        assert(part.Color == BrickColor.Blue().Color)
        local team = Instance.new("Team")
        team.TeamColor = red
        local rope = Instance.new("RopeConstraint")
        rope.Color = team.TeamColor
        assert(rope.Color == red)
        print(rope.Color, team.TeamColor.Number, typeof(part.Transparency))
    "#);
    assert_eq!(out, ["Bright red 21 number"]);
}

#[test]
fn palette_signal_only_fires_on_a_different_swatch() {
    let out = run(r#"
        local part = Instance.new("Part")
        local changes = 0
        part:GetPropertyChangedSignal("BrickColor"):Connect(function()
            changes += 1
        end)
        part.Color = Color3.fromRGB(13, 105, 172)
        part.Color = Color3.fromRGB(14, 104, 170)
        part.BrickColor = BrickColor.Red()
        task.wait()
        print(changes)
    "#);
    assert_eq!(out, ["2"]);
}
