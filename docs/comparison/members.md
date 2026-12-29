# Üye ve özellik farkları

[Özet](README.md) · [Sınıflar ve servisler](classes.md) · [Kaynak verisi ve Actions çıktısı](https://github.com/solidsoldi/lele/actions/runs/52590331946)

Ortak 120 tanımda **1.606** doğrudan üye aynı türe ve ada sahip. Referansta ayrıca 217 işlev, 85 özellik ve 49 olay bildiriliyor. Bunların içinde dahili, eski ve özel erişim gerektiren üyeler var. Yalnız Sentez’de bulunan tek doğrudan bildirim `Workspace.ReplicateInstanceDestroySetting`. Üst sınıfların üyeleri tekrar sayılmadı. Parametreler, dönüş tipi, varsayılan değerler ve davranış bu sayılara dahil değil.

## Ortak özelliklerdeki farklar

Sentez yedi özellikte hedefi dış sınıf olarak bildiriyor. Dört harita için okuma ve yazma yetkisi farklı. Bunlar şemadaki değerler. Gerçek erişim izninin denetimi ayrıca sınanmalı. Ortak özelliklerde karşılaştırılan kategori, seçilmiş etiketler ve ortak verisi olan kayıt/yükleme alanlarında başka fark saptanmadı.

| Özellik | Alan | Sentez | Rustudio |
|---|---|---|---|
| GuiBase2d.RootLocalizationTable | type | ExternalClass LocalizationTable | Class LocalizationTable |
| GuiButton.HoverHapticEffect | type | ExternalClass HapticEffect | Class HapticEffect |
| GuiButton.PressHapticEffect | type | ExternalClass HapticEffect | Class HapticEffect |
| Player.Team | type | ExternalClass Team | Class Team |
| ProximityPrompt.RootLocalizationTable | type | ExternalClass LocalizationTable | Class LocalizationTable |
| StarterGui.StudioDefaultStyleSheet | type | ExternalClass StyleSheet | Class StyleSheet |
| StarterGui.StudioInsertWidgetLayerCollectorAutoLinkStyleSheet | type | ExternalClass StyleSheet | Class StyleSheet |
| SurfaceAppearance.ColorMap | read | None | PluginSecurity |
| SurfaceAppearance.ColorMap | write | None | PluginSecurity |
| SurfaceAppearance.MetalnessMap | read | None | PluginSecurity |
| SurfaceAppearance.MetalnessMap | write | None | PluginSecurity |
| SurfaceAppearance.NormalMap | read | None | PluginSecurity |
| SurfaceAppearance.NormalMap | write | None | PluginSecurity |
| SurfaceAppearance.RoughnessMap | read | None | PluginSecurity |
| SurfaceAppearance.RoughnessMap | write | None | PluginSecurity |

## Yalnız Rustudio şemasında bildirilen üyeler

␠ işareti adın sonundaki boşluğu gösterir.

### AnimationTrack

- **İşlev** · `GetDebugData`, `GetInternalDebugData`, `ResetGraph`, `UpdateGraphNodeDefinition`, `UpdateGraphNodeProperty`
- **Olay** · `ParameterChanged`

### Animator

- **İşlev** · `GetPlayingAnimationTracksCoreScript`, `LoadAnimationCoreScript`, `LoadStreamAnimation`, `LoadStreamAnimationForSelfieView_deprecated`, `LoadStreamAnimationV2`, `StepAnimationsInternal`, `SynchronizeWith`
- **Olay** · `AnimationPlayedCoreScript`, `AnimationStreamTrackPlayed`

### Atmosphere

- **Özellik** · `StartDistance`

### BallSocketConstraint

- **Özellik** · `EnableSkinning`

### BasePart

- **İşlev** · `GetPhysicsCost`

### BasePlayerGui

- **İşlev** · `GetGuiObjectsInCircle`

### Camera

- **İşlev** · `SetImageServerView`
- **Olay** · `FirstPersonTransition`

### CanvasGroup

- **Özellik** · `ResolutionScale`

### CollectionService

- **İşlev** · `GetAllCollections`, `GetTagAddedSignal`, `GetTagRemovedSignal`

### ContextActionService

- **İşlev** · `BindCoreAction`, `BindCoreActionAtPriority`, `BindCoreActivate`, `CallFunction`, `FireActionButtonFoundSignal`, `GetAllBoundCoreActionInfo`, `GetBoundCoreActionInfo`, `GetInputContexts`, `GetInputSchemaKeyCodeTree`, `UnbindCoreAction`, `UnbindCoreActivate`
- **Olay** · `BoundActionAdded`, `BoundActionChanged`, `BoundActionRemoved`, `GetActionButtonEvent`, `InputContextsChanged`, `OpenInputActionManagerSignal`

### DataModel

- **Özellik** · `Environment`, `IsPioneerBuild`, `IsSFFlagsLoaded`, `PioneerSource`
- **İşlev** · `DefineFastFlag`, `DefineFastInt`, `DefineFastString`, `GetEngineFeature`, `GetFastFlag`, `GetFastInt`, `GetFastString`, `GetObjectsAllOrNone`, `GetObjectsAsync`, `GetObjectsList`, `GetPioneerRootPlaceId`, `GetPioneerSource`, `GetPlaySessionId`, `HttpGetAsync`, `HttpPostAsync`, `InsertObjectsAndJoinIfLegacyAsync`, `IsContentLoaded`, `IsPioneerApp`, `IsUniverseMetadataLoaded`, `Load`, `OpenLogsFolder`, `OpenScreenshotsFolder`, `OpenVideosFolder`, `SetFastFlagForTesting`, `SetFastIntForTesting`, `SetFastStringForTesting`, `SetFlagVersion`, `SetIsLoaded`, `Shutdown`, `getGameTime`
- **Olay** · `ClientMemoryPressureChanged`, `ScreenshotReady`, `ScreenshotSavedToAlbum`, `UniverseMetadataLoaded`

### Debris

- **İşlev** · `SetLegacyMaxItems`

### Decal

- **Özellik** · `LocalizedTextureContent`

### GuiBase2d

- **Özellik** · `ClippedRect`, `IsNotOccluded`, `RawRect2D`, `TotalGroupScale`

### GuiObject

- **Özellik** · `SelectionRect2D`
- **İşlev** · `TweenPositionInternal`, `TweenSizeAndPositionInternal`, `TweenSizeInternal`

### HttpService

- **İşlev** · `CreateWebStreamClientInternal`, `GetUserAgent`, `RequestAccessTokenScopesAsync`, `RequestInternal`, `SetHttpEnabled`

### Humanoid

- **Özellik** · `InternalDisplayName`
- **İşlev** · `ApplyAvatarRules`, `CacheDefaults`, `ComputeOriginalSizeForPart`, `ComputeR15BodyBoundingBox`, `GetAccessoryHandleScale`, `PlayAvatarEffectAsync`, `PlayEmoteAndGetAnimTrackById`, `SetClickToWalkEnabled`
- **Olay** · `ClusterCompositionFinished`, `EmoteTriggered`

### ImageButton

- **Özellik** · `ContentImageSize`
- **İşlev** · `SetEnableContentImageSizeChangedEvents`

### ImageLabel

- **Özellik** · `ContentImageSize`
- **İşlev** · `SetEnableContentImageSizeChangedEvents`

### Instance

- **Özellik** · `DataCost`

### LayerCollector

- **Özellik** · `TabKeyboardNavigation`

### Lighting

- **Özellik** · `AmbientOcclusionIntensity`

### Motor6D

- **Özellik** · `EnableSkinning`

### PVInstance

- **Özellik** · `Pivot Offset`

### PhysicsService

- **İşlev** · `IkSolve`, `LocalIkSolve`

### Player

- **Özellik** · `AppearanceDidLoad`, `ChatAvailabilityStatus`, `ChatMode`, `DataComplexityLimit`, `Guest`, `MaximumSimulationRadius`, `OsPlatform`, `PlatformName`, `Presence`, `SimulationRadius`, `Teleported`, `UnfilteredChat`, `VRDevice`, `VREnabled`, `VoiceChatVolume`
- **İşlev** · `AddReplicationFocusPosition`, `AddToBlockList`, `GetBlockListInitialized`, `GetCanManageAsync`, `GetFriendStatus`, `GetGameSessionID`, `GetGlobalUserId`, `GetSeatRequested`, `GetToolRequested`, `GetUnder13`, `HasBlockedPlayer`, `HasSpawnEffectPlayed`, `LoadCharacterBlocking`, `LoadData`, `NotifyAgeCheckPassed`, `OverrideStreamingRadii`, `PinStreamingForInstance`, `PinStreamingForInstanceByUniqueId`, `PromptSecurityChallengeAsync`, `RemoveCharacter`, `RemoveReplicationFocusPosition`, `RequestFriendship`, `RequestSeat`, `RequestTool`, `RevokeFriendship`, `SaveData`, `SetBlockListInitialized`, `SetCharacterAppearanceJson`, `SetChatTranslationSettingsLocaleId`, `SetExperienceSettingsLocaleId`, `SetHasRobloxSubscription`, `SetMembershipType`, `SetModerationAccessKey`, `SetUnder13`, `UnpinStreamingForInstance`, `UpdatePlayerBlocked`
- **Olay** · `BlockListChanged`, `CloudEditSelectionChanged`, `FriendStatusChanged`, `InstancePinned`, `InstanceUnpinned`, `SimulationRadiusChanged`, `StreamingPinComplete`

### PlayerScripts

- **İşlev** · `GetRegisteredComputerCameraMovementModes`, `GetRegisteredComputerMovementModes`, `GetRegisteredTouchCameraMovementModes`, `GetRegisteredTouchMovementModes`
- **Olay** · `ComputerCameraMovementModeRegistered`, `ComputerMovementModeRegistered`, `TouchCameraMovementModeRegistered`, `TouchMovementModeRegistered`

### Players

- **İşlev** · `CreateLocalPlayer`, `CreateThumbnailPlayer`, `IsAdPlaying`, `ReportAbuse`, `ReportAbuseV3`, `ReportAvatarAbuse`, `ReportChatAbuse`, `ResetLocalPlayer`, `SetLocalPlayerInfo`, `WhisperChat`
- **Olay** · `AdPlayingChanged`, `FriendRequestEvent`, `PlayerChatted`, `PlayerConnecting`, `PlayerDisconnecting`, `PlayerRejoining`, `PromptAgeCheckRequested`

### ProximityPrompt

- **Özellik** · `CollisionGroup`

### ReplicatedFirst

- **İşlev** · `IsDefaultLoadingGuiRemoved`, `IsFinishedReplicating`, `SetDefaultLoadingGuiRemoved`
- **Olay** · `DefaultLoadingGuiRemoved`, `FinishedReplicating`, `RemoveDefaultLoadingGuiSignal`

### RigidConstraint

- **Özellik** · `EnableSkinning`

### RunService

- **Özellik** · `ClientGitHash`
- **İşlev** · `GetControlAndVariantRolloutFlags`, `GetCoreScriptVersion`, `GetRobloxArchitecture`, `GetRobloxClientChannel`, `GetRobloxClientIxpEnrolledExperiments`, `GetRobloxGuiFocused`, `GetRobloxVersion`, `GetTotalScriptPlusExecutionTime`, `IsTeamCreateViewer`, `Set3dRenderingEnabled`, `SetRobloxGuiFocused`, `getThrottleFramerateEnabled`, `setThrottleFramerateEnabled`
- **Olay** · `RobloxGuiFocusedChanged`

### ScreenGui

- **Özellik** · `IgnoresTitleBarReservation`, `OnTopOfCoreBlur`

### Script

- **İşlev** · `GetHash`

### ScrollingFrame

- **Özellik** · `DraggingScrollBar`, `HorizontalBarRect`, `MaxCanvasPosition`, `ScrollRate`, `ScrollVelocity`, `SmoothScroll`, `VerticalBarRect`
- **İşlev** · `ClearInertialScrolling`, `GetSampledInertialVelocity`, `ScrollToTop`

### ServiceProvider

- **Olay** · `CloseLate`

### SoundService

- **İşlev** · `BeginRecording`, `DebugClearDetachedPlaybacks`, `EnableDetachedPlaybackMetadata`, `EndRecording`, `GetAudioApiByDefault`, `GetAudioInstances`, `GetDetachedPlaybackData`, `GetInputDevices`, `GetListenerWorldCFrame`, `GetOutputDevice`, `GetOutputDevices`, `GetPeakLevel`, `GetRecordingDevices`, `GetSoundMemoryData`, `InsertAsset`, `SetAudioApiByDefault`, `SetOutputDevice`, `SetRecordingDevice`, `SetSoundEnabled`
- **Olay** · `AudioDeviceInputAdded`, `AudioInstanceAdded`, `DeviceListChanged`, `OpenAttenuationCurveEditorSignal`, `OpenAudioCompressorEditorSignal`, `OpenAudioEqualizerEditorSignal`, `OpenDirectionalCurveEditorSignal`

### StarterGui

- **Özellik** · `InteractionMode`
- **İşlev** · `RegisterGetCore`, `RegisterSetCore`
- **Olay** · `CoreGuiChangedSignal`

### StarterPlayer

- **Özellik** · `AvatarJointUpgrade`, `LoadCharacterLayeredClothing␠`
- **İşlev** · `ClearDefaults`, `GetLoadCharacterLayeredClothing`, `SetLoadCharacterLayeredClothing`

### SurfaceAppearance

- **Özellik** · `AlphaMode`, `ColorMapContent`, `EmissiveMaskContent`, `EmissiveStrength`, `EmissiveTint`, `MetalnessMapContent`, `NormalMapContent`, `ResampleMode`, `RoughnessMapContent`, `SurfaceSlot`, `TexturePack`, `TexturePackContent`

### Terrain

- **Özellik** · `ExpandedTerrainResolved`, `LastUsedModificationMethod`
- **İşlev** · `CanSmoothVoxelsBeUpgraded`, `CreateVoxelBuffer_beta`, `DrawBufferAsync`, `FillBallSlot`, `FillBlockSlot`, `FillCylinderSlot`, `FillRegionSlot`, `FillWedgeSlot`, `GenerateWaterFlowMap`, `GetTerrainWireframe`, `IsMaterialSlotInvalid`, `ReadBufferAsync`, `ReplaceMaterialInTransform`, `ReplaceMaterialInTransformSubregion`, `ReplaceMaterialInTransformSubregionSlot`, `ResetWaterFlowMap`, `SetMaterialInTransform`, `SetMaterialInTransformSubregion`, `SetMaterialInTransformSubregionSlot`, `SmoothRegion`, `SmoothRegionMaterialSlots`
- **Olay** · `GridBackendReloadRequired`

### TextBox

- **Özellik** · `ManualFocusRelease`, `OverlayNativeInput`, `ReturnKeyType`, `ShouldEmitReturnEvents`, `ShouldEmitTabEvents`, `ShouldEmitUpAndDownArrowEvents`, `TextInputType`
- **İşlev** · `ResetKeyboardMode`, `SetTextFromInput`

### TextButton

- **İşlev** · `SetTextFromInput`

### TextLabel

- **İşlev** · `SetTextFromInput`

### UserInputService

- **Özellik** · `BottomBarSize`, `NavBarSize`, `OnScreenKeyboardAnimationDuration`, `OverrideMouseIconBehavior`, `RightBarSize`, `StatusBarSize`
- **İşlev** · `CreateVirtualInputForPluginGuiId`, `GetDeviceLevel`, `GetDeviceType`, `GetPasteText`, `GetPlatform`, `SendAppUISizes`
- **Olay** · `StatusBarTapped`

### Weld

- **Özellik** · `EnableSkinning`

### Workspace

- **Özellik** · `NextGenerationReplicationAlias`, `PlayerScriptsUseInputActionSystemAlias`, `SignalBehaviorAlias`, `StreamingEnabledAlias`, `UseFixedSimulationAlias`
- **İşlev** · `ExperimentalSolverIsEnabled`, `SetAvatarUnificationMode`, `SetMeshPartHeadsAndAccessories`, `SetPhysicsThrottleEnabled`

### WorldRoot

- **Özellik** · `PhysicsStepTime`
- **İşlev** · `CacheCurrentTerrain`, `ClearCachedTerrain`, `GetAwakeContactNormals`, `GetAwakeContactParts`, `GetAwakeContactPositions`, `RaycastCachedTerrain`, `SetInsertPoint`, `Simulate`
