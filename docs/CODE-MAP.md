# Kod haritası

Yollar `crates/sentez-<crate>/src/` yerine `<crate>/` diye kısaltılır (`tests/` yolları `<crate>/tests/`).

## Konular

| Konu | Yer |
|---|---|
| Sınıf/enum tanımları | `reflection/classes/` (grup başına dosya; `gui/`, `services/` konuya göre) |
| Veri modeli, geçmiş, yer açma | `dom/datamodel/`, `dom/history.rs`, `dom/starters.rs` |
| 2D GUI yerleşimi | `dom/gui/` (`screen_gui`, `gui_object`, `canvas_group`, `scrolling_frame`, `ui_corner`, `ui_padding`, `layouts/`, `publish`, `drag`; ortak `properties`, `rect`) |
| 2D GUI çizimi | `render/gui/` (`text_label`, `image_label`, `scrolling_frame`; ortak `gui_object`, `clip`) |
| Luau sınıf üyeleri | `luau/api/` (sınıf adlı dosya; ortak `arguments.rs`) |
| Oyuncu, karakter, girdi | `luau/gameplay/` (`players/`, `humanoid`, `motion`, `tool`, `backpack`, `starter_player`, `base_script`, `user_input_service/`; ortak `instance_calls.rs`) |
| Script çalıştırma, zamanlayıcı, sinyaller | `luau/runtime/`, `luau/scheduler.rs`, `luau/signals.rs` |
| Veri türleri | `luau/datatypes/`, `types/` |
| Fizik | `physics/` (`world/`, `joints.rs`, `queries.rs`, `groups.rs`) |
| 3D çizim | `render/gpu/`, `render/depth/` (CPU referansı), `render/scene.rs` |
| Animasyon | `anim/` (`animator.rs`, `track.rs`), `luau/api/animation/` |
| Kayıt/açma, paketleme | `project/place/`, `project/pack.rs`, `runtime/tests/pack.rs` |
| İçe aktarma | `import/` |
| Oynatıcı, CLI | `player/`, `cli/` |
| Yön küpü | `studio/viewport/view_cube.rs`, `studio/viewport/view_cube/{installed,mesh,tests}.rs`, `data/config/studio/view_cube.toml` |
| Studio | `studio/` (`panels/`, `viewport/`, `gizmo/`, `script_editor/`, `dock/`, `session/`, `ui/`, `chrome/`) |
| Ayarlar | `data/config/studio/`, `data/config/engine/`, `data/config/player/`; tema `data/theme/` |

## Testler

Birim testleri kodun adını taşır (`dom/gui/tests.rs`, `studio/script_editor/analysis/tests.rs`, `studio/session/tests/*.rs`).
Entegrasyon paketleri: `luau/tests/runtime/`, `runtime/tests/character/`, `render/tests/gpu_render/` (konu başına dosya).

## Sınıflar

Durum, koddan mekanik olarak çıkarılır; davranışın Roblox ile eşliğini kanıtlamaz:

- **çalışıyor**: tanım dışında kod var, bir testte adı geçiyor ve kayıtlı yansıtılmış işlevleri eksiksiz (varsa).
- **kısmi**: kod var ama test yok ya da `sentez-cli parity` eksik işlev sayıyor (Luau tarafında yazılanları saymaz).
- **yalnız tanım**: yansıma tanımı dışında başvuru yok (soyut tabandan miras alınan davranış ayrıca gösterilmez).

Toplam 299: yalnız tanım 217, çalışıyor 44, kısmi 38. “Kendi kodu yok” satırlarında sınıfa özgü davranış yoktur; sınıf adlı dosya bilerek açılmadı. Paylaşılan dosyada görünen diğer sınıflar da böyledir (ör. `Frame`, `Part`).

| Sınıf | Durum | Tanım | Kod | Kanıt |
|---|---|---|---|---|
| Accessory | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| Accoutrement | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| Actor | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| AdGui | yalnız tanım | `gui/containers.rs` | — | tanım dışında başvuru yok |
| AlignOrientation | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| AlignPosition | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| AngularVelocity | yalnız tanım | `joints.rs` | — | tanım dışında kod yok; eski kayıt `HingeConstraint.AngularVelocity` özelliğiyle karışmıştı |
| Animation | çalışıyor | `characters.rs` | `luau/api/animation.rs`, `luau/api/animation/animator.rs` | test: `luau/tests/animation.rs` |
| AnimationClip | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| AnimationConstraint | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| AnimationController | yalnız tanım | `characters.rs` | — | test: `luau/tests/animation.rs` |
| AnimationTrack | kısmi | `characters.rs` | `luau/api/animation/animation_track.rs`, `luau/api/animation.rs`, `luau/api/animation/animator.rs` | API 6/12; test yok; kod: `luau/api/animation/animation_track.rs` |
| Animator | kısmi | `characters.rs` | `luau/api/animation/animator.rs`, `luau/api/animation.rs`, `dom/block_character.rs` | API 2/6; test: `luau/tests/animation.rs` |
| ArcHandles | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| AssetService | yalnız tanım | `services/assets.rs` | — | tanım dışında başvuru yok |
| AssetSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Atmosphere | yalnız tanım | `effects.rs` | — | test: `project/templates.rs` |
| Attachment | çalışıyor | `joints.rs` | `physics/attachment.rs` (kısıt çerçevesi); oluşturma `studio/actions/model.rs` | test: `physics/tests/constraints.rs` |
| Backpack | kısmi | `other.rs` | `luau/gameplay/backpack.rs`, `luau/gameplay/players/starter_refill.rs` | test yok; kod: `luau/gameplay/players/player.rs` |
| BackpackItem | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| BadgeService | yalnız tanım | `services/social.rs` | — | tanım dışında başvuru yok |
| BallSocketConstraint | çalışıyor | `joints.rs` | `physics/joints/ball_socket_constraint.rs` | test: `physics/tests/constraints.rs` |
| BasePart | kısmi | `parts.rs` | `luau/api/base_part.rs`, `luau/api/model.rs`, `luau/api/pv_instance.rs` | API 18/24; test: `luau/tests/runtime/language.rs` |
| BasePlayerGui | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| BaseRemoteEvent | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| BaseScript | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| BaseWrap | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| Beam | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| BevelMesh | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| BillboardGui | yalnız tanım | `gui/containers.rs` | — | tanım dışında başvuru yok |
| BinaryStringValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| BindableEvent | çalışıyor | `scripting.rs` | `luau/api/bindable_event.rs` | API 1/1; test: `luau/tests/runtime/language.rs` |
| BindableFunction | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| BlockMesh | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| BloomEffect | yalnız tanım | `effects.rs` | — | test: `studio/parenting.rs` |
| BlurEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| BodyAngularVelocity | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| BodyColors | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| BodyForce | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| BodyGyro | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| BodyMover | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| BodyPosition | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| BodyVelocity | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| Bone | çalışıyor | `joints.rs` | `render/bone.rs` (dünya çerçevesi) | test: `dom/character.rs` |
| BoolValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| BoxHandleAdornment | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| BrickColorValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| CFrameValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| Camera | kısmi | `parts.rs` | `luau/api/camera.rs`, `dom/virtual_props.rs`, `studio/actions/model.rs` | API 4/10; test: `dom/virtual_props.rs` |
| CanvasGroup | çalışıyor | `gui/objects.rs` | `dom/gui/canvas_group.rs` | test: `dom/tests/gui_layouts.rs` |
| ChangeHistoryService | yalnız tanım | `services/studio.rs` | — | tanım dışında başvuru yok |
| ChannelSelectorSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| CharacterAppearance | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| CharacterMesh | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| Chat | yalnız tanım | `services/social.rs` | — | tanım dışında başvuru yok |
| ChorusSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| ClickDetector | kısmi | `other.rs` | `luau/gameplay/user_input_service/click_detector.rs` | test yok; kod: `luau/gameplay/user_input_service/click_detector.rs` |
| Clothing | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| Clouds | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| CollectionService | kısmi | `services/world.rs` | `luau/api/collection_service.rs` | API 4/10; test yok; kod: `luau/api/collection_service.rs` |
| Color3Value | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| ColorCorrectionEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| ColorGradingEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| CompressorSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Configuration | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| Constraint | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| ContentProvider | yalnız tanım | `services/assets.rs` | — | tanım dışında başvuru yok |
| ContextActionService | kısmi | `services/runtime.rs` | `luau/gameplay/user_input_service/context_action_service.rs`, `luau/gameplay/user_input_service.rs` | test yok; kod: `luau/gameplay/user_input_service/context_action_service.rs` |
| CornerWedgePart | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| CustomSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| CylinderMesh | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| CylindricalConstraint | kısmi | `joints.rs` | `physics/joints/cylindrical_constraint.rs` | test: `physics/tests/constraints.rs` |
| DataModel | kısmi | `services/containers.rs` | `luau/api/data_model.rs`, `dom/datamodel/mod.rs` | API 1/6; test yok; kod: `luau/api/data_model.rs` |
| DataModelMesh | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| DataStoreService | yalnız tanım | `services/runtime.rs` | — | tanım dışında başvuru yok |
| Debris | kısmi | `services/world.rs` | `luau/luau/debris.luau` (`AddItem`) | API 1/1; test yok; kod: `luau/gameplay/players/player.rs` |
| Decal | çalışıyor | `effects.rs` | `render/decal.rs` | test: `project/templates.rs` |
| DepthOfFieldEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Dialog | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| DialogChoice | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| DistortionSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| DockWidgetPluginGui | yalnız tanım | `gui/containers.rs` | — | tanım dışında başvuru yok |
| DoubleConstrainedValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| DragDetector | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| DynamicRotate | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| EchoSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| EqualizerSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Explosion | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| FaceControls | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| FaceInstance | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| File | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| FileMesh | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| Fire | yalnız tanım | `effects.rs` | — | tanım dışında kod yok; eski kayıt `BindableEvent:Fire` ile karışmıştı |
| FlangeSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Folder | çalışıyor | `scripting.rs` | kendi kodu yok: yalnız gruplama ve ağaç süzgeçlerinde sınıf denetimi | test: `dom/datamodel/tests.rs` |
| ForceField | çalışıyor | `effects.rs` | `luau/gameplay/players/force_field.rs`, `luau/gameplay/humanoid.rs` | test: `render/tests/gpu_render/lighting.rs` |
| FormFactorPart | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| Frame | çalışıyor | `gui/objects.rs` | `studio/tree_ops/insert.rs`, `studio/tree_ops/structure.rs` | test: `dom/gui/tests.rs` |
| Geometry | yalnız tanım | `services/world.rs` | — | tanım dışında başvuru yok |
| Glue | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| GuiBase | yalnız tanım | `gui/base.rs` | — | tanım dışında başvuru yok |
| GuiBase2d | yalnız tanım | `gui/base.rs` | — | tanım dışında başvuru yok |
| GuiBase3d | yalnız tanım | `gui/base.rs` | — | tanım dışında başvuru yok |
| GuiButton | kısmi | `gui/objects.rs` | `runtime/play/input/gui_button.rs` | test: `runtime/play/input/tests.rs` |
| GuiLabel | yalnız tanım | `gui/objects.rs` | — | tanım dışında başvuru yok |
| GuiObject | kısmi | `gui/objects.rs` | `dom/gui/gui_object.rs`, `dom/gui/layouts/mod.rs`, `dom/gui/mod.rs` | test yok; kod: `dom/gui/gui_object.rs` |
| GuiService | yalnız tanım | `services/runtime.rs` | — | tanım dışında başvuru yok |
| HandleAdornment | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| Handles | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| HandlesBase | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| Hat | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| Highlight | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| HingeConstraint | çalışıyor | `joints.rs` | `physics/joints/hinge_constraint.rs` | test: `physics/tests/constraints.rs` |
| HopperBin | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| HttpService | kısmi | `services/runtime.rs` | `luau/api/http_service.rs` | API 10/12; test: `luau/tests/runtime/physics.rs` |
| Humanoid | çalışıyor | `characters.rs` | `luau/gameplay/humanoid.rs`, `luau/api/animation.rs`, `luau/api/animation/animator.rs` | test: `luau/tests/animation.rs` |
| HumanoidDescription | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| ImageButton | kısmi | `gui/objects.rs` | kendi kodu yok: çizim `render/gui/image_label.rs`, tıklama `GuiButton` | test yok |
| ImageLabel | kısmi | `gui/objects.rs` | `render/gui/image_label.rs`, `render/gui/mod.rs`, `studio/tree_ops/insert.rs` | test yok; kod: `render/gui/image_label.rs` |
| InputActionLabel | yalnız tanım | `gui/objects.rs` | — | tanım dışında başvuru yok |
| InsertService | yalnız tanım | `services/assets.rs` | — | tanım dışında başvuru yok |
| Instance | kısmi | `core.rs` | `luau/api/instance.rs` | API 28/31; test: `luau/tests/runtime/language.rs` |
| InstanceAdornment | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| IntConstrainedValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| IntValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| IntersectOperation | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| JointInstance | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| Keyframe | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| KeyframeSequence | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| LayerCollector | kısmi | `gui/containers.rs` | kendi kodu yok: `ResetOnSpawn` yalnız `PlayerGui` yenilemesinde okunur (`players/player_gui.rs`); `gui/properties.rs` yalnız sınıf denetimi | test yok |
| Light | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Lighting | çalışıyor | `services/world.rs` | `render/lighting.rs` | test: `dom/services.rs` |
| LineForce | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| LinearVelocity | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| LocalScript | çalışıyor | `scripting.rs` | kendi kodu yok: `Script` ile aynı başlatma yolu (`gameplay/base_script.rs`) | test: `runtime/tests/animate.rs` |
| LocalizationService | yalnız tanım | `services/social.rs` | — | tanım dışında başvuru yok |
| LocalizationTable | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| LuaSourceContainer | kısmi | `scripting.rs` | kendi kodu yok: soyut taban; Studio yalnız sınıf denetimi yapar | test yok |
| ManualSurfaceJointInstance | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| ManualWeld | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| MarketplaceService | yalnız tanım | `services/assets.rs` | — | tanım dışında başvuru yok |
| MaterialService | yalnız tanım | `services/assets.rs` | — | tanım dışında başvuru yok |
| MaterialVariant | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| MeshPart | çalışıyor | `parts.rs` | `dom/mesh_part.rs`, `render/mesh_part.rs` | test: `luau/tests/animation.rs` |
| MessagingService | yalnız tanım | `services/social.rs` | — | tanım dışında başvuru yok |
| Model | kısmi | `parts.rs` | `luau/api/model.rs`, `luau/api/animation.rs`, `luau/api/pv_instance.rs` | API 4/9; test: `dom/datamodel/tests.rs` |
| ModuleScript | çalışıyor | `scripting.rs` | `luau/runtime/module_script.rs` | test: `luau/tests/runtime/language.rs` |
| Motor | kısmi | `joints.rs` | kendi kodu yok: `Weld` kısıtı (`physics.toml` eşlemesi); `joints.rs` içindeki "Motor" `ActuatorType` öğesidir, sınıf değil | test yok |
| Motor6D | çalışıyor | `joints.rs` | kendi kodu yok: `JointInstance` yolu (`luau/joints.rs`, `physics/joints/weld.rs`); blok karakter yalnız örnek oluşturur | test: `studio/panels/properties/reflected_tests.rs` |
| Mouse | kısmi | `other.rs` | `luau/gameplay/user_input_service/mouse.rs` | test yok; kod: `luau/gameplay/user_input_service/mouse.rs` |
| NegateOperation | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| NoCollisionConstraint | çalışıyor | `joints.rs` | `physics/no_collision_constraint.rs` | test: `physics/tests/query_sync.rs` |
| NumberPose | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| NumberValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| Object | yalnız tanım | `core.rs` | — | tanım dışında başvuru yok |
| ObjectValue | yalnız tanım | `scripting.rs` | — | test: `studio/tree_ops/tests.rs` |
| PVAdornment | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| PVInstance | kısmi | `parts.rs` | `luau/api/pv_instance.rs` | API 2/2; test yok; kod: `luau/api/pv_instance.rs` |
| PackageLink | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| Pants | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| Part | çalışıyor | `parts.rs` | `dom/block_character.rs`, `dom/character.rs`, `studio/bench/profile.rs` | test: `dom/datamodel/tests.rs` |
| PartAdornment | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| PartOperation | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| ParticleEmitter | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Path | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| PathfindingService | yalnız tanım | `services/world.rs` | — | tanım dışında başvuru yok |
| PhysicsService | çalışıyor | `services/world.rs` | `luau/api/physics_service.rs` | API 8/8; test: `luau/tests/runtime/physics.rs` |
| PitchShiftSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| PlaneConstraint | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| Platform | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| Player | çalışıyor | `other.rs` | `luau/gameplay/players/player.rs`, `luau/gameplay/players.rs`, `luau/gameplay/tool.rs` | test: `studio/panels/properties/reflected_tests.rs` |
| PlayerGui | kısmi | `other.rs` | `luau/gameplay/players/player_gui.rs`, `luau/gameplay/players.rs`, `luau/gameplay/players/player.rs` | test yok; kod: `luau/gameplay/players/player_gui.rs` |
| PlayerMouse | kısmi | `other.rs` | kendi kodu yok: `Mouse` üyelerini kullanır (`user_input_service/mouse.rs`); yalnız örnek oluşturulur | test yok |
| PlayerScripts | çalışıyor | `other.rs` | `luau/gameplay/players/player_scripts.rs` | test: `luau/tests/runtime/player.rs` |
| Players | çalışıyor | `services/containers.rs` | `luau/gameplay/players.rs`, `luau/gameplay/players/player.rs`, `luau/gameplay/tool.rs` | test: `physics/groups.rs` |
| Plugin | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| PluginGui | yalnız tanım | `gui/containers.rs` | — | tanım dışında başvuru yok |
| PointLight | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Pose | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| PoseBase | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| PostEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| PrismaticConstraint | kısmi | `joints.rs` | `physics/joints/prismatic_constraint.rs` | test: `physics/tests/constraints.rs` |
| ProceduralModel | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| ProximityPrompt | kısmi | `other.rs` | `luau/gameplay/user_input_service/proximity_prompt.rs` | test yok; kod: `luau/gameplay/user_input_service/proximity_prompt.rs` |
| ProximityPromptService | yalnız tanım | `services/world.rs` | — | tanım dışında başvuru yok |
| QWidgetPluginGui | yalnız tanım | `gui/containers.rs` | — | tanım dışında başvuru yok |
| RayValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| RelativeGui | yalnız tanım | `gui/containers.rs` | — | tanım dışında başvuru yok |
| RemoteEvent | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| RemoteFunction | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| RenderSettings | yalnız tanım | `services/studio.rs` | — | tanım dışında başvuru yok |
| ReplicatedFirst | yalnız tanım | `services/containers.rs` | — | tanım dışında başvuru yok |
| ReplicatedStorage | yalnız tanım | `services/containers.rs` | — | test: `luau/tests/runtime/language.rs` |
| ReverbSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| RigidConstraint | çalışıyor | `joints.rs` | `luau/joints/rigid_constraint.rs` | test: `runtime/tests/grip.rs` |
| RodConstraint | kısmi | `joints.rs` | `physics/joints/rod_constraint.rs` | test: `physics/tests/constraints.rs` |
| RopeConstraint | çalışıyor | `joints.rs` | `physics/joints/rope_constraint.rs`, `studio/actions/model.rs` | test: `physics/tests/constraints.rs` |
| Rotate | yalnız tanım | `joints.rs` | — | tanım dışında kod yok; eski kayıt araç adıyla karışmıştı |
| RunService | kısmi | `services/runtime.rs` | `luau/api/run_service.rs`, `luau/api/run_service/render_step.rs`, `luau/gameplay/motion.rs` | API 11/20; test: `luau/tests/budget.rs` |
| ScreenGui | çalışıyor | `gui/containers.rs` | `dom/gui/screen_gui.rs`, `studio/tree_ops/insert.rs` | test: `dom/gui/tests.rs` |
| Script | çalışıyor | `scripting.rs` | `luau/gameplay/base_script.rs`, `studio/snapshot/setup.rs` | test: `luau/tests/diagnostics.rs` |
| ScrollingFrame | çalışıyor | `gui/objects.rs` | `render/gui/scrolling_frame.rs`, `dom/gui/scrolling_frame.rs`, `dom/gui/mod.rs` | test: `dom/gui/tests.rs` |
| Seat | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| Selection | yalnız tanım | `services/studio.rs` | — | tanım dışında kod yok; eski kayıt çizim/ayar adıyla karışmıştı |
| SelectionBox | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| SelectionSphere | yalnız tanım | `gui/adornments.rs` | — | tanım dışında başvuru yok |
| ServerScriptService | yalnız tanım | `services/containers.rs` | — | test: `luau/tests/diagnostics.rs` |
| ServerStorage | yalnız tanım | `services/containers.rs` | — | tanım dışında başvuru yok |
| ServiceProvider | kısmi | `services/containers.rs` | `luau/api/service_provider.rs` | API 2/2; test yok; kod: `luau/api/service_provider.rs` |
| Shirt | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| ShirtGraphic | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| SkateboardPlatform | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| Skin | yalnız tanım | `characters.rs` | — | tanım dışında başvuru yok |
| Sky | yalnız tanım | `effects.rs` | — | test: `project/templates.rs` |
| SlidingBallConstraint | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| Smoke | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Snap | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| Sound | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| SoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| SoundGroup | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| SoundService | yalnız tanım | `services/world.rs` | — | tanım dışında başvuru yok |
| Sparkles | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| SpawnLocation | çalışıyor | `parts.rs` | `luau/gameplay/players/spawn_location.rs` | test: `project/templates.rs` |
| SpecialMesh | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| SpotLight | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| SpringConstraint | kısmi | `joints.rs` | `physics/joints/spring_constraint.rs` | test: `physics/tests/constraints.rs` |
| StarterCharacterScripts | çalışıyor | `other.rs` | kendi kodu yok: ortak kopyalama ile karaktere aktarılır (`players/player.rs`) | test: `studio/panels/properties/reflected_tests.rs` |
| StarterGui | çalışıyor | `services/containers.rs` | kendi kodu yok: `PlayerGui` yenilemesinin kaynağı (`players/starter_refill.rs`); ekran toplama `ScreenGui` kodunda | test: `dom/gui/tests.rs` |
| StarterPack | kısmi | `services/containers.rs` | kendi kodu yok: `Backpack` yenilemesinin kaynağı (`players/starter_refill.rs`) | test yok |
| StarterPlayer | çalışıyor | `services/containers.rs` | `luau/gameplay/starter_player.rs`, `luau/gameplay/motion.rs`, `luau/gameplay/players/player.rs` | test: `dom/datamodel/tests.rs` |
| StarterPlayerScripts | çalışıyor | `other.rs` | kendi kodu yok: ortak kopyalama ile `PlayerScripts`e aktarılır (`players/player_scripts.rs`) | test: `studio/panels/properties/reflected_tests.rs` |
| Stats | yalnız tanım | `services/studio.rs` | — | tanım dışında başvuru yok |
| StringValue | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| Studio | yalnız tanım | `services/studio.rs` | — | tanım dışında kod yok; eski kayıt `LogContext.Studio` ile karışmıştı |
| SunRaysEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| SurfaceAppearance | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| SurfaceGui | yalnız tanım | `gui/containers.rs` | — | tanım dışında başvuru yok |
| SurfaceGuiBase | yalnız tanım | `gui/containers.rs` | — | tanım dışında başvuru yok |
| SurfaceLight | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| Team | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| Teams | yalnız tanım | `services/social.rs` | — | tanım dışında başvuru yok |
| TeleportService | yalnız tanım | `services/social.rs` | — | tanım dışında başvuru yok |
| Terrain | çalışıyor | `parts.rs` | kendi kodu yok: yalnız parça süzgeçlerinde dışlama/dahil etme; voxel işlevi yok | test: `dom/virtual_props.rs` |
| TerrainDetail | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| TestService | yalnız tanım | `services/studio.rs` | — | tanım dışında başvuru yok |
| TextBox | kısmi | `gui/objects.rs` | kendi kodu yok: metin çizimi `render/gui/text_label.rs`; yazı girişi uygulanmadı | test yok |
| TextButton | çalışıyor | `gui/objects.rs` | kendi kodu yok: metin çizimi `render/gui/text_label.rs`, tıklama `GuiButton` | test: `runtime/play/input/tests.rs` |
| TextChannelWindow | yalnız tanım | `gui/objects.rs` | — | tanım dışında başvuru yok |
| TextChatService | yalnız tanım | `services/social.rs` | — | tanım dışında başvuru yok |
| TextLabel | kısmi | `gui/objects.rs` | `render/gui/text_label.rs`, `render/gui/mod.rs`, `studio/tree_ops/insert.rs` | test yok; kod: `render/gui/text_label.rs` |
| Texture | çalışıyor | `effects.rs` | `render/decal.rs` (üst sınıf `Decal`) | test: `project/templates.rs` |
| Tool | kısmi | `parts.rs` | `luau/gameplay/tool.rs`, `luau/joints/tool.rs` | test yok; kod: `luau/gameplay/tool.rs` |
| Torque | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| TorsionSpringConstraint | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| Trail | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| TremoloSoundEffect | yalnız tanım | `effects.rs` | — | tanım dışında başvuru yok |
| TriangleMeshPart | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| TrussPart | yalnız tanım | `parts.rs` | — | test: `studio/panels/explorer/insert_popup.rs` |
| TweenService | yalnız tanım | `services/runtime.rs` | — | tanım dışında başvuru yok |
| UIAspectRatioConstraint | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIBase | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIComponent | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIConstraint | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UICorner | çalışıyor | `gui/components.rs` | `dom/gui/ui_corner.rs`, `dom/datamodel/properties.rs` | test: `dom/gui/tests.rs` |
| UIDragDetector | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIFlexItem | çalışıyor | `gui/components.rs` | `dom/gui/layouts/ui_flex_item.rs` | test: `dom/tests/gui_layouts.rs` |
| UIGradient | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIGridLayout | çalışıyor | `gui/components.rs` | `dom/gui/layouts/ui_grid_layout.rs`, `dom/gui/mod.rs`, `dom/gui/publish.rs` | test: `dom/tests/gui_layouts.rs` |
| UIGridStyleLayout | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UILayout | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIListLayout | çalışıyor | `gui/components.rs` | `dom/gui/layouts/ui_list_layout.rs`, `dom/gui/mod.rs`, `dom/gui/publish.rs` | test: `dom/gui/tests.rs` |
| UIPadding | kısmi | `gui/components.rs` | `dom/gui/ui_padding.rs` | test yok; kod: `dom/gui/ui_padding.rs` |
| UIPageLayout | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIScale | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIShadow | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UISizeConstraint | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UIStroke | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UITableLayout | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UITextSizeConstraint | yalnız tanım | `gui/components.rs` | — | tanım dışında başvuru yok |
| UnionOperation | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| UniversalConstraint | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| UnreliableRemoteEvent | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| UserInputService | çalışıyor | `services/runtime.rs` | `luau/gameplay/user_input_service.rs` | test: `runtime/play/input/tests.rs` |
| ValueBase | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| Vector3Value | yalnız tanım | `scripting.rs` | — | tanım dışında başvuru yok |
| VectorForce | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| VehicleSeat | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| VelocityMotor | yalnız tanım | `joints.rs` | — | tanım dışında başvuru yok |
| VideoFrame | yalnız tanım | `gui/objects.rs` | — | tanım dışında başvuru yok |
| ViewportFrame | yalnız tanım | `gui/objects.rs` | — | tanım dışında başvuru yok |
| VoiceChatService | yalnız tanım | `services/social.rs` | — | tanım dışında başvuru yok |
| WedgePart | çalışıyor | `parts.rs` | `render/wedge_part.rs`, `physics/wedge_part.rs` | test: `studio/panels/explorer/insert_popup.rs` |
| Weld | çalışıyor | `joints.rs` | `physics/joints/weld.rs`, `luau/joints.rs` | test: `physics/tests/query_sync.rs` |
| WeldConstraint | çalışıyor | `joints.rs` | `physics/joints/weld_constraint.rs`, `studio/actions/model.rs` | test: `physics/tests/constraints.rs` |
| Workspace | kısmi | `services/world.rs` | `luau/api/workspace.rs`, `luau/api/base_part.rs`, `dom/virtual_props.rs` | API 5/12; test: `dom/datamodel/tests.rs` |
| WorldModel | yalnız tanım | `parts.rs` | — | tanım dışında başvuru yok |
| WorldRoot | kısmi | `parts.rs` | `luau/api/world_root.rs`, `luau/api/physics_service.rs` | API 18/20; test yok; kod: `luau/api/world_root.rs` |
| WrapLayer | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
| WrapTarget | yalnız tanım | `other.rs` | — | tanım dışında başvuru yok |
