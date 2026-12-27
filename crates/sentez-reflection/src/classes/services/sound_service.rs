class!(SoundService: Instance [NotCreatable Service] {
    prop AcousticSimulationEnabled: Primitive bool in "Data" [] (None None) [save load];
    prop AmbientReverb: Enum ReverbType in "Data" [] (None None) [save load];
    prop AudioApiByDefault: Enum RolloutState in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
    prop CharacterSoundsUseNewApi: Enum RolloutState in "Data" [] (None PluginSecurity) [save load];
    prop DefaultListenerLocation: Enum ListenerLocation in "Listening" [] (None None) [save load];
    prop DiffractionEnabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop DistanceFactor: Primitive float in "Data" [] (None None) [save load] = d::float(3.33);
    prop DopplerScale: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
    prop IsNewExpForAudioApiByDefault: Primitive bool in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
    prop ListenerCFrame: DataType CFrame in "Listening" [] (None None) [save load];
    prop ListenerObject: Class Instance in "Listening" [] (None None) [save load];
    prop ListenerType: Enum ListenerType in "Listening" [] (None None) [save load];
    prop OcclusionEnabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop RespectFilteringEnabled: Primitive bool in "Data" [] (None None) [save load];
    prop ReverbEnabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
    prop RolloffScale: Primitive float in "Data" [] (None None) [save load] = d::float(1.0);
    prop VolumetricAudio: Enum VolumetricAudio in "Data" [NotScriptable] (None None) [save load] = d::item("VolumetricAudio", 1);
    fn GetInputDevice() -> Group Tuple [] (None);
    fn GetListener() -> Group Tuple [] (None);
    fn GetMixerTime() -> Primitive double [] (None);
    fn OpenAttenuationCurveEditor(selectedCurveObjects: DataType Instances) -> Primitive null [] (PluginSecurity);
    fn OpenDirectionalCurveEditor(selectedCurveObjects: DataType Instances) -> Primitive null [] (PluginSecurity);
    fn PlayLocalSound(sound: Class Instance) -> Primitive null [] (None);
    fn SetInputDevice(nameOrInstance: Group Variant, guidOrPin: Primitive string) -> Primitive null [] (None);
    fn SetListener(listenerType: Enum ListenerType, listener: Group Tuple) -> Primitive null [] (None);
})
