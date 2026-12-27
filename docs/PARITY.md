# Sentez karşılaştırma listesi

Kaynak [rustudio 1c0e264](https://github.com/rustudio-org/rustudio/tree/1c0e264). Kısmi satırlarda yalnız belirtilen bölüm incelendi. Gerçek pencere denenmedi.

## Paneller ve araçlar

Sentez yolları `crates/sentez-studio/src/` altındadır. İlk açık iş yön küpünün kurulu içerikle Windows kontrolüdür.

| Alan | Referans | Sentez | Durum | Fark veya açık kontrol | Öncelik |
|---|---|---|---|---|---|
| Viewport | src/viewport.rs 6459–6698, 7046–7130 | viewport/view_cube.rs, viewport/view_cube/installed.rs | Kısmi | Yüz ve ok hedefleri, hover, gizleme ve yedek çizim pencere kontrolü bekliyor. Kenar ve köşelerde bağımsız çapraz hedef yok. | 1 |
| Kamera | crates/rustudio-render/src/camera.rs 161–191 | viewport/view_cube.rs | Kısmi | Sentez ara dönüşte roll saklamıyor. Merkez ışınının isabeti odak uzaklığını belirliyor. | 1 |
| İçerik | crates/rustudio-core/src/mesh.rs 412–549 | viewport/view_cube/mesh.rs | Kısmi | 1–5 statik biçimleri hedefleniyor. 6–7, kemikli veri ve bulunamayan dosyalar yedek çizime gider. | 1 |
| Properties | src/props_layout.rs 24–220, src/properties.rs 1750–1819 | panels/properties/collect.rs, panels/properties/mod.rs | Kısmi | Özel Origin ve Pivot satırları, sınıf metadata sırası, karma seçim, salt okunur bileşenler ve undo kontrolü açık. | 2 |
| Alan düzenleyicileri | src/color_editors.rs, src/prop_slider.rs 123–156 | panels/properties/editors.rs, panels/properties/components.rs | Açık | Renk, sürgü ve açılır satır davranışı karşılaştırılacak. | 2 |
| Explorer | src/explorer.rs 64–79 | panels/explorer/mod.rs | Kısmi | Masaüstü 20 px satır ve 14 px girinti eşleşiyor. Sürükleme, çoklu seçim ve dokunmatik ölçüler açık. | 3 |
| Output | src/output_panel.rs 25–40 | panels/output.rs | Kısmi | Mesaj paleti karşılaştırıldı. Bağlam şeritleri ve satır yüksekliği kontrol edilecek. | 3 |
| Assets | src/studio_ribbon.rs 1715–1723, src/studio_ui.rs 628–635 | panels/assets/mod.rs, panels/assets/browser.rs | Kısmi | Giriş düğmesi ve menü sırası incelendi. Tarayıcı içi seçim ve içe aktarma açık. | 3 |
| Ribbon | src/studio_ribbon.rs 46–74 | ui/widgets/ribbon_button.rs | Kısmi | Normal ölçüler eşleşiyor. Dar ve simge düzenleri açık. | 3 |
| Menü | src/studio_ui.rs 540–546, 624–635 | ui/widgets/menu.rs | Kısmi | View Selector eklendi. Window altındaki eksik araçlar ve etkinlik durumları açık. | 3 |
| Pencere | src/window_chrome.rs 87–88 | chrome/title_bar.rs | Açık | Başlık düğmeleri ve DPI ölçeği | 3 |
| Script | src/script_editor.rs 5216, 6583 | script_editor/mod.rs | Kısmi | Tüm betiklerde arama kısayolu eşleşiyor. Sekme, katlama ve arama penceresi açık. | 3 |
| Kısayollar | src/shortcuts.rs 313–331, 649–708 | actions/shortcuts.rs, shortcuts.rs | Kısmi | Panel aramaları ve bağlama önbelleği eklendi. Odak kapsamları kontrol edilecek. | 3 |
| Komut çubuğu | src/studio_ui.rs 670 | command_bar.rs | Açık | Geçmiş ve odak geçişi | 3 |

## Sınıflar

299 doğrudan sınıf tanımı. Referans sütunundaki **API**, `crates/rustudio-core/src/api.rs` içindeki sınıf ve üye çözümlemesidir (80, 153, 319–375). **VM**, `crates/rustudio-engine/src/runtime.rs` dosyasıdır. Sentez yolları `crates/sentez-reflection/src/classes/` altındadır. Davranış dosyaları için **Luau** kökü `crates/sentez-luau/src/api/` dizinidir.

Açık satırlarda varsayılanlar, olaylar ve metotlar henüz doğrulanmadı. Adaylar, tanımda olup Luau katmanında aynı adla bulunmayan ilk üç metottur. Bunlar uygulama eksikliğinin kanıtı değildir. Yeni ses, ışık, efekt veya ağ sistemi isteyen işler yalnız listelenir.

| Sınıf | Referans | Sentez | Durum | Fark veya açık kontrol | Öncelik |
|---|---|---|---|---|---|
| Accessory | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Accoutrement | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Actor | API | parts.rs | Açık | Aday BindToMessage, BindToMessageParallel, SendMessage | 2 |
| AdGui | API | gui/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AlignOrientation | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AlignPosition | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AngularVelocity | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Animation | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AnimationClip | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AnimationConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AnimationController | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AnimationTrack | API | characters.rs | Açık | Aday GetParameter, GetParameterDefaults, GetTargetInstance | 2 |
| Animator | API | characters.rs | Açık | Aday ApplyJointVelocities, GetTrackByAnimationId, RegisterEvaluationParallelCallback | 2 |
| ArcHandles | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AssetService | API | services/assets.rs | Açık | Aday CreateEditableImage, CreateEditableMesh, ComposeDecalAsync | 2 |
| AssetSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Atmosphere | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Attachment | API | joints.rs | Açık | Aday GetAxis, GetConstraints, GetSecondaryAxis | 2 |
| Backpack | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BackpackItem | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BadgeService | API | services/social.rs | Açık | Aday AwardBadge, AwardBadgeAsync, CheckUserBadgesAsync | 2 |
| BallSocketConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BasePart | API | parts.rs | Açık | Aday AngularAccelerationToTorque, BindToCollisionSummaries, BreakJoints | 2 |
| BasePlayerGui | API | other.rs | Açık | Aday GetGuiObjectsAtPosition | 2 |
| BaseRemoteEvent | API | scripting.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| BaseScript | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BaseWrap | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Beam | API | effects.rs | Liste | Aday SetTextureOffset | 4 |
| BevelMesh | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BillboardGui | API | gui/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BinaryStringValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BindableEvent | API | scripting.rs | Açık | Aday Fire | 2 |
| BindableFunction | API | scripting.rs | Açık | Aday Invoke | 2 |
| BlockMesh | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BloomEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| BlurEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| BodyAngularVelocity | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BodyColors | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BodyForce | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BodyGyro | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BodyMover | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BodyPosition | API | joints.rs | Açık | Aday GetLastForce | 2 |
| BodyVelocity | API | joints.rs | Açık | Aday GetLastForce | 2 |
| Bone | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BoolValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BoxHandleAdornment | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BrickColorValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Camera | API | parts.rs | Açık | Aday GetLargestCutoffDistance, GetPanSpeed, GetPartsObscuringTarget | 2 |
| CanvasGroup | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| CFrameValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ChangeHistoryService | API | services/studio.rs | Açık | Aday FinishRecording, GetCanRedo, GetCanUndo | 2 |
| ChannelSelectorSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| CharacterAppearance | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| CharacterMesh | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Chat | API | services/social.rs | Açık | Aday Chat, InvokeChatCallback, RegisterChatCallback | 2 |
| ChorusSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| ClickDetector | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Clothing | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Clouds | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| CollectionService | API | services/world.rs | Açık | Aday CreateCollection, GetAllTags, GetCollection | 2 |
| Color3Value | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ColorCorrectionEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| ColorGradingEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| CompressorSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Configuration | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Constraint | API | joints.rs | Açık | Aday GetDebugAppliedForce, GetDebugAppliedTorque | 2 |
| ContentProvider | API | services/assets.rs | Açık | Aday GetAssetFetchStatus, GetAssetFetchStatusChangedSignal, ListEncryptedAssets | 2 |
| ContextActionService | API | services/runtime.rs | Açık | Aday BindActionToInputTypes, BindActivate, GetAllBoundActionInfo | 2 |
| CornerWedgePart | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| CustomSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| CylinderMesh | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| CylindricalConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| DataModel | API | services/containers.rs | Açık | Aday SetPlaceId, SetUniverseId, GetObjects | 2 |
| DataModelMesh | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| DataStoreService | API | services/runtime.rs | Açık | Aday GetDataStore, GetGlobalDataStore, GetOrderedDataStore | 2 |
| Debris | API | services/world.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Decal | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| DepthOfFieldEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Dialog | API | other.rs | Açık | Aday GetCurrentPlayers | 2 |
| DialogChoice | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| DistortionSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| DockWidgetPluginGui | API | gui/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| DoubleConstrainedValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| DragDetector | API | other.rs | Açık | Aday AddConstraintFunction, GetReferenceFrame, RestartDrag | 2 |
| DynamicRotate | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| EchoSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| EqualizerSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Explosion | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| FaceControls | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| FaceInstance | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| File | API | other.rs | Açık | Aday GetBinaryContents, GetTemporaryId | 2 |
| FileMesh | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Fire | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| FlangeSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Folder | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ForceField | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| FormFactorPart | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Frame | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Geometry | API | services/world.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Glue | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiBase | API | gui/base.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiBase2d | API | gui/base.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiBase3d | API | gui/base.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiButton | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiLabel | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiObject | API | gui/objects.rs | Açık | Aday TweenPosition, TweenSize, TweenSizeAndPosition | 2 |
| GuiService | API | services/runtime.rs | Açık | Aday AddSelectionParent, AddSelectionTuple, CloseInspectMenu | 2 |
| HandleAdornment | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Handles | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| HandlesBase | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Hat | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Highlight | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| HingeConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| HopperBin | API | parts.rs | Açık | Aday Disable | 2 |
| HttpService | API | services/runtime.rs | Açık | Aday CreateWebStreamClient, GetSecret | 2 |
| Humanoid | API | characters.rs | Açık | Aday AddAccessory, AddCustomStatus, AddStatus | 2 |
| HumanoidDescription | API | characters.rs | Açık | Aday AddEmote, GetAccessories, GetEmotes | 2 |
| ImageButton | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ImageLabel | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| InputActionLabel | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| InsertService | API | services/assets.rs | Açık | Aday ApproveAssetId, ApproveAssetVersionId, Insert | 2 |
| Instance | API | core.rs | Açık | Aday GetStyled, GetStyledPropertyChangedSignal, QueryDescendants | 2 |
| InstanceAdornment | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| IntConstrainedValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| IntersectOperation | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| IntValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| JointInstance | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Keyframe | API | characters.rs | Açık | Aday AddMarker, AddPose, GetMarkers | 2 |
| KeyframeSequence | API | characters.rs | Açık | Aday AddKeyframe, GetKeyframes, RemoveKeyframe | 2 |
| LayerCollector | API | gui/containers.rs | Açık | Aday GetGuiObjectsAtPosition, GetLayoutNodeTree | 2 |
| Light | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Lighting | API | services/world.rs | Liste | Aday GetMinutesAfterMidnight, GetMoonDirection, GetMoonPhase | 4 |
| LinearVelocity | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| LineForce | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| LocalizationService | API | services/social.rs | Açık | Aday GetCorescriptLocalizations, GetTableEntries, GetTranslatorForPlayer | 2 |
| LocalizationTable | API | other.rs | Açık | Aday GetContents, GetEntries, GetString | 2 |
| LocalScript | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| LuaSourceContainer | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ManualSurfaceJointInstance | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ManualWeld | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| MarketplaceService | API | services/assets.rs | Açık | Aday BindReceiptHandler, OpenShop, PromptBulkPurchase | 2 |
| MaterialService | API | services/assets.rs | Açık | Aday GetBaseMaterialOverride, GetMaterialVariant, SetBaseMaterialOverride | 2 |
| MaterialVariant | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| MeshPart | API | parts.rs | Açık | Aday ApplyMesh, GetSurfaceSlotsAsync | 2 |
| MessagingService | API | services/social.rs | Açık | Aday PublishAsync, SubscribeAsync | 2 |
| Model | VM 11134–11145, 11298–11361 | parts.rs, Luau/model.rs | Kısmi | Ana parça metotları eklendi. Ölçek ve eklem davranışı açık. | 2 |
| ModuleScript | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Motor | API | joints.rs | Açık | Aday SetDesiredAngle | 2 |
| Motor6D | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Mouse | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| NegateOperation | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| NoCollisionConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| NumberPose | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| NumberValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Object | API | core.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ObjectValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| PackageLink | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Pants | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Part | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| PartAdornment | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ParticleEmitter | API | effects.rs | Liste | Aday Clear, Emit | 4 |
| PartOperation | API | parts.rs | Açık | Aday SubstituteGeometry | 2 |
| Path | API | other.rs | Açık | Aday GetPointCoordinates, GetWaypoints, CheckOcclusionAsync | 2 |
| PathfindingService | API | services/world.rs | Açık | Aday CreatePath, ComputeRawPathAsync, ComputeSmoothPathAsync | 2 |
| PhysicsService | API | services/world.rs | Açık | Aday CollisionGroupContainsPart, CreateCollisionGroup, GetCollisionGroupId | 2 |
| PitchShiftSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| PlaneConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Platform | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Player | API | other.rs | Açık | Aday AddReplicationFocus, ClearCachedAvatarAppearance, ClearCharacterAppearance | 2 |
| PlayerGui | API | other.rs | Açık | Aday GetTopbarTransparency, SetTopbarTransparency | 2 |
| PlayerMouse | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Players | API | services/containers.rs | Açık | Aday Chat, GetPlayerByUserId, SetChatStyle | 2 |
| PlayerScripts | API | other.rs | Açık | Aday ClearComputerCameraMovementModes, ClearComputerMovementModes, ClearTouchCameraMovementModes | 2 |
| Plugin | API | other.rs | Açık | Aday CreatePluginAction, CreatePluginMenu, CreateToolbar | 2 |
| PluginGui | API | gui/containers.rs | Açık | Aday BindToClose, GetRelativeMousePosition | 2 |
| PointLight | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Pose | API | characters.rs | Açık | Aday AddSubPose, GetSubPoses, RemoveSubPose | 2 |
| PoseBase | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| PostEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| PrismaticConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ProceduralModel | API | parts.rs | Açık | Aday ForceGeneration, WaitForGenerationAsync | 2 |
| ProximityPrompt | API | other.rs | Açık | Aday InputHoldBegin, InputHoldEnd | 2 |
| ProximityPromptService | API | services/world.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| PVAdornment | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| PVInstance | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| QWidgetPluginGui | API | gui/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RayValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RelativeGui | API | gui/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RemoteEvent | API | scripting.rs | Liste | Aday FireAllClients, FireClient, FireServer | 4 |
| RemoteFunction | API | scripting.rs | Liste | Aday InvokeClient, InvokeServer | 4 |
| RenderSettings | API | services/studio.rs | Açık | Aday GetMaxQualityLevel | 2 |
| ReplicatedFirst | API | services/containers.rs | Açık | Aday RemoveDefaultLoadingScreen | 2 |
| ReplicatedStorage | API | services/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ReverbSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| RigidConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RodConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RopeConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Rotate | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RunService | VM 12943–12953 | services/runtime.rs, Luau/run_service.rs | Kısmi | IsStudio ve IsRunMode güncellendi. Tek süreçte sunucu ve istemci rolleri ortak. | 2 |
| ScreenGui | API | gui/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Script | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ScrollingFrame | API | gui/objects.rs | Açık | Aday GetScrollVelocity, ResetScrollVelocity | 2 |
| Seat | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Selection | API | services/studio.rs | Açık | Aday Add, Get, Set | 2 |
| SelectionBox | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SelectionSphere | API | gui/adornments.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ServerScriptService | API | services/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ServerStorage | API | services/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ServiceProvider | API | services/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Shirt | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ShirtGraphic | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SkateboardPlatform | API | parts.rs | Açık | Aday ApplySpecificImpulse | 2 |
| Skin | API | characters.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Sky | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SlidingBallConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Smoke | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Snap | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Sound | API | effects.rs | Liste | Aday Pause, Resume | 4 |
| SoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| SoundGroup | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| SoundService | API | services/world.rs | Liste | Aday GetInputDevice, GetListener, GetMixerTime | 4 |
| Sparkles | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| SpawnLocation | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SpecialMesh | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SpotLight | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| SpringConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StarterCharacterScripts | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StarterGui | API | services/containers.rs | Açık | Aday GetCoreGuiEnabled, SetCore, SetCoreGuiEnabled | 2 |
| StarterPack | API | services/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StarterPlayer | API | services/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StarterPlayerScripts | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Stats | API | services/studio.rs | Açık | Aday GetHarmonyQualityLevel, GetMemoryCategoryNames, GetMemoryUsageMbAllCategories | 2 |
| StringValue | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Studio | API | services/studio.rs | Açık | Aday GetAvailableThemes | 2 |
| SunRaysEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| SurfaceAppearance | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SurfaceGui | API | gui/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SurfaceGuiBase | API | gui/containers.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SurfaceLight | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Team | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Teams | API | services/social.rs | Açık | Aday GetTeams, RebalanceTeams | 2 |
| TeleportService | API | services/social.rs | Açık | Aday Block, GetArrivingTeleportGui, GetLocalPlayerTeleportData | 2 |
| Terrain | API | parts.rs | Açık | Aday AutowedgeCell, AutowedgeCells, CellCenterToWorld | 2 |
| TerrainDetail | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| TestService | API | services/studio.rs | Açık | Aday Check, Checkpoint, Done | 2 |
| TextBox | API | gui/objects.rs | Açık | Aday CaptureFocus, IsFocused, ReleaseFocus | 2 |
| TextButton | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| TextChannelWindow | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| TextChatService | API | services/social.rs | Açık | Aday DisplayBubble, CanUserChatAsync, CanUsersChatAsync | 2 |
| TextLabel | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Texture | API | effects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Tool | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Torque | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| TorsionSpringConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Trail | API | effects.rs | Açık | Aday Clear | 2 |
| TremoloSoundEffect | API | effects.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| TriangleMeshPart | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| TrussPart | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| TweenService | API | services/runtime.rs | Açık | Aday Create, GetValue, SmoothDamp | 2 |
| UIAspectRatioConstraint | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIBase | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIComponent | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIConstraint | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UICorner | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIDragDetector | API | gui/components.rs | Açık | Aday AddConstraintFunction, GetReferencePosition, GetReferenceRotation | 2 |
| UIFlexItem | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIGradient | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIGridLayout | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIGridStyleLayout | API | gui/components.rs | Açık | Aday ApplyLayout, SetCustomSortFunction | 2 |
| UILayout | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIListLayout | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIPadding | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIPageLayout | API | gui/components.rs | Açık | Aday JumpTo, JumpToIndex, Next | 2 |
| UIScale | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIShadow | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UISizeConstraint | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIStroke | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UITableLayout | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UITextSizeConstraint | API | gui/components.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UnionOperation | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UniversalConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UnreliableRemoteEvent | API | scripting.rs | Liste | Aday FireAllClients, FireClient, FireServer | 4 |
| UserInputService | API | services/runtime.rs | Açık | Aday CreateVirtualInput, GamepadSupports, GetConnectedGamepads | 2 |
| ValueBase | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Vector3Value | API | scripting.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| VectorForce | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| VehicleSeat | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| VelocityMotor | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| VideoFrame | API | gui/objects.rs | Açık | Aday Pause | 2 |
| ViewportFrame | API | gui/objects.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| VoiceChatService | API | services/social.rs | Açık | Aday GetChatGroupsAsync, IsVoiceEnabledForUserIdAsync | 2 |
| WedgePart | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Weld | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| WeldConstraint | API | joints.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Workspace | API | services/world.rs | Açık | Aday ApplyRecommendedStreamingSettings, BreakJoints, GetPhysicsThrottling | 2 |
| WorldModel | API | parts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| WorldRoot | API | parts.rs | Açık | Aday FindPartOnRay, FindPartOnRayWithIgnoreList, FindPartOnRayWithWhitelist | 2 |
| WrapLayer | API | other.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| WrapTarget | API | other.rs | Açık | Aday CreateTextureInCageSpaceAsync, CreateTextureInTargetSpaceAsync | 2 |
