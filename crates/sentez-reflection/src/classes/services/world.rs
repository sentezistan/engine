//! Services acting on the 3D world.

use crate::schema::{d, ClassDef};

pub(in crate::classes) static CLASSES: &[ClassDef] = &[
    class!(CollectionService: Instance [NotCreatable Service] {
        fn AddTag(instance: Class Instance, tag: Primitive string) -> Primitive null [CustomLuaState] (None);
        fn CreateCollection(query: Primitive string, root: Class Instance = "nil") -> DataType CollectionHandle [] (None);
        fn GetAllTags() -> Group Array [] (None);
        fn GetCollection(class: Primitive string) -> DataType Instances [Deprecated] (None);
        fn GetCollections(instance: Class Instance) -> Group Array [] (None);
        fn GetInstanceAddedSignal(tag: Primitive string) -> DataType RBXScriptSignal [] (None);
        fn GetInstanceRemovedSignal(tag: Primitive string) -> DataType RBXScriptSignal [] (None);
        fn GetTagged(tag: Primitive string) -> DataType Instances [] (None);
        fn GetTags(instance: Class Instance) -> Group Array [CustomLuaState] (None);
        fn HasTag(instance: Class Instance, tag: Primitive string) -> Primitive bool [CustomLuaState] (None);
        fn RemoveTag(instance: Class Instance, tag: Primitive string) -> Primitive null [CustomLuaState] (None);
        event ItemAdded(instance: Class Instance) [Deprecated] (None);
        event ItemRemoved(instance: Class Instance) [Deprecated] (None);
        event TagAdded(tag: Primitive string) [] (None);
        event TagRemoved(tag: Primitive string) [] (None);
    }),
    class!(Debris: Instance [NotCreatable Service] {
        prop MaxItems: Primitive int in "Data" [Deprecated] (None None) [save load] = d::int(1000);
        fn AddItem(item: Class Instance, lifetime: Primitive double = "10") -> Primitive null [] (None);
        fn addItem(item: Class Instance, lifetime: Primitive double = "10") -> Primitive null [Deprecated] (None);
    }),
    class!(Geometry: Instance [NotCreatable Service] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
    }),
    class!(Lighting: Instance [NotCreatable Service] {
        prop Ambient: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.5, 0.5, 0.5);
        prop Brightness: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.9812492);
        prop ClockTime: Primitive float in "Data" [NotReplicated] (None None) [load];
        prop ColorShift_Bottom: DataType Color3 in "Appearance" [] (None None) [save load];
        prop ColorShift_Top: DataType Color3 in "Appearance" [] (None None) [save load];
        prop EnvironmentDiffuseScale: Primitive float in "Appearance" [] (None None) [save load];
        prop EnvironmentSpecularScale: Primitive float in "Appearance" [] (None None) [save load];
        prop ExposureCompensation: Primitive float in "Exposure" [] (None None) [save load];
        prop ExtendLightRangeTo120: Enum RolloutState in "Appearance" [NotScriptable] (None None) [save load];
        prop FogColor: DataType Color3 in "Fog" [] (None None) [save load] = d::color(0.75, 0.75, 0.75);
        prop FogEnd: Primitive float in "Fog" [] (None None) [save load] = d::float(100000.0);
        prop FogStart: Primitive float in "Fog" [] (None None) [save load];
        prop GeographicLatitude: Primitive float in "Data" [] (None None) [save load] = d::float(41.7333);
        prop GlobalShadows: Primitive bool in "Appearance" [] (None None) [save load];
        prop LightAttenuationMode: Enum LightAttenuationMode in "Appearance" [] (None None) [save load];
        prop LightingStyle: Enum LightingStyle in "Appearance" [] (None None) [save load] = d::item("LightingStyle", 1);
        prop OutdoorAmbient: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(0.5, 0.5, 0.5);
        prop Outlines: Primitive bool in "Appearance" [Deprecated] (None None) [save load] = d::boolean(true);
        prop PrioritizeLightingQuality: Primitive bool in "Appearance" [] (None None) [save load];
        prop ShadowColor: DataType Color3 in "Appearance" [NotReplicated Deprecated] (None None) [load];
        prop ShadowSoftness: Primitive float in "Appearance" [] (None None) [save load] = d::float(0.5);
        prop Technology: Enum Technology in "Appearance" [Deprecated] (RobloxScriptSecurity RobloxScriptSecurity) [save load] = d::item("Technology", 1);
        prop TimeOfDay: Primitive string in "Data" [] (None None) [save load] = d::string("14:00:00");
        fn GetMinutesAfterMidnight() -> Primitive double [] (None);
        fn GetMoonDirection() -> DataType Vector3 [] (None);
        fn GetMoonPhase() -> Primitive float [] (None);
        fn GetSunDirection() -> DataType Vector3 [] (None);
        fn SetMinutesAfterMidnight(minutes: Primitive double) -> Primitive null [] (None);
        fn getMinutesAfterMidnight() -> Primitive double [Deprecated] (None);
        fn setMinutesAfterMidnight(minutes: Primitive double) -> Primitive null [Deprecated] (None);
        event LightingChanged(skyChanged: Primitive bool) [] (None);
    }),
    class!(PathfindingService: Instance [NotCreatable Service NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop EmptyCutoff: Primitive float in "Data" [NotReplicated Deprecated] (None None) [load];
        fn CreatePath(agentParameters: Group Dictionary = "nil") -> Class Path [] (None);
        fn ComputeRawPathAsync(start: DataType Vector3, finish: DataType Vector3, maxDistance: Primitive float) -> Class Path [Yields Deprecated] (None);
        fn ComputeSmoothPathAsync(start: DataType Vector3, finish: DataType Vector3, maxDistance: Primitive float) -> Class Path [Yields Deprecated] (None);
        fn FindPathAsync(start: DataType Vector3, finish: DataType Vector3) -> Class Path [Yields] (None);
    }),
    class!(PhysicsService: Instance [NotCreatable Service] {
        fn CollisionGroupContainsPart(name: Primitive string, part: Class BasePart) -> Primitive bool [Deprecated] (None);
        fn CollisionGroupSetCollidable(name1: Primitive string, name2: Primitive string, collidable: Primitive bool) -> Primitive null [] (None);
        fn CollisionGroupsAreCollidable(name1: Primitive string, name2: Primitive string) -> Primitive bool [] (None);
        fn CreateCollisionGroup(name: Primitive string) -> Primitive int [Deprecated] (None);
        fn GetCollisionGroupId(name: Primitive string) -> Primitive int [Deprecated] (None);
        fn GetCollisionGroupName(name: Primitive int) -> Primitive string [Deprecated] (None);
        fn GetCollisionGroups() -> Group Array [Deprecated] (None);
        fn GetMaxCollisionGroups() -> Primitive int [] (None);
        fn GetRegisteredCollisionGroups() -> Group Array [] (None);
        fn IsCollisionGroupRegistered(name: Primitive string) -> Primitive bool [] (None);
        fn RegisterCollisionGroup(name: Primitive string) -> Primitive null [] (None);
        fn RemoveCollisionGroup(name: Primitive string) -> Primitive null [Deprecated] (None);
        fn RenameCollisionGroup(from: Primitive string, to: Primitive string) -> Primitive null [] (None);
        fn SetPartCollisionGroup(part: Class BasePart, name: Primitive string) -> Primitive null [Deprecated] (None);
        fn UnregisterCollisionGroup(name: Primitive string) -> Primitive null [] (None);
    }),
    class!(ProximityPromptService: Instance [Service NotBrowsable] {
        prop Enabled: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop MaxIndicatorsVisible: Primitive int in "Data" [] (None None) [save load] = d::int(16);
        prop MaxPromptsVisible: Primitive int in "Data" [] (None None) [save load] = d::int(16);
        event IndicatorHidden(prompt: Class ProximityPrompt) [] (None);
        event IndicatorShown(prompt: Class ProximityPrompt) [] (None);
        event PromptButtonHoldBegan(prompt: Class ProximityPrompt, playerWhoTriggered: Class Player) [] (None);
        event PromptButtonHoldEnded(prompt: Class ProximityPrompt, playerWhoTriggered: Class Player) [] (None);
        event PromptHidden(prompt: Class ProximityPrompt) [] (None);
        event PromptShown(prompt: Class ProximityPrompt, inputType: Enum ProximityPromptInputType) [] (None);
        event PromptTriggerEnded(prompt: Class ProximityPrompt, playerWhoTriggered: Class Player) [] (None);
        event PromptTriggered(prompt: Class ProximityPrompt, playerWhoTriggered: Class Player) [] (None);
    }),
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
    }),
    class!(Workspace: WorldRoot [NotCreatable Service] {
        prop AirDensity: Primitive float in "AirProperties" [] (None None) [save load] = d::float(0.0012);
        prop AirTurbulenceIntensity: Primitive float in "AirProperties" [] (None None) [save load];
        prop AllowThirdPartySales: Primitive bool in "Behavior" [NotReplicated] (None None) [save load];
        prop AuthorityMode: Enum AuthorityMode in "Server Authority" [] (None None) [save load] = d::item("AuthorityMode", 1);
        prop AvatarUnificationMode: Enum AvatarUnificationMode in "Behavior" [NotScriptable] (None None) [save load];
        prop ClientAnimatorThrottling: Enum ClientAnimatorThrottlingMode in "Behavior" [] (None None) [save load];
        prop CurrentCamera: Class Camera in "Data" [NotReplicated] (None None) [save load];
        prop DistributedGameTime: Primitive double in "Data" [NotReplicated] (None None) [save load];
        prop EnableSLIMAvatars: Enum RolloutState in "Streaming" [NotScriptable] (None None) [save load];
        prop ExpandedTerrain: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop FallHeightEnabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop FallenPartsDestroyHeight: Primitive float in "Behavior" [] (None None) [save load] = d::float(-500.0);
        prop FilteringEnabled: Primitive bool in "Behavior" [Hidden NotReplicated Deprecated] (None PluginSecurity) [];
        prop FluidForces: Enum FluidForces in "Behavior" [NotScriptable] (None None) [save load];
        prop GlobalWind: DataType Vector3 in "AirProperties" [] (None None) [save load];
        prop Gravity: Primitive float in "Behavior" [] (None None) [save load] = d::float(196.2);
        prop IKControlConstraintSupport: Enum IKControlConstraintSupport in "Behavior" [NotScriptable] (None None) [save load];
        prop ImprovedPhysicsReplication: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop InputSinkEnabled: Enum RolloutState in "Behavior" [] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop InsertPoint: DataType Vector3 in "Data" [NotReplicated] (None None) [];
        prop InterpolationThrottling: Enum InterpolationThrottlingMode in "Behavior" [Hidden NotReplicated Deprecated] (None PluginSecurity) [];
        prop LayeredClothingCacheOptimizations: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop LuauTypeCheckMode: Enum LuauTypeCheckMode in "Scripting" [] (None None) [save load];
        prop MapTVRemoteToGamepadKeycodes: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop MeshPartHeadsAndAccessories: Enum MeshPartHeadsAndAccessories in "Behavior" [NotScriptable] (None None) [save load];
        prop MeshStreamingAndImprovedLods: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop ModelStreamingBehavior: Enum ModelStreamingBehavior in "Streaming" [NotScriptable] (None None) [save load];
        prop NextGenerationPhysicsSolver: Enum RolloutState in "Behavior" [] (None None) [save load];
        prop NextGenerationReplication: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop ParticlesUseDynamicWind: Enum RolloutState in "AirProperties" [NotScriptable] (None None) [save load];
        prop PathfindingUseImprovedSearch: Enum PathfindingUseImprovedSearch in "Behavior" [NotScriptable] (None None) [save load];
        prop PhysicsSteppingMethod: Enum PhysicsSteppingMethod in "Behavior" [NotScriptable] (None None) [save load];
        prop PlayerCharacterDestroyBehavior: Enum PlayerCharacterDestroyBehavior in "Behavior" [NotScriptable] (None None) [save load];
        prop PlayerScriptsUseInputActionSystem: Enum RolloutState in "Behavior" [] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop PredictiveStreamingMode: Enum PredictiveStreamingMode in "Streaming" [] (None None) [save load];
        prop RejectCharacterDeletions: Enum RejectCharacterDeletions in "Networking" [NotScriptable] (None None) [save load];
        prop RenderingCacheOptimizations: Enum RenderingCacheOptimizationMode in "Behavior" [NotScriptable] (None None) [save load];
        prop ReplicateInstanceDestroySetting: Enum ReplicateInstanceDestroySetting in "Behavior" [NotScriptable] (None None) [save load];
        prop ReplicationFrequency: Enum ReplicationMode in "Behavior" [] (None None) [save load];
        prop ReplicationThroughput: Enum ReplicationMode in "Behavior" [] (None None) [save load];
        prop Retargeting: Enum AnimatorRetargetingMode in "Behavior" [] (None None) [save load];
        prop SandboxedInstanceMode: Enum SandboxedInstanceMode in "Permissions" [NotScriptable] (None None) [save load];
        prop SignalBehavior: Enum SignalBehavior in "Behavior" [NotScriptable] (None None) [];
        prop StreamOutBehavior: Enum StreamOutBehavior in "Streaming" [] (None None) [save load];
        prop StreamingAdaptiveRadius: Primitive bool in "Streaming" [] (None None) [save load];
        prop StreamingEnabled: Primitive bool in "Streaming" [] (None None) [save load];
        prop StreamingIntegrityMode: Enum StreamingIntegrityMode in "Streaming" [] (None None) [save load];
        prop StreamingMinRadius: Primitive int in "Streaming" [] (None None) [save load] = d::int(64);
        prop StreamingTargetRadius: Primitive int in "Streaming" [] (None None) [save load] = d::int(1024);
        prop Terrain: Class Terrain in "Behavior" [ReadOnly NotReplicated] (None None) [];
        prop TouchEventsUseCollisionGroups: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop TouchesUseCollisionGroups: Primitive bool in "Behavior" [NotScriptable] (None None) [save load];
        prop UseFixedSimulation: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop UseNewLuauTypeSolver: Enum RolloutState in "Scripting" [NotScriptable] (None None) [save load] = d::item("RolloutState", 2);
        prop ValidateEnabledProximityPrompt: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        fn ApplyRecommendedStreamingSettings() -> Primitive bool [] (PluginSecurity);
        fn BreakJoints(objects: DataType Instances) -> Primitive null [Deprecated] (PluginSecurity);
        fn CalculateJumpDistance(gravity: Primitive float, jumpPower: Primitive float, walkSpeed: Primitive float) -> Primitive float [] (RobloxScriptSecurity);
        fn CalculateJumpHeight(gravity: Primitive float, jumpPower: Primitive float) -> Primitive float [] (RobloxScriptSecurity);
        fn CalculateJumpPower(gravity: Primitive float, jumpHeight: Primitive float) -> Primitive float [] (RobloxScriptSecurity);
        fn GetNumAwakeParts() -> Primitive int [] (None);
        fn GetPhysicsThrottling() -> Primitive int [] (None);
        fn GetRealPhysicsFPS() -> Primitive double [] (None);
        fn GetServerTimeNow() -> Primitive double [] (None);
        fn JoinToOutsiders(objects: DataType Instances, jointType: Enum JointCreationMode) -> Primitive null [] (None);
        fn MakeJoints(objects: DataType Instances) -> Primitive null [Deprecated] (PluginSecurity);
        fn PGSIsEnabled() -> Primitive bool [] (None);
        fn UnjoinFromOutsiders(objects: DataType Instances) -> Primitive null [] (None);
        fn ZoomToExtents() -> Primitive null [] (PluginSecurity);
        event PersistentLoaded(player: Class Player) [] (None);
    }),
];
