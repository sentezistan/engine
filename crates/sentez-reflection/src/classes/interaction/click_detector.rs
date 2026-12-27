class!(ClickDetector: Instance [] {
    prop CursorIcon: DataType ContentId in "Image" [] (None None) [save load];
    prop CursorIconContent: DataType Content in "Image" [] (None None) [save load];
    prop MaxActivationDistance: Primitive float in "Data" [] (None None) [save load] = d::float(32.0);
    event MouseClick(playerWhoClicked: Class Player) [] (None);
    event MouseHoverEnter(playerWhoHovered: Class Player) [] (None);
    event MouseHoverLeave(playerWhoHovered: Class Player) [] (None);
    event RightMouseClick(playerWhoClicked: Class Player) [] (None);
    event mouseClick(playerWhoClicked: Class Player) [Deprecated] (None);
})
