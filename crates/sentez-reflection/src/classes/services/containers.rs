//! The data model and its script, storage and starter containers.

use crate::schema::{d, ClassDef};

pub(in crate::classes) static CLASSES: &[ClassDef] = &[
    class!(Players: Instance [NotCreatable Service] {
        prop BanningEnabled: Primitive bool in "Behavior" [] (None None) [save load] = d::boolean(true);
        prop BubbleChat: Primitive bool in "Data" [ReadOnly NotReplicated] (None None) [];
        prop CharacterAutoLoads: Primitive bool in "Behavior" [NotReplicated] (None None) [save load] = d::boolean(true);
        prop ClassicChat: Primitive bool in "Data" [ReadOnly NotReplicated] (None None) [];
        prop LocalPlayer: Class Player in "Data" [ReadOnly NotReplicated] (None None) [];
        prop MaxPlayers: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [] = d::int(12);
        prop MaxPlayersInternal: Primitive int in "Data" [Hidden] (LocalUserSecurity LocalUserSecurity) [save load];
        prop NumPlayers: Primitive int in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
        prop PreferredPlayers: Primitive int in "Data" [ReadOnly NotReplicated] (None None) [];
        prop PreferredPlayersInternal: Primitive int in "Data" [Hidden] (LocalUserSecurity LocalUserSecurity) [save load];
        prop RespawnTime: Primitive float in "Data" [] (None None) [save load] = d::float(5.0);
        prop UseStrafingAnimations: Primitive bool in "Behavior" [] (None None) [save load];
        prop localPlayer: Class Player in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        prop numPlayers: Primitive int in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [];
        fn Chat(message: Primitive string) -> Primitive null [] (PluginSecurity);
        fn GetPlayerByUserId(userId: DataType User) -> Class Player [] (None);
        fn GetPlayerFromCharacter(character: Class Model) -> Class Player [] (None);
        fn GetPlayers() -> DataType Instances [] (None);
        fn SetChatStyle(style: Enum ChatStyle = "Classic") -> Primitive null [] (PluginSecurity);
        fn TeamChat(message: Primitive string) -> Primitive null [] (PluginSecurity);
        fn getPlayers() -> DataType Instances [Deprecated] (None);
        fn playerFromCharacter(character: Class Model) -> Class Player [Deprecated] (None);
        fn players() -> DataType Instances [Deprecated] (None);
        fn BanAsync(config: Group Dictionary) -> Primitive null [Yields] (None);
        fn CreateHumanoidModelFromDescription(description: Class HumanoidDescription, rigType: Enum HumanoidRigType, assetTypeVerification: Enum AssetTypeVerification = "Default") -> Class Model [Yields Deprecated] (None);
        fn CreateHumanoidModelFromDescriptionAsync(description: Class HumanoidDescription, rigType: Enum HumanoidRigType, assetTypeVerification: Enum AssetTypeVerification = "Default") -> Class Model [Yields] (None);
        fn CreateHumanoidModelFromUserId(userId: DataType User) -> Class Model [Yields Deprecated] (None);
        fn CreateHumanoidModelFromUserIdAsync(userId: DataType User) -> Class Model [Yields] (None);
        fn GetBanHistoryAsync(userId: DataType User) -> Class BanHistoryPages [Yields] (None);
        fn GetCharacterAppearanceAsync(userId: DataType User) -> Class Model [Yields Deprecated] (None);
        fn GetCharacterAppearanceInfoAsync(userId: DataType User) -> Group Dictionary [Yields] (None);
        fn GetFriendsAsync(userId: DataType User) -> Class FriendPages [Yields] (None);
        fn GetHumanoidDescriptionFromOutfitId(outfitId: Primitive int64) -> Class HumanoidDescription [Yields Deprecated] (None);
        fn GetHumanoidDescriptionFromOutfitIdAsync(outfitId: Primitive int64) -> Class HumanoidDescription [Yields] (None);
        fn GetHumanoidDescriptionFromUserId(userId: DataType User) -> Class HumanoidDescription [Yields Deprecated] (None);
        fn GetHumanoidDescriptionFromUserIdAsync(userId: DataType User) -> Class HumanoidDescription [Yields] (None);
        fn GetNameFromUserIdAsync(userId: DataType User) -> Primitive string [Yields] (None);
        fn GetProfileConfigurationFromUserIdAsync(userId: DataType User) -> Group Dictionary [Yields] (None);
        fn GetUserIdFromNameAsync(userName: Primitive string) -> Primitive int64 [Yields] (None);
        fn GetUserThumbnailAsync(userId: DataType User, thumbnailType: Enum ThumbnailType, thumbnailSize: Enum ThumbnailSize) -> Group Tuple [Yields] (None);
        fn UnbanAsync(config: Group Dictionary) -> Primitive null [Yields] (None);
        event PlayerAdded(player: Class Player) [] (None);
        event PlayerMembershipChanged(player: Class Player) [] (None);
        event PlayerRemoving(player: Class Player, reason: Enum PlayerExitReason) [] (None);
        event UserSubscriptionStatusChanged(user: Class Player, subscriptionId: Primitive string) [] (None);
    }),
    class!(ReplicatedFirst: Instance [NotCreatable Service] {
        fn RemoveDefaultLoadingScreen() -> Primitive null [] (None);
    }),
    class!(ReplicatedStorage: Instance [NotCreatable Service] {
    }),
    class!(ServerScriptService: Instance [NotCreatable Service NotReplicated] {
        prop LoadStringEnabled: Primitive bool in "Behavior" [NotReplicated NotScriptable] (None None) [save load];
    }),
    class!(ServerStorage: Instance [NotCreatable Service NotReplicated] {
    }),
    class!(ServiceProvider: Instance [NotCreatable NotBrowsable] {
        fn FindService(className: Primitive string) -> Class Instance [] (None);
        fn GetService(className: Primitive string) -> Class Instance [] (None);
        fn getService(className: Primitive string) -> Class Instance [Deprecated] (None);
        fn service(className: Primitive string) -> Class Instance [Deprecated] (None);
        event Close() [] (None);
        event ServiceAdded(service: Class Instance) [] (None);
        event ServiceRemoving(service: Class Instance) [] (None);
    }),
    class!(StarterPack: Instance [NotCreatable Service] {
    }),
    class!(StarterPlayer: Instance [NotCreatable Service] {
        prop AllowCustomAnimations: Primitive bool in "Character" [Hidden] (None RobloxScriptSecurity) [save load] = d::boolean(true);
        prop AutoJumpEnabled: Primitive bool in "Mobile" [] (None None) [save load] = d::boolean(true);
        prop CameraMaxZoomDistance: Primitive float in "Camera" [] (None None) [save load] = d::float(400.0);
        prop CameraMinZoomDistance: Primitive float in "Camera" [] (None None) [save load] = d::float(0.5);
        prop CameraMode: Enum CameraMode in "Camera" [] (None None) [save load];
        prop CharacterBreakJointsOnDeath: Primitive bool in "Character" [] (None None) [save load] = d::boolean(true);
        prop CharacterJumpHeight: Primitive float in "Character Jump Settings" [] (None None) [save load] = d::float(7.2);
        prop CharacterJumpPower: Primitive float in "Character Jump Settings" [] (None None) [save load] = d::float(50.0);
        prop CharacterMaxSlopeAngle: Primitive float in "Character" [] (None None) [save load] = d::float(89.0);
        prop CharacterUseJumpPower: Primitive bool in "Character Jump Settings" [] (None None) [save load] = d::boolean(true);
        prop CharacterWalkSpeed: Primitive float in "Character" [] (None None) [save load] = d::float(16.0);
        prop ClassicDeath: Primitive bool in "Character" [] (None None) [save load] = d::boolean(true);
        prop CreateDefaultPlayerModule: Primitive bool in "Controls" [] (None None) [save load] = d::boolean(true);
        prop DevCameraOcclusionMode: Enum DevCameraOcclusionMode in "Camera" [] (None None) [save load];
        prop DevComputerCameraMovementMode: Enum DevComputerCameraMovementMode in "Camera" [] (None None) [save load];
        prop DevComputerMovementMode: Enum DevComputerMovementMode in "Controls" [] (None None) [save load];
        prop DevTouchCameraMovementMode: Enum DevTouchCameraMovementMode in "Camera" [] (None None) [save load];
        prop DevTouchMovementMode: Enum DevTouchMovementMode in "Controls" [] (None None) [save load];
        prop EnableDynamicHeads: Enum LoadDynamicHeads in "Character" [NotScriptable] (None None) [save load];
        prop EnableMouseLockOption: Primitive bool in "Controls" [] (None None) [save load] = d::boolean(true);
        prop GameSettingsAvatar: Enum GameAvatarType in "Character" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load] = d::item("GameAvatarType", 1);
        prop GameSettingsR15Collision: Enum R15CollisionType in "Character" [Hidden NotReplicated] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop HealthDisplayDistance: Primitive float in "Data" [] (None None) [save load] = d::float(100.0);
        prop LoadCharacterAppearance: Primitive bool in "Character" [] (None None) [save load] = d::boolean(true);
        prop "LoadCharacterLayeredClothing ": Enum LoadCharacterLayeredClothing in "Character" [NotReplicated NotScriptable] (None None) [];
        prop LuaCharacterController: Enum CharacterControlMode in "Controls" [] (None None) [save load];
        prop NameDisplayDistance: Primitive float in "Data" [] (None None) [save load] = d::float(100.0);
        prop PlaceAvatarRules: Class Instance in "Character" [] (None None) [save load];
        prop PlayerModuleStatus: Primitive int in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop UseImprovedCharacterEvents: Enum RolloutState in "Character" [NotScriptable] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop UserEmotesEnabled: Primitive bool in "Character" [] (None None) [save load] = d::boolean(true);
    }),
    class!(DataModel: ServiceProvider [NotCreatable] {
        default Capabilities = d::unsupported("SecurityCapabilities");
        default SourceAssetId = d::int(0);
        prop CreatorId: Primitive int64 in "State" [ReadOnly NotReplicated] (None None) [];
        prop CreatorType: Enum CreatorType in "State" [ReadOnly NotReplicated] (None None) [];
        prop GameId: Primitive int64 in "State" [ReadOnly NotReplicated] (None None) [];
        prop GearGenreSetting: Enum GearGenreSetting in "State" [ReadOnly NotReplicated Deprecated] (None None) [];
        prop Genre: Enum Genre in "State" [ReadOnly NotReplicated] (None None) [];
        prop JobId: Primitive string in "JobInfo" [ReadOnly NotReplicated] (None None) [];
        prop MatchmakingType: Enum MatchmakingType in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop PlaceId: Primitive int64 in "State" [ReadOnly NotReplicated] (None None) [];
        prop PlaceVersion: Primitive int in "State" [ReadOnly NotReplicated] (None None) [];
        prop PrivateServerId: Primitive string in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop PrivateServerOwnerId: Primitive int64 in "Data" [ReadOnly NotReplicated] (None None) [save];
        prop ServerRegion: Primitive string in "JobInfo" [ReadOnly NotReplicated] (None None) [];
        prop VIPServerId: Primitive string in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [save];
        prop VIPServerOwnerId: Primitive int64 in "Data" [Hidden ReadOnly NotReplicated Deprecated] (None None) [save];
        prop RunService: Class RunService in "Data" [ReadOnly NotReplicated] (None None) [];
        prop lighting: Class Instance in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
        prop Workspace: Class Workspace in "Data" [ReadOnly NotReplicated] (None None) [];
        prop workspace: Class Workspace in "Data" [ReadOnly NotReplicated Deprecated] (None None) [];
        fn SetPlaceId(placeId: Primitive int64) -> Primitive null [] (PluginSecurity);
        fn SetUniverseId(universeId: Primitive int64) -> Primitive null [] (PluginSecurity);
        fn GetObjects(url: DataType ContentId) -> DataType Instances [] (PluginSecurity);
        fn BindToClose(function: DataType Function) -> Primitive null [] (None);
        fn GetJobsInfo() -> Group Array [] (PluginSecurity);
        fn GetMessage() -> Primitive string [Deprecated] (None);
        fn GetRemoteBuildMode() -> Primitive bool [Deprecated] (None);
        fn IsGearTypeAllowed(gearType: Enum GearType) -> Primitive bool [Deprecated] (None);
        fn IsLoaded() -> Primitive bool [] (None);
        fn SavePlace(saveFilter: Enum SaveFilter = "SaveAll") -> Primitive bool [Yields Deprecated] (None);
        event AllowedGearTypeChanged() [Deprecated] (None);
        event GraphicsQualityChangeRequest(betterQuality: Primitive bool) [] (None);
        event ItemChanged(object: Class Instance, descriptor: Primitive string) [Deprecated] (None);
        event Loaded() [] (None);
        event ServerLifecycleChanged(serverLifecycleChangedEvent: Group Dictionary) [] (None);
        event ServerLowMemoryWarning() [] (None);
        event ServerRestartScheduled(restartTime: DataType DateTime, source: Enum CloseReason, attributes: Group Dictionary) [] (None);
        callback OnClose() -> Group Tuple [Deprecated] (None);
    }),
    class!(StarterGui: BasePlayerGui [NotCreatable Service] {
        prop ClipsDescendantsSupportsRotation: Enum RolloutState in "Behavior" [NotScriptable] (None None) [save load];
        prop ProcessUserInput: Primitive bool in "Behavior" [Hidden NotReplicated] (PluginSecurity PluginSecurity) [];
        prop ResetPlayerGuiOnSpawn: Primitive bool in "Data" [Deprecated] (None None) [save load] = d::boolean(true);
        prop RtlTextSupport: Enum RtlTextSupport in "Behavior" [NotScriptable] (None None) [save load];
        prop ScreenOrientation: Enum ScreenOrientation in "Data" [] (None None) [save load] = d::item("ScreenOrientation", 2);
        prop ShowDevelopmentGui: Primitive bool in "Data" [] (None None) [save load] = d::boolean(true);
        prop StudioDefaultStyleSheet: Class StyleSheet in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop StudioInsertWidgetLayerCollectorAutoLinkStyleSheet: Class StyleSheet in "Data" [Hidden] (RobloxScriptSecurity RobloxScriptSecurity) [save load];
        prop VirtualCursorMode: Enum VirtualCursorMode in "Behavior" [NotScriptable] (None None) [save load];
        fn GetCoreGuiEnabled(coreGuiType: Enum CoreGuiType) -> Primitive bool [] (None);
        fn SetCore(parameterName: Primitive string, value: Group Variant) -> Primitive null [] (None);
        fn SetCoreGuiEnabled(coreGuiType: Enum CoreGuiType, enabled: Primitive bool) -> Primitive null [] (None);
        fn GetCore(parameterName: Primitive string) -> Group Variant [Yields] (None);
    }),
];
