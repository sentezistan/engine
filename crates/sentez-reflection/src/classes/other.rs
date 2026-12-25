//! Everything else.

use crate::schema::{d, ClassDef};

pub(super) static CLASSES: &[ClassDef] = &[
    class!(Backpack: Instance [] {
    }),
    class!(BasePlayerGui: Instance [NotCreatable] {
        fn GetGuiObjectsAtPosition(x: Primitive int, y: Primitive int) -> DataType Instances [] (None);
    }),
    class!(BaseWrap: Instance [NotCreatable] {
        prop CageMeshContent: DataType Content in "Appearance" [] (None None) [save load];
        prop CageMeshId: DataType ContentId in "Appearance" [] (None None) [save load];
        prop CageOrigin: DataType CFrame in "Appearance" [] (None None) [save load];
        prop CageOriginWorld: DataType CFrame in "Data" [ReadOnly NotReplicated] (None None) [];
        prop HSRAssetId: DataType ContentId in "Data" [] (RobloxScriptSecurity RobloxSecurity) [save load];
        prop HSRContent: DataType Content in "Data" [] (RobloxScriptSecurity RobloxSecurity) [save load];
        prop ImportOrigin: DataType CFrame in "Appearance" [] (None None) [save load];
        prop ImportOriginWorld: DataType CFrame in "Data" [ReadOnly NotReplicated] (None None) [];
    }),
    class!(ClickDetector: Instance [] {
        prop CursorIcon: DataType ContentId in "Image" [] (None None) [save load];
        prop CursorIconContent: DataType Content in "Image" [] (None None) [save load];
        prop MaxActivationDistance: Primitive float in "Data" [] (None None) [save load] = d::float(32.0);
        event MouseClick(playerWhoClicked: Class Player) [] (None);
        event MouseHoverEnter(playerWhoHovered: Class Player) [] (None);
        event MouseHoverLeave(playerWhoHovered: Class Player) [] (None);
        event RightMouseClick(playerWhoClicked: Class Player) [] (None);
        event mouseClick(playerWhoClicked: Class Player) [Deprecated] (None);
    }),
    class!(Dialog: Instance [] {
        prop BehaviorType: Enum DialogBehaviorType in "Data" [] (None None) [save load];
        prop ConversationDistance: Primitive float in "Data" [] (None None) [save load] = d::float(25.0);
        prop GoodbyeChoiceActive: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop GoodbyeDialog: Primitive string in "Data" [] (None None) [save load];
        prop InUse: Primitive bool in "Data" [] (None None) [];
        prop InitialPrompt: Primitive string in "Data" [] (None None) [save load];
        prop Purpose: Enum DialogPurpose in "Data" [] (None None) [save load] = d::item("DialogPurpose", 1);
        prop Tone: Enum DialogTone in "Data" [] (None None) [save load];
        prop TriggerDistance: Primitive float in "Data" [] (None None) [save load];
        prop TriggerOffset: DataType Vector3 in "Data" [] (None None) [save load];
        fn GetCurrentPlayers() -> DataType Instances [] (None);
        event DialogChoiceSelected(player: Class Instance, dialogChoice: Class Instance) [] (None);
    }),
    class!(DialogChoice: Instance [] {
        prop GoodbyeChoiceActive: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop GoodbyeDialog: Primitive string in "Data" [] (None None) [save load];
        prop ResponseDialog: Primitive string in "Data" [] (None None) [save load];
        prop UserDialog: Primitive string in "Data" [] (None None) [save load];
    }),
    class!(File: Instance [NotCreatable NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop Size: Primitive int64 in "Data" [Hidden ReadOnly NotReplicated] (PluginSecurity PluginSecurity) [];
        fn GetBinaryContents() -> Primitive string [] (PluginSecurity);
        fn GetTemporaryId() -> DataType ContentId [] (PluginSecurity);
    }),
    class!(LocalizationTable: Instance [] {
        prop DevelopmentLanguage: Primitive string in "Localization" [Hidden NotReplicated Deprecated] (None None) [load];
        prop Root: Class Instance in "Behavior" [Hidden NotReplicated Deprecated] (None None) [];
        prop SourceLocaleId: Primitive string in "Localization" [] (None None) [save load] = d::string("en-us");
        fn GetContents() -> Primitive string [Deprecated] (None);
        fn GetEntries() -> Group Array [] (None);
        fn GetString(targetLocaleId: Primitive string, key: Primitive string) -> Primitive string [Deprecated] (None);
        fn GetTranslator(localeId: Primitive string) -> Class Instance [] (None);
        fn RemoveEntry(key: Primitive string, source: Primitive string, context: Primitive string) -> Primitive null [] (None);
        fn RemoveEntryValue(key: Primitive string, source: Primitive string, context: Primitive string, localeId: Primitive string) -> Primitive null [] (None);
        fn RemoveKey(key: Primitive string) -> Primitive null [Deprecated] (None);
        fn RemoveTargetLocale(localeId: Primitive string) -> Primitive null [] (None);
        fn SetContents(contents: Primitive string) -> Primitive null [Deprecated] (None);
        fn SetEntries(entries: Group Variant) -> Primitive null [] (None);
        fn SetEntry(key: Primitive string, targetLocaleId: Primitive string, text: Primitive string) -> Primitive null [Deprecated] (None);
        fn SetEntryContext(key: Primitive string, source: Primitive string, context: Primitive string, newContext: Primitive string) -> Primitive null [] (None);
        fn SetEntryExample(key: Primitive string, source: Primitive string, context: Primitive string, example: Primitive string) -> Primitive null [] (None);
        fn SetEntryKey(key: Primitive string, source: Primitive string, context: Primitive string, newKey: Primitive string) -> Primitive null [] (None);
        fn SetEntrySource(key: Primitive string, source: Primitive string, context: Primitive string, newSource: Primitive string) -> Primitive null [] (None);
        fn SetEntryValue(key: Primitive string, source: Primitive string, context: Primitive string, localeId: Primitive string, text: Primitive string) -> Primitive null [] (None);
    }),
    class!(Mouse: Instance [NotCreatable] {
        prop Hit: DataType CFrame in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop Icon: DataType ContentId in "Data" [] (None None) [save load];
        prop IconContent: DataType Content in "Data" [] (None None) [save load];
        prop Origin: DataType CFrame in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop Target: Class BasePart in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop TargetFilter: Class Instance in "Data" [] (None None) [save load];
        prop TargetSurface: Enum NormalId in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop UnitRay: DataType Ray in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop ViewSizeX: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop ViewSizeY: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop X: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop Y: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop hit: DataType CFrame in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop target: Class BasePart in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
        event Button1Down() [] (None);
        event Button1Up() [] (None);
        event Button2Down() [] (None);
        event Button2Up() [] (None);
        event Idle() [] (None);
        event KeyDown(key: Primitive string) [Deprecated] (None);
        event KeyUp(key: Primitive string) [Deprecated] (None);
        event Move() [] (None);
        event WheelBackward() [] (None);
        event WheelForward() [] (None);
        event keyDown(key: Primitive string) [Deprecated] (None);
    }),
    class!(PackageLink: Instance [NotCreatable NotBrowsable] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop AutoUpdate: Primitive bool in "Link" [] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop Creator: Primitive string in "Data" [ReadOnly NotReplicated NotScriptable] (None None) [];
        prop DefaultName: Primitive string in "Link" [] (None NotAccessibleSecurity) [save load];
        prop ModifiedState: Primitive int in "Link" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop PackageAssetName: Primitive string in "Data" [ReadOnly NotReplicated NotScriptable] (None None) [];
        prop PackageContent: DataType Content in "Link" [ReadOnly NotReplicated] (None None) [save];
        prop PackageId: DataType ContentId in "Link" [ReadOnly NotReplicated] (None None) [save];
        prop SerializedDefaultAttributes: DataType BinaryString in "Link" [] (None NotAccessibleSecurity) [save load];
        prop VersionNumber: Primitive int64 in "Link" [NotReplicated] (None NotAccessibleSecurity) [load];
        prop PermissionLevel: Enum PackagePermission in "Data" [ReadOnly NotReplicated NotScriptable] (None None) [];
    }),
    class!(Path: Instance [NotCreatable NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop Status: Enum PathStatus in "Data" [ReadOnly NotReplicated] (None None) [save];
        fn GetPointCoordinates() -> Group Array [Deprecated] (None);
        fn GetWaypoints() -> Group Array [] (None);
        fn CheckOcclusionAsync(start: Primitive int) -> Primitive int [Yields] (None);
        fn ComputeAsync(start: DataType Vector3, finish: DataType Vector3) -> Primitive null [Yields] (None);
        event Blocked(blockedWaypointIdx: Primitive int) [] (None);
        event Unblocked(unblockedWaypointIdx: Primitive int) [] (None);
    }),
    class!(Player: Instance [] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop AccountAge: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [];
        prop AgeChecked: Enum AgeCheckStatus in "Data" [] (None RobloxSecurity) [];
        prop AutoJumpEnabled: Primitive bool in "Data" [] (None None) [save load];
        prop CameraMaxZoomDistance: Primitive float in "Camera" [] (None None) [save load];
        prop CameraMinZoomDistance: Primitive float in "Camera" [] (None None) [save load];
        prop CameraMode: Enum CameraMode in "Camera" [] (None None) [save load];
        prop CanLoadCharacterAppearance: Primitive bool in "Behavior" [] (None None) [];
        prop Character: Class Model in "Data" [] (None None) [save load];
        prop CharacterAppearance: Primitive string in "Data" [NotBrowsable Deprecated] (None None) [save load];
        prop CharacterAppearanceId: Primitive int64 in "Data" [] (None None) [save load];
        prop DataComplexity: Primitive int in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop DataReady: Primitive bool in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop DevCameraOcclusionMode: Enum DevCameraOcclusionMode in "Camera" [] (None None) [save load];
        prop DevComputerCameraMode: Enum DevComputerCameraMovementMode in "Camera" [] (None None) [save load];
        prop DevComputerMovementMode: Enum DevComputerMovementMode in "Control" [] (None None) [save load];
        prop DevEnableMouseLock: Primitive bool in "Camera" [] (None None) [save load];
        prop DevTouchCameraMode: Enum DevTouchCameraMovementMode in "Camera" [] (None None) [save load];
        prop DevTouchMovementMode: Enum DevTouchMovementMode in "Control" [] (None None) [save load];
        prop DeviceTrustLevel: Enum PlayerDeviceTrustLevel in "Data" [ReadOnly NotReplicated] (None None) [];
        prop DisplayName: Primitive string in "Data" [] (None None) [];
        prop FollowUserId: Primitive int64 in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop FrustumStreaming: Enum FrustumStreamingMode in "Data" [] (None None) [];
        prop GameplayPaused: Primitive bool in "Behavior" [Hidden] (None NotAccessibleSecurity) [];
        prop HasRobloxSubscription: Primitive bool in "Data" [] (None RobloxSecurity) [];
        prop HasVerifiedBadge: Primitive bool in "Data" [] (None None) [];
        prop HealthDisplayDistance: Primitive float in "Camera" [] (None None) [save load];
        prop InputLatency: Primitive int in "Data" [] (RobloxSecurity RobloxSecurity) [save load];
        prop LocaleId: Primitive string in "Data" [Hidden ReadOnly NotReplicated] (None None) [];
        prop MembershipType: Enum MembershipType in "Data" [ReadOnly NotReplicated] (None None) [];
        prop NameDisplayDistance: Primitive float in "Camera" [] (None None) [save load];
        prop Neutral: Primitive bool in "Team" [] (None None) [save load];
        prop PartyId: Primitive string in "Data" [Hidden NotReplicated] (None RobloxSecurity) [];
        prop ReplicationFocus: Class Instance in "Data" [] (None None) [save load];
        prop RespawnLocation: Class SpawnLocation in "Data" [] (None None) [save load];
        prop Team: Class Team in "Team" [NotReplicated] (None None) [save load];
        prop TeamColor: DataType BrickColor in "Team" [] (None None) [save load];
        prop TeleportedIn: Primitive bool in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop ThirdPartyTextChatRestrictionStatus: Enum ChatRestrictionStatus in "Data" [ReadOnly NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save];
        prop User: DataType User in "Data" [] (None RobloxSecurity) [];
        prop UserId: Primitive int64 in "Data" [] (None None) [];
        prop userId: Primitive int64 in "Data" [Deprecated] (None None) [];
        fn AddReplicationFocus(part: Class BasePart) -> Primitive null [] (None);
        fn ClearCachedAvatarAppearance() -> Primitive null [] (None);
        fn ClearCharacterAppearance() -> Primitive null [] (None);
        fn DistanceFromCharacter(point: DataType Vector3) -> Primitive float [] (None);
        fn GetCameraState() -> Group Dictionary [CustomLuaState] (None);
        fn GetJoinData() -> Group Dictionary [CustomLuaState] (None);
        fn GetMouse() -> Class Mouse [] (None);
        fn GetNetworkPing() -> Primitive float [] (None);
        fn HasAppearanceLoaded() -> Primitive bool [] (None);
        fn IsVerified(level: Enum VerifiedLevel = "Low") -> Primitive bool [] (None);
        fn Kick(message: Primitive string = "") -> Primitive null [] (None);
        fn LoadBoolean(key: Primitive string) -> Primitive bool [Deprecated] (None);
        fn LoadCharacterAppearance(assetInstance: Class Instance) -> Primitive null [Deprecated] (None);
        fn LoadInstance(key: Primitive string) -> Class Instance [Deprecated] (None);
        fn LoadNumber(key: Primitive string) -> Primitive double [Deprecated] (None);
        fn LoadString(key: Primitive string) -> Primitive string [Deprecated] (None);
        fn Move(walkDirection: DataType Vector3, relativeToCamera: Primitive bool = "false") -> Primitive null [] (None);
        fn PromptAgeCheck() -> Primitive null [] (None);
        fn RemoveReplicationFocus(part: Class BasePart) -> Primitive null [] (None);
        fn SaveBoolean(key: Primitive string, value: Primitive bool) -> Primitive null [Deprecated] (None);
        fn SaveInstance(key: Primitive string, value: Class Instance) -> Primitive null [Deprecated] (None);
        fn SaveNumber(key: Primitive string, value: Primitive double) -> Primitive null [Deprecated] (None);
        fn SaveString(key: Primitive string, value: Primitive string) -> Primitive null [Deprecated] (None);
        fn SetAccountAge(accountAge: Primitive int) -> Primitive null [] (PluginSecurity);
        fn SetSuperSafeChat(value: Primitive bool) -> Primitive null [] (PluginSecurity);
        fn loadBoolean(key: Primitive string) -> Primitive bool [Deprecated] (None);
        fn loadInstance(key: Primitive string) -> Class Instance [Deprecated] (None);
        fn loadNumber(key: Primitive string) -> Primitive double [Deprecated] (None);
        fn loadString(key: Primitive string) -> Primitive string [Deprecated] (None);
        fn saveBoolean(key: Primitive string, value: Primitive bool) -> Primitive null [Deprecated] (None);
        fn saveInstance(key: Primitive string, value: Class Instance) -> Primitive null [Deprecated] (None);
        fn saveNumber(key: Primitive string, value: Primitive double) -> Primitive null [Deprecated] (None);
        fn saveString(key: Primitive string, value: Primitive string) -> Primitive null [Deprecated] (None);
        fn GetFriendsInServerAsync() -> Group Array [Yields] (None);
        fn GetFriendsInUniverseAsync() -> Group Array [Yields] (None);
        fn GetFriendsOnline(maxFriends: Primitive int = "200") -> Group Array [Yields Deprecated] (None);
        fn GetFriendsOnlineAsync(maxFriends: Primitive int = "200") -> Group Array [Yields] (None);
        fn GetFriendsWhoPlayedAsync() -> Group Array [Yields] (None);
        fn GetRankInGroup(groupId: Primitive int64) -> Primitive int [Yields Deprecated] (None);
        fn GetRankInGroupAsync(groupId: Primitive int64) -> Primitive int [Yields Deprecated] (None);
        fn GetRoleInGroup(groupId: Primitive int64) -> Primitive string [Yields Deprecated] (None);
        fn GetRoleInGroupAsync(groupId: Primitive int64) -> Primitive string [Yields Deprecated] (None);
        fn IsBestFriendsWith(userId: DataType User) -> Primitive bool [Yields Deprecated] (None);
        fn IsFriendsWith(userId: DataType User) -> Primitive bool [Yields Deprecated] (None);
        fn IsFriendsWithAsync(userId: DataType User) -> Primitive bool [Yields] (None);
        fn IsInGroup(groupId: Primitive int64) -> Primitive bool [Yields Deprecated] (None);
        fn IsInGroupAsync(groupId: Primitive int64) -> Primitive bool [Yields] (None);
        fn LoadCharacter() -> Primitive null [Yields Deprecated] (None);
        fn LoadCharacterAsync() -> Primitive null [Yields] (None);
        fn LoadCharacterWithAvatarRulesAsync(avatarRules: Group Variant) -> Primitive null [Yields] (None);
        fn LoadCharacterWithHumanoidDescription(humanoidDescription: Class HumanoidDescription, assetTypeVerification: Enum AssetTypeVerification = "Default") -> Primitive null [Yields Deprecated] (None);
        fn LoadCharacterWithHumanoidDescriptionAsync(humanoidDescription: Class HumanoidDescription, assetTypeVerification: Enum AssetTypeVerification = "Default") -> Primitive null [Yields] (None);
        fn RequestStreamAroundAsync(position: DataType Vector3, timeOut: Primitive double = "0") -> Primitive null [Yields] (None);
        fn WaitForDataReady() -> Primitive bool [Yields Deprecated] (None);
        fn isFriendsWith(userId: DataType User) -> Primitive bool [Yields Deprecated] (None);
        fn waitForDataReady() -> Primitive bool [Yields Deprecated] (None);
        event CharacterAdded(character: Class Model) [] (None);
        event CharacterAppearanceLoaded(character: Class Model) [] (None);
        event CharacterRemoving(character: Class Model) [] (None);
        event Chatted(message: Primitive string, recipient: Class Player) [] (None);
        event EmotesLoaded() [] (None);
        event Idled(time: Primitive double) [] (None);
        event OnTeleport(teleportState: Enum TeleportState, placeId: Primitive int64, spawnName: Primitive string) [] (None);
    }),
    class!(PlayerScripts: Instance [NotCreatable NotReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        fn ClearComputerCameraMovementModes() -> Primitive null [] (None);
        fn ClearComputerMovementModes() -> Primitive null [] (None);
        fn ClearTouchCameraMovementModes() -> Primitive null [] (None);
        fn ClearTouchMovementModes() -> Primitive null [] (None);
        fn RegisterComputerCameraMovementMode(cameraMovementMode: Enum ComputerCameraMovementMode) -> Primitive null [] (None);
        fn RegisterComputerMovementMode(movementMode: Enum ComputerMovementMode) -> Primitive null [] (None);
        fn RegisterTouchCameraMovementMode(cameraMovementMode: Enum TouchCameraMovementMode) -> Primitive null [] (None);
        fn RegisterTouchMovementMode(movementMode: Enum TouchMovementMode) -> Primitive null [] (None);
    }),
    class!(Plugin: Instance [NotCreatable] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop CollisionEnabled: Primitive bool in "Data" [ReadOnly NotReplicated] (None None) [];
        prop DisableUIDragDetectorDrags: Primitive bool in "Data" [] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop GridSize: Primitive float in "Data" [ReadOnly NotReplicated] (None None) [];
        prop IsDebuggable: Primitive bool in "Data" [] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        fn Activate(exclusiveMouse: Primitive bool) -> Primitive null [] (PluginSecurity);
        fn CreatePluginAction(actionId: Primitive string, text: Primitive string, statusTip: Primitive string, iconName: Primitive string = "", allowBinding: Primitive bool = "true") -> Class PluginAction [] (PluginSecurity);
        fn CreatePluginMenu(id: Primitive string, title: Primitive string = "", icon: Primitive string = "") -> Class PluginMenu [] (PluginSecurity);
        fn CreateToolbar(name: Primitive string) -> Class PluginToolbar [] (PluginSecurity);
        fn Deactivate() -> Primitive null [] (PluginSecurity);
        fn GetJoinMode() -> Enum JointCreationMode [] (PluginSecurity);
        fn GetMouse() -> Class PluginMouse [] (PluginSecurity);
        fn GetSelectedRibbonTool() -> Enum RibbonTool [] (PluginSecurity);
        fn GetSetting(key: Primitive string) -> Group Variant [] (PluginSecurity);
        fn GetStudioUserId() -> Primitive int64 [Deprecated] (PluginSecurity);
        fn Intersect(objects: DataType Instances) -> Class Instance [] (PluginSecurity);
        fn IsActivated() -> Primitive bool [] (PluginSecurity);
        fn IsActivatedWithExclusiveMouse() -> Primitive bool [] (PluginSecurity);
        fn Negate(objects: DataType Instances) -> DataType Instances [] (PluginSecurity);
        fn OpenScript(script: Class LuaSourceContainer, lineNumber: Primitive int = "1") -> Primitive null [Deprecated] (PluginSecurity);
        fn OpenWikiPage(url: Primitive string) -> Primitive null [] (PluginSecurity);
        fn SaveSelectedToRoblox() -> Primitive null [] (PluginSecurity);
        fn SelectRibbonTool(tool: Enum RibbonTool, position: DataType UDim2) -> Primitive null [] (PluginSecurity);
        fn Separate(objects: DataType Instances) -> DataType Instances [] (PluginSecurity);
        fn SetSetting(key: Primitive string, value: Group Variant) -> Primitive null [] (PluginSecurity);
        fn StartDrag(dragData: Group Dictionary) -> Primitive null [] (PluginSecurity);
        fn Union(objects: DataType Instances) -> Class Instance [] (PluginSecurity);
        fn CreateDockWidgetPluginGui(pluginGuiId: Primitive string, dockWidgetPluginGuiInfo: DataType DockWidgetPluginGuiInfo) -> Class DockWidgetPluginGui [Yields Deprecated] (PluginSecurity);
        fn CreateDockWidgetPluginGuiAsync(pluginGuiId: Primitive string, dockWidgetPluginGuiInfo: DataType DockWidgetPluginGuiInfo) -> Class DockWidgetPluginGui [Yields] (PluginSecurity);
        fn ImportFbxAnimation(rigModel: Class Instance, isR15: Primitive bool = "true") -> Class Instance [Yields Deprecated] (PluginSecurity);
        fn ImportFbxAnimationAsync(rigModel: Class Instance, isR15: Primitive bool = "true") -> Class Instance [Yields] (PluginSecurity);
        fn ImportFbxRig(isR15: Primitive bool = "true") -> Class Instance [Yields Deprecated] (PluginSecurity);
        fn ImportFbxRigAsync(isR15: Primitive bool = "true") -> Class Instance [Yields] (PluginSecurity);
        fn PromptForExistingAssetId(assetType: Primitive string) -> Primitive int64 [Yields] (PluginSecurity);
        fn PromptForExistingAssetIdAsync(assetType: Primitive string) -> Primitive int64 [Yields] (PluginSecurity);
        fn PromptSaveSelection(suggestedFileName: Primitive string = "") -> Primitive bool [Yields Deprecated] (PluginSecurity);
        fn PromptSaveSelectionAsync(suggestedFileName: Primitive string = "") -> Primitive bool [Yields] (PluginSecurity);
        event Deactivation() [] (PluginSecurity);
        event Unloading() [] (PluginSecurity);
    }),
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
        prop RootLocalizationTable: Class LocalizationTable in "Localization" [] (None None) [save load];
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
    }),
    class!(StarterPlayerScripts: Instance [NotCreatable] {
    }),
    class!(Team: Instance [] {
        prop AutoAssignable: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop AutoColorCharacters: Primitive bool in "Data" [NotReplicated Deprecated] (None None) [load];
        prop Score: Primitive int in "Data" [NotReplicated Deprecated] (None None) [load];
        prop TeamColor: DataType BrickColor in "Data" [] (None None) [save load] = d::int(1);
        fn GetPlayers() -> DataType Instances [] (None);
        event PlayerAdded(player: Class Player) [] (None);
        event PlayerRemoved(player: Class Player) [] (None);
    }),
    class!(TerrainDetail: Instance [] {
        prop ColorMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop ColorMapContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop EmissiveMaskContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop EmissiveStrength: Primitive float in "Appearance" [] (None None) [save load] = d::float(1.0);
        prop EmissiveTint: DataType Color3 in "Appearance" [] (None None) [save load] = d::color(1.0, 1.0, 1.0);
        prop Face: Enum TerrainFace in "Appearance" [] (None None) [save load] = d::item("TerrainFace", 1);
        prop MaterialPattern: Enum MaterialPattern in "Appearance" [] (None None) [save load];
        prop MetalnessMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop MetalnessMapContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop NormalMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop NormalMapContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop RoughnessMap: DataType ContentId in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop RoughnessMapContent: DataType Content in "Appearance" [] (PluginSecurity PluginSecurity) [save load];
        prop StudsPerTile: Primitive float in "Appearance" [] (None None) [save load] = d::float(10.0);
    }),
    class!(DragDetector: ClickDetector [] {
        prop ActivatedCursorIcon: DataType ContentId in "Image" [] (None None) [save load];
        prop ActivatedCursorIconContent: DataType Content in "Image" [] (None None) [save load];
        prop ApplyAtCenterOfMass: Primitive bool in "Physics Response" [] (None None) [save load];
        prop Axis: DataType Vector3 in "Drag Directions" [NotReplicated] (None None) [load];
        prop DragFrame: DataType CFrame in "Dragged Amount" [] (None None) [save load];
        prop DragStyle: Enum DragDetectorDragStyle in "Behavior" [] (None None) [save load] = d::item("DragDetectorDragStyle", 1);
        prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop GamepadModeSwitchKeyCode: Enum KeyCode in "Mode Switching" [] (None None) [save load] = d::item("KeyCode", 1004);
        prop KeyboardModeSwitchKeyCode: Enum KeyCode in "Mode Switching" [] (None None) [save load] = d::item("KeyCode", 306);
        prop MaxDragAngle: Primitive float in "Drag Limits" [] (None None) [save load];
        prop MaxDragTranslation: DataType Vector3 in "Drag Limits" [] (None None) [save load];
        prop MaxForce: Primitive float in "Physics Response" [] (None None) [save load] = d::float(10000000.0);
        prop MaxTorque: Primitive float in "Physics Response" [] (None None) [save load] = d::float(10000.0);
        prop MinDragAngle: Primitive float in "Drag Limits" [] (None None) [save load];
        prop MinDragTranslation: DataType Vector3 in "Drag Limits" [] (None None) [save load];
        prop Orientation: DataType Vector3 in "Drag Directions" [] (None None) [save load] = d::vector3(-0.0, 180.0, 90.0);
        prop PermissionPolicy: Enum DragDetectorPermissionPolicy in "Behavior" [] (None None) [save load] = d::item("DragDetectorPermissionPolicy", 1);
        prop ReferenceInstance: Class Instance in "Data" [] (None None) [save load];
        prop ResponseStyle: Enum DragDetectorResponseStyle in "Behavior" [] (None None) [save load] = d::item("DragDetectorResponseStyle", 1);
        prop Responsiveness: Primitive float in "Physics Response" [] (None None) [save load] = d::float(10.0);
        prop RunLocally: Primitive bool in "Behavior" [] (None None) [save load];
        prop SecondaryAxis: DataType Vector3 in "Drag Directions" [NotReplicated] (None None) [load];
        prop TrackballRadialPullFactor: Primitive float in "Behavior" [] (None None) [save load] = d::float(1.0);
        prop TrackballRollFactor: Primitive float in "Behavior" [] (None None) [save load] = d::float(1.0);
        prop VRSwitchKeyCode: Enum KeyCode in "Mode Switching" [] (None None) [save load] = d::item("KeyCode", 1007);
        prop WorldAxis: DataType Vector3 in "Drag Directions" [NotReplicated] (None None) [load];
        prop WorldSecondaryAxis: DataType Vector3 in "Drag Directions" [NotReplicated] (None None) [load];
        fn AddConstraintFunction(priority: Primitive int, function: DataType Function) -> DataType RBXScriptConnection [] (None);
        fn GetReferenceFrame() -> DataType CFrame [] (None);
        fn RestartDrag() -> Primitive null [] (None);
        fn SetDragStyleFunction(function: DataType Function) -> Primitive null [] (None);
        fn SetPermissionPolicyFunction(function: DataType Function) -> Primitive null [] (None);
        event DragContinue(playerWhoDragged: Class Player, cursorRay: DataType Ray, viewFrame: DataType CFrame, vrInputFrame: DataType OptionalCoordinateFrame, isModeSwitchKeyDown: Primitive bool) [] (None);
        event DragEnd(playerWhoDragged: Class Player) [] (None);
        event DragStart(playerWhoDragged: Class Player, cursorRay: DataType Ray, viewFrame: DataType CFrame, hitFrame: DataType CFrame, clickedPart: Class BasePart, vrInputFrame: DataType OptionalCoordinateFrame, isModeSwitchKeyDown: Primitive bool) [] (None);
    }),
    class!(PlayerGui: BasePlayerGui [NotCreatable PlayerReplicated] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop CurrentScreenOrientation: Enum ScreenOrientation in "Data" [ReadOnly NotReplicated] (None None) [];
        prop ScreenOrientation: Enum ScreenOrientation in "Data" [] (None None) [save load];
        prop SelectionImageObject: Class GuiObject in "Appearance" [] (None None) [save load];
        fn GetTopbarTransparency() -> Primitive float [Deprecated] (None);
        fn SetTopbarTransparency(transparency: Primitive float) -> Primitive null [Deprecated] (None);
        event TopbarTransparencyChangedSignal(transparency: Primitive float) [Deprecated] (None);
    }),
    class!(PlayerMouse: Mouse [NotCreatable] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
    }),
    class!(StarterCharacterScripts: StarterPlayerScripts [NotCreatable] {
    }),
    class!(WrapLayer: BaseWrap [] {
        prop AutoSkin: Enum WrapLayerAutoSkin in "Behavior" [] (None None) [save load];
        prop BindOffset: DataType CFrame in "Tuning" [] (None None) [save load];
        prop Color: DataType Color3 in "Debug" [NotReplicated NotScriptable] (None None) [];
        prop DebugMode: Enum WrapLayerDebugMode in "Debug" [NotReplicated NotScriptable] (None None) [];
        prop Enabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop NonUniformScaleContent: DataType Content in "FittingMaps" [] (None None) [save load];
        prop Offset: DataType Vector3 in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [];
        prop Order: Primitive int in "Appearance" [] (None None) [save load] = d::int(1);
        prop Puffiness: Primitive float in "Appearance" [Deprecated] (None None) [save load] = d::float(1.0);
        prop ReferenceMeshContent: DataType Content in "Appearance" [] (None None) [save load];
        prop ReferenceMeshId: DataType ContentId in "Appearance" [] (None None) [save load];
        prop ReferenceOrigin: DataType CFrame in "Appearance" [] (None None) [save load];
        prop ReferenceOriginWorld: DataType CFrame in "Data" [ReadOnly NotReplicated] (None None) [];
        prop RotateUniformScaleContent: DataType Content in "FittingMaps" [] (None None) [save load];
        prop ShrinkFactor: Primitive float in "Tuning" [Deprecated] (None PluginSecurity) [save load];
        prop TargetShaping: Primitive float in "FittingMaps" [] (None None) [save load];
        prop UniformScaleContent: DataType Content in "FittingMaps" [] (None None) [save load];
    }),
    class!(WrapTarget: BaseWrap [] {
        prop Color: DataType Color3 in "Debug" [NotReplicated NotScriptable] (None None) [];
        prop DebugMode: Enum WrapTargetDebugMode in "Debug" [NotReplicated NotScriptable] (None None) [];
        prop Stiffness: Primitive float in "Appearance" [Deprecated] (None None) [save load];
        fn CreateTextureInCageSpaceAsync(texture: Class EditableImage, options: Group "Dictionary?") -> Class EditableImage [Yields] (None);
        fn CreateTextureInTargetSpaceAsync(texture: Class EditableImage, wrapTextureTransfer: Class WrapTextureTransfer) -> Class EditableImage [Yields] (None);
    }),
];
