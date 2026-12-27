class!(ProximityPrompt: Instance [] {
    prop ActionText: Primitive string in "Data" [] (None None) [save load] = d::string("Interact");
    prop AutoLocalize: Primitive bool in "Localization" [] (None None) [save load] = d::boolean(true);
    prop ClickablePrompt: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop Enabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop Exclusivity: Enum ProximityPromptExclusivity in "Data" [] (None None) [save load];
    prop GamepadKeyCode: Enum KeyCode in "Data" [] (None None) [save load] = d::item("KeyCode", 1000);
    prop HoldDuration: Primitive float in "Data" [] (None None) [save load];
    prop KeyboardKeyCode: Enum KeyCode in "Data" [] (None None) [save load] = d::item("KeyCode", 101);
    prop MaxActivationDistance: Primitive float in "Data" [] (None None) [save load] = d::float(10.0);
    prop MaxIndicatorDistance: Primitive float in "Data" [] (None None) [save load];
    prop ObjectText: Primitive string in "Data" [] (None None) [save load];
    prop RequiresLineOfSight: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop RootLocalizationTable: ExternalClass LocalizationTable in "Localization" [] (None None) [save load];
    prop Style: Enum ProximityPromptStyle in "Data" [] (None None) [save load];
    prop UIOffset: DataType Vector2 in "Data" [] (None None) [save load];
    fn InputHoldBegin() -> Primitive null [] (None);
    fn InputHoldEnd() -> Primitive null [] (None);
    event IndicatorHidden() [] (None);
    event IndicatorShown() [] (None);
    event PromptButtonHoldBegan(playerWhoTriggered: Class Player) [] (None);
    event PromptButtonHoldEnded(playerWhoTriggered: Class Player) [] (None);
    event PromptHidden() [] (None);
    event PromptShown(inputType: Enum ProximityPromptInputType) [] (None);
    event TriggerEnded(playerWhoTriggered: Class Player) [] (None);
    event Triggered(playerWhoTriggered: Class Player) [] (None);
})
