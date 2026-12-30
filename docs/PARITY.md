# Sentez karşılaştırma listesi

Güncel [Rustudio karşılaştırması](comparison/README.md) 120 tanımı, 19 servisi ve sınıf simgelerini kapsıyor. Aşağıdaki liste önceki sürümün tarihsel kontrol notlarını koruyor.

Kaynak [rustudio 1c0e264](https://github.com/rustudio-org/rustudio/tree/1c0e264). Kısmi satırlarda yalnız belirtilen bölüm incelendi. Gerçek pencere denenmedi.

## Paneller ve araçlar

Sentez yolları `crates/sentez-studio/src/` altındadır. İlk açık iş yön küpünün gömülü içerikle Windows kontrolüdür.

| Alan | Referans | Sentez | Durum | Fark veya açık kontrol | Öncelik |
|---|---|---|---|---|---|
| GUI düzenleme | src/gui_gizmo.rs 459–759, 1436–1485, 1698–2348, 2565–2818 | viewport/gui_edit.rs ve viewport/gui_edit/ | Kısmi | [Kalan işler ve Windows kontrolü](#gui-düzenleme). Gerçek pencerede denenmedi. | 1 |
| Viewport | src/viewport.rs 6459–6698, 7046–7130 | viewport/view_cube.rs, viewport/view_cube/embedded.rs | Kısmi | Yüz ve ok hedefleri, hover, gizleme ve yedek çizim pencere kontrolü bekliyor. Kenar ve köşelerde bağımsız çapraz hedef yok. | 1 |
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

119 doğrudan sınıf tanımı. Referans sütunundaki **API**, `crates/rustudio-core/src/api.rs` içindeki sınıf ve üye çözümlemesidir (80, 153, 319–375). **VM**, `crates/rustudio-engine/src/runtime.rs` dosyasıdır. Sentez yolları `crates/sentez-reflection/src/classes/` altındadır. Davranış dosyaları için **Luau** kökü `crates/sentez-luau/src/api/` dizinidir.

Açık satırlarda varsayılanlar, olaylar ve metotlar henüz doğrulanmadı. Adaylar, tanımda olup Luau katmanında aynı adla bulunmayan ilk üç metottur. Bunlar uygulama eksikliğinin kanıtı değildir. Yeni ses, ışık, efekt veya ağ sistemi isteyen işler kapsam dışında. Kaldırılan sınıflar önceki Git sürümünde bulunabilir.

| Sınıf | Referans | Sentez | Durum | Fark veya açık kontrol | Öncelik |
|---|---|---|---|---|---|
| Animation | API | characters/animation.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AnimationController | API | characters/animation_controller.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| AnimationTrack | API | characters/animation_track.rs | Açık | Aday GetParameter, GetParameterDefaults, GetTargetInstance | 2 |
| Animator | API | characters/animator.rs | Açık | Aday ApplyJointVelocities, GetTrackByAnimationId, RegisterEvaluationParallelCallback | 2 |
| Atmosphere | API | effects/atmosphere.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Attachment | API | joints/attachment.rs | Açık | Aday GetAxis, GetConstraints, GetSecondaryAxis | 2 |
| Backpack | API | players/backpack.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BackpackItem | API | parts/backpack_item.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BallSocketConstraint | API | joints/ball_socket_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BasePart | API | parts/base_part.rs | Açık | Aday AngularAccelerationToTorque, BindToCollisionSummaries, BreakJoints | 2 |
| BasePlayerGui | API | players/base_player_gui.rs | Açık | Aday GetGuiObjectsAtPosition | 2 |
| BaseScript | API | scripting/base_script.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| BindableEvent | API | scripting/bindable_event.rs | Açık | Aday Fire | 2 |
| BloomEffect | API | effects/bloom_effect.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Bone | API | joints/bone.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Camera | API | parts/camera.rs | Açık | Aday GetLargestCutoffDistance, GetPanSpeed, GetPartsObscuringTarget | 2 |
| CanvasGroup | API | gui/canvas_group.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ClickDetector | API | interaction/click_detector.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| CollectionService | API | services/collection_service.rs | Kısmi | CreateCollection ve GetCollections mevcut. Zincirleme ve iç içe seçiciler eksik. | 2 |
| Constraint | API | joints/constraint.rs | Açık | Aday GetDebugAppliedForce, GetDebugAppliedTorque | 2 |
| ContextActionService | API | services/context_action_service.rs | Açık | Aday BindActionToInputTypes, BindActivate, GetAllBoundActionInfo | 2 |
| CylindricalConstraint | API | joints/cylindrical_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| DataModel | API | services/data_model.rs | Açık | Aday SetPlaceId, SetUniverseId, GetObjects | 2 |
| Debris | API | services/debris.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Decal | API | effects/decal.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| DepthOfFieldEffect | API | effects/depth_of_field_effect.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| FaceInstance | API | effects/face_instance.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Folder | API | scripting/folder.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ForceField | API | effects/force_field.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| FormFactorPart | API | parts/form_factor_part.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Frame | API | gui/frame.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiBase | API | gui/gui_base.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiBase2d | API | gui/gui_base_2d.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiButton | API | gui/gui_button.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiLabel | API | gui/gui_label.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| GuiObject | API | gui/gui_object.rs | Açık | Aday TweenPosition, TweenSize, TweenSizeAndPosition | 2 |
| HingeConstraint | API | joints/hinge_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| HttpService | API | services/http_service.rs | Açık | Aday CreateWebStreamClient, GetSecret | 2 |
| Humanoid | API | characters/humanoid.rs | Açık | Aday AddAccessory, AddCustomStatus, AddStatus | 2 |
| ImageButton | API | gui/image_button.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ImageLabel | API | gui/image_label.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Instance | API | base/instance.rs | Açık | GetStyled ve GetStyledPropertyChangedSignal eksik. QueryDescendants kısmi. | 2 |
| JointInstance | API | joints/joint_instance.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| LayerCollector | API | gui/layer_collector.rs | Açık | Aday GetGuiObjectsAtPosition, GetLayoutNodeTree | 2 |
| Lighting | API | services/lighting.rs | Liste | Aday GetMinutesAfterMidnight, GetMoonDirection, GetMoonPhase | 4 |
| LocalScript | API | scripting/local_script.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| LuaSourceContainer | API | scripting/lua_source_container.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ManualSurfaceJointInstance | API | joints/manual_surface_joint_instance.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ManualWeld | API | joints/manual_weld.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| MeshPart | API | parts/mesh_part.rs | Açık | Aday ApplyMesh, GetSurfaceSlotsAsync | 2 |
| Model | VM 11134–11145, 11298–11361 | parts/model.rs, Luau/model.rs | Kısmi | Ana parça metotları eklendi. Ölçek ve eklem davranışı açık. | 2 |
| ModuleScript | API | scripting/module_script.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Motor | API | joints/motor.rs | Açık | Aday SetDesiredAngle | 2 |
| Motor6D | API | joints/motor6d.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Mouse | API | players/mouse.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| NoCollisionConstraint | API | joints/no_collision_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| NumberValue | API | scripting/number_value.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Object | API | base/object.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ObjectValue | API | scripting/object_value.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Part | API | parts/part.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| PhysicsService | API | services/physics_service.rs | Açık | Aday CollisionGroupContainsPart, CreateCollisionGroup, GetCollisionGroupId | 2 |
| Player | API | players/player.rs | Açık | Aday AddReplicationFocus, ClearCachedAvatarAppearance, ClearCharacterAppearance | 2 |
| PlayerGui | API | players/player_gui.rs | Açık | Aday GetTopbarTransparency, SetTopbarTransparency | 2 |
| PlayerMouse | API | players/player_mouse.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Players | API | services/players.rs | Açık | Aday Chat, GetPlayerByUserId, SetChatStyle | 2 |
| PlayerScripts | API | players/player_scripts.rs | Açık | Aday ClearComputerCameraMovementModes, ClearComputerMovementModes, ClearTouchCameraMovementModes | 2 |
| PostEffect | API | effects/post_effect.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| PrismaticConstraint | API | joints/prismatic_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ProximityPrompt | API | interaction/proximity_prompt.rs | Açık | Aday InputHoldBegin, InputHoldEnd | 2 |
| PVInstance | API | parts/pv_instance.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ReplicatedFirst | API | services/replicated_first.rs | Açık | Aday RemoveDefaultLoadingScreen | 2 |
| ReplicatedStorage | API | services/replicated_storage.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RigidConstraint | API | joints/rigid_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RodConstraint | API | joints/rod_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RopeConstraint | API | joints/rope_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| RunService | VM 12943–12953 | services/run_service.rs, Luau/run_service.rs | Kısmi | IsStudio ve IsRunMode güncellendi. Tek süreçte sunucu ve istemci rolleri ortak. | 2 |
| ScreenGui | API | gui/screen_gui.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Script | API | scripting/script.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ScrollingFrame | API | gui/scrolling_frame.rs | Açık | Aday GetScrollVelocity, ResetScrollVelocity | 2 |
| ServerScriptService | API | services/server_script_service.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ServerStorage | API | services/server_storage.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| ServiceProvider | API | services/service_provider.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Sky | API | effects/sky.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SlidingBallConstraint | API | joints/sliding_ball_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Snap | API | joints/snap.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SoundService | API | services/sound_service.rs | Liste | Aday GetInputDevice, GetListener, GetMixerTime | 4 |
| SpawnLocation | API | parts/spawn_location.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SpringConstraint | API | joints/spring_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StarterCharacterScripts | API | players/starter_character_scripts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StarterGui | API | services/starter_gui.rs | Açık | Aday GetCoreGuiEnabled, SetCore, SetCoreGuiEnabled | 2 |
| StarterPack | API | services/starter_pack.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StarterPlayer | API | services/starter_player.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StarterPlayerScripts | API | players/starter_player_scripts.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| StringValue | API | scripting/string_value.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| SunRaysEffect | API | effects/sun_rays_effect.rs | Liste | Varsayılan ve olay karşılaştırması | 4 |
| Teams | API | services/teams.rs | Uygulandı | GetTeams, RebalanceTeams | 2 |
| Terrain | API | parts/terrain.rs | Açık | Aday AutowedgeCell, AutowedgeCells, CellCenterToWorld | 2 |
| TextBox | API | gui/text_box.rs | Açık | Aday CaptureFocus, IsFocused, ReleaseFocus | 2 |
| TextButton | API | gui/text_button.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| TextLabel | API | gui/text_label.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Texture | API | effects/texture.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Tool | API | parts/tool.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| TriangleMeshPart | API | parts/triangle_mesh_part.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIBase | API | gui/ui_base.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIComponent | API | gui/ui_component.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UICorner | API | gui/ui_corner.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIFlexItem | API | gui/ui_flex_item.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIGridLayout | API | gui/ui_grid_layout.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIGridStyleLayout | API | gui/ui_grid_style_layout.rs | Açık | Aday ApplyLayout, SetCustomSortFunction | 2 |
| UILayout | API | gui/ui_layout.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIListLayout | API | gui/ui_list_layout.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UIPadding | API | gui/ui_padding.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| UserInputService | API | services/user_input_service.rs | Açık | Aday CreateVirtualInput, GamepadSupports, GetConnectedGamepads | 2 |
| ValueBase | API | scripting/value_base.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| WedgePart | API | parts/wedge_part.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Weld | API | joints/weld.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| WeldConstraint | API | joints/weld_constraint.rs | Açık | Varsayılan ve olay karşılaştırması | 2 |
| Workspace | API | services/workspace.rs | Açık | Aday ApplyRecommendedStreamingSettings, BreakJoints, GetPhysicsThrottling | 2 |
| WorldRoot | API | parts/world_root.rs | Açık | Aday FindPartOnRay, FindPartOnRayWithIgnoreList, FindPartOnRayWithWhitelist | 2 |

## GUI düzenleme

Referans `rustudio-org/rustudio@1c0e264`, `src/gui_gizmo.rs`. Sentez tarafında `crates/sentez-studio/src/viewport/gui_edit/` altındaki modüller `data/config/studio/viewport_metrics.toml` değerlerini kullanıyor.

### Kalan işler

1. **Döndürme ve iç içe ölçek** (289–344, 443–482, 534–759, 2192–2295). Önce `sentez-dom/src/gui` içinde nesne ve üst nesne dönüşümlerini hesapla. Aynı dönüşümü `sentez-render/src/gui` çizim ve kırpmasında, tersini `gui_object::hit` ve sürükleme hesabında kullan. Ardından tekli ve grup döndürme tutamacını ekle. 90 derece yakalama, döndürülmüş ebeveyn, UIScale, boyut sınırları ve AnchorPoint telafisini birlikte test et.
2. **Ölçüm** (836–1124, 1964–2036, 2615–2636). `snap.rs` içinde kenar ve merkez yakalaması bulunmadığında eşit aralık ara. Alt mesafe cetvellerini ve sürükleme sırasında sayısal etiketleri çiz. Eşik ve eşit mesafe testleri ekle.
3. **Liste sırası** (1857–1930, 2305–2348). `reorder.rs` şu an ekleme çizgisi gösterip bırakınca yazıyor. Canlı önizleme için başlangıç sırasını sakla, DOM yerleşimine geçici sıralama geçir. Escape, seçim değişimi ve odak kaybında önizlemeyi bırak. Tek undo korunmalı.
4. **Metin ve dokunma** (1369–1435, 1621–1733, 1827–1840, 2400–2411). `inline.rs` egui metin alanını kullanıyor. İmleç konumu, belgeden bağımsız undo ve redo, çok satırlı seçim, dokunmatik hedefler ve cihaz önizleme koordinatları karşılaştırılmalı.

### Windows kontrolü

- StarterGui altında ScreenGui, içine iki Frame ekle. Kenar, köşe, Shift, Ctrl ve ok tuşlarını dene. AnchorPoint sürüklerken çerçevenin yerinde kaldığını, Escape ile iptali kontrol et.
- Explorer üzerinden iki Frame seç. Grubu taşı ve boyutlandır. Her işlemden sonra bir kez geri al. Üst ve alt kenarda araç çubuğunun konumunu ve yedi düğmeyi kontrol et.
- UIListLayout içinde sıra değiştir, UIGridLayout içinde konumun kilitli olduğunu doğrula. TextBox tek tık, TextButton ve TextLabel çift tık, Enter, Escape ve odak değişimini dene.
- Play ve Edit arasında geç. Yön küpüne tıklarken alttaki GUI veya sahne seçiminin değişmediğini kontrol et.
