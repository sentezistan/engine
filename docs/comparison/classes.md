# Sınıflar ve servisler

[Özet](README.md) · [Üye farkları](members.md) · [Sentez kod sahipleri ve test yolları](../CODE-MAP.md)

- **Şema** ortak üye sayısı / yalnız Rustudio’da bulunan üye sayısı. Workspace ayrıca Sentez’e özgü bir özellik içeriyor.
- **VM** Sentez’de kayıtlı işlev / doğrudan bildirilen, betikten çağrılabilir ve eski işaretlenmemiş işlev sayısı. Miras alınanlar hariç. Çizgi sıfır payda demek. Oyun kodu üzerinden sağlanan ek davranışlar bu ölçümün dışında kalabilir.
- **Edinme** [Luau testi](https://github.com/solidsoldi/lele/actions/runs/52586955520/job/162718256389) ile sınanan yolu gösteriyor. Kapalı sınıflarda yalnız Instance.new reddi sınandı.
- **Simge** varsayılan simge adı ve RGB değeridir. İki ad varsa önce Sentez, sonra Rustudio gösterilir. Sınıf bağlantıları tanıma gider. Son sütunda yazan kontrol senaryolarının tamamı iki motorda çalıştırılmadı.

## 19 servis

| Tanım | Üst sınıf | Şema | VM | Edinme | Simge | Gözlem veya açık kontrol |
|---|---|---|---|---|---|---|
| [CollectionService](../../crates/sentez-reflection/src/classes/services/collection_service.rs) | Instance | 15 / [3](members.md#collectionservice) | 4/10 | GetService | tags `#aaafb9` | Etiket ekleme, silme, sorgulama ve listeleme var. Referans GetAllTags ile nesne ekleme ve çıkarma sinyallerini de kaydediyor. Aynı etiket ikinci kez eklenince olay sayısını ölç. |
| [ContextActionService](../../crates/sentez-reflection/src/classes/services/context_action_service.rs) | Instance | 17 / [17](members.md#contextactionservice) | 0/14 | GetService | hand-click `#aaafb9` | VM başına öncelikli eylem listesi var. Referansta BindCoreAction ve ek çekirdek eylem çağrıları var. Çakışan iki bağ ve çağrı içinde iptal sınanmalı. |
| [Debris](../../crates/sentez-reflection/src/classes/services/debris.rs) | Instance | 3 / [1](members.md#debris) | 1/1 | GetService | trash `#aaafb9` | AddItem çağıran betikten bağımsız, varsayılan süre 10 saniye. SetLegacyMaxItems yalnız referansta. Önceden silinmiş nesne ve Stop davranışını karşılaştır. |
| [HttpService](../../crates/sentez-reflection/src/classes/services/http_service.rs) | Instance | 13 / [5](members.md#httpservice) | 10/12 | GetService | world-www `#ffaa3c` | JSON, URL kodlama ve GUID yerel. Üç istek işleyicisi hata döndürüyor. Çevrimdışı sınır korunarak geçersiz veri ve hata metni karşılaştırılmalı. |
| [Lighting](../../crates/sentez-reflection/src/classes/services/lighting.rs) | Instance | 31 / [1](members.md#lighting) | 0/5 | GetService | bulb `#ffd65a` | ClockTime güneş yönüne dönüşüyor, GlobalShadows okunuyor. AmbientOcclusionIntensity yalnız referansta. Gündüz ve gece gölge farkını ölç. |
| [PhysicsService](../../crates/sentez-reflection/src/classes/services/physics_service.rs) | Instance | 15 / [2](members.md#physicsservice) | 8/8 | GetService | atom `#46d2c8` | Çarpışma grupları WorldRoot ile ortak. Referansta ayrıca IkSolve ve LocalIkSolve var. Grup değişince temas ve sorgu sonucunu karşılaştır. |
| [Players](../../crates/sentez-reflection/src/classes/services/players.rs) | Instance | 45 / [17](members.md#players) | 0/19 | GetService | users `#78d28c` | Yerel oyuncu ve yeniden doğuş akışı var. Referansta ek oyuncu ve takım işlevleri var. LocalPlayer zamanı ve CharacterAdded sırası açık. |
| [ReplicatedFirst](../../crates/sentez-reflection/src/classes/services/replicated_first.rs) | Instance | 1 / [6](members.md#replicatedfirst) | 0/1 | GetService | arrow-big-down-lines `#6eaaff` | Varsayılan kök. Referans yükleme arayüzü ve çoğaltma tamamlanma olaylarını da tanımlıyor. İlk ekran ve başlangıç sırası açık. |
| [ReplicatedStorage](../../crates/sentez-reflection/src/classes/services/replicated_storage.rs) | Instance | 0 / 0 | — | GetService | packages `#6eaaff` | Ortak kapsayıcı. Rustudio ağ aktarım listesine dahil ediyor. Yerel ağaç erişimi ağ kopyalamayı sınamıyor. |
| [RunService](../../crates/sentez-reflection/src/classes/services/run_service.rs) | Instance | 32 / [15](members.md#runservice) | 11/20 | GetService | run `#aaafb9` | Çizim bağları ve fizik adım sayacı var. IsTeamTest ve IsResimulating sabit false. Referansta ek odak ve görüntüleme çağrıları var. |
| [ServerScriptService](../../crates/sentez-reflection/src/classes/services/server_script_service.rs) | Instance | 1 / 0 | — | GetService | server-cog `#46c478` | Betik kökü. Referansta çoğaltılan servisler listesi dışında. Sunucu ve istemci görünürlüğünü ayrı sına. |
| [ServerStorage](../../crates/sentez-reflection/src/classes/services/server_storage.rs) | Instance | 0 / 0 | — | GetService | server-2 `#46c478` | Sunucu deposu. İki şemada da doğrudan üye yok. İstemciden erişim ve kopyalama sınırları ayrıca ölçülmeli. |
| [SoundService](../../crates/sentez-reflection/src/classes/services/sound_service.rs) | Instance | 25 / [26](members.md#soundservice) | 0/8 | GetService | volume `#50b4ff` | Varsayılan kök mevcut. Rustudio dinleyici, yayıcı ve efekt işliyor. Sentez’de Sound sınıfı yok. |
| [StarterGui](../../crates/sentez-reflection/src/classes/services/starter_gui.rs) | BasePlayerGui | 13 / [4](members.md#startergui) | 0/4 | GetService | layout-dashboard `#ffc446` | Edit ekranları ile PlayerGui yenilemesinin kaynağı. RegisterGetCore ve RegisterSetCore yalnız referansta. Kalıcı ekranın ikinci doğuşta çoğalmadığını kontrol et. |
| [StarterPack](../../crates/sentez-reflection/src/classes/services/starter_pack.rs) | Instance | 0 / 0 | — | GetService | backpack `#ffc446` | Backpack doğuşta yenileniyor. Kuşanılmış araç ve yinelenen kopyayı kontrol et. |
| [StarterPlayer](../../crates/sentez-reflection/src/classes/services/starter_player.rs) | Instance | 30 / [5](members.md#starterplayer) | — | GetService | user-cog `#ffc446` | Karakter ve oyuncu betiklerini taşıyor. Referansta ek avatar ve katmanlı kıyafet ayarları var. İlk ve sonraki doğuşu ayır. |
| [Teams](../../crates/sentez-reflection/src/classes/services/teams.rs) | Instance | 2 / 0 | 0/1 | GetService | users-group `#f07878` | Sentez servis kökünü kuruyor. Team tanımı eksik. Rustudio RebalanceTeams çağrısını işliyor. |
| [UserInputService](../../crates/sentez-reflection/src/classes/services/user_input_service.rs) | Instance | 72 / [13](members.md#userinputservice) | 0/24 | GetService | keyboard `#aaafb9` | Klavye, fare ve odak VM’de tutuluyor. Referans ek cihaz çağrıları tanımlıyor. Dokunma, odak kaybı ve tüketilen giriş sırası açık. |
| [Workspace](../../crates/sentez-reflection/src/classes/services/workspace.rs) | WorldRoot | 69 / [9](members.md#workspace) | 5/12 | GetService | world `#6eaaff` | Fizik, yerçekimi ve kamera mevcut. Rustudio SignalBehavior için ayrı zamanlama yolları kullanıyor. Akış ayarlarının takma adları da farklı. |

## Servis dışındaki 101 sınıf

| Tanım | Üst sınıf | Şema | VM | Edinme | Simge | Gözlem veya açık kontrol |
|---|---|---|---|---|---|---|
| [Animation](../../crates/sentez-reflection/src/classes/characters/animation.rs) | Instance | 2 / 0 | — | new | movie `#ff9646` | Klip kimliği, eksik klip hatası |
| [AnimationController](../../crates/sentez-reflection/src/classes/characters/animation_controller.rs) | Instance | 3 / 0 | — | new | adjustments-horizontal `#ff9646` | Humanoid olmadan Animator başlatma |
| [AnimationTrack](../../crates/sentez-reflection/src/classes/characters/animation_track.rs) | Instance | 25 / [6](members.md#animationtrack) | 6/12 | kapalı | timeline `#ff9646` | Marker, KeyframeReached, DidLoop ve Stopped sırası |
| [Animator](../../crates/sentez-reflection/src/classes/characters/animator.rs) | Instance | 11 / [9](members.md#animator) | 2/6 | new | player-play `#ff9646` | LoadAnimation, iki izde öncelik ve oynayan iz listesi |
| [Atmosphere](../../crates/sentez-reflection/src/classes/effects/atmosphere.rs) | Instance | 6 / [1](members.md#atmosphere) | — | new | haze `#8cc8ff` | Gün doğumunda yoğunluk ve ufuk. StartDistance eksik |
| [Attachment](../../crates/sentez-reflection/src/classes/joints/attachment.rs) | Instance | 18 / 0 | 0/1 | new | circle-dot `#46d2c8` | Döndürülmüş ebeveynde yerel ve dünya eksenleri |
| [Backpack](../../crates/sentez-reflection/src/classes/players/backpack.rs) | Instance | 0 / 0 | — | new | backpack `#ffc446` | Yeniden doğuşta kuşanılmış araç kopyası |
| [BackpackItem](../../crates/sentez-reflection/src/classes/parts/backpack_item.rs) | Model | 2 / 0 | — | kapalı | box `#c8c8d2` | Araç kalıtımı ve Backpack’e taşınma |
| [BallSocketConstraint](../../crates/sentez-reflection/src/classes/joints/ball_socket_constraint.rs) | Constraint | 8 / [1](members.md#ballsocketconstraint) | — | new | circle-dot `#46d2c8` | Salınım ve burulma sınırları |
| [BasePart](../../crates/sentez-reflection/src/classes/parts/base_part.rs) | PVInstance | 106 / [1](members.md#basepart) | 18/24 | kapalı | cube `#a0b2cc` | Boyut değişiminde çizim, kütle, temas ve raycast |
| [BasePlayerGui](../../crates/sentez-reflection/src/classes/players/base_player_gui.rs) | Instance | 1 / [1](members.md#baseplayergui) | 0/1 | kapalı | point `#aaafb9` | Üst üste gelen GUI hedeflerinin sırası |
| [BaseScript](../../crates/sentez-reflection/src/classes/scripting/base_script.rs) | LuaSourceContainer | 4 / 0 | — | kapalı | file-code `#78cd5a` | Disabled ve çalışma bağlamı değişince başlatma |
| [BindableEvent](../../crates/sentez-reflection/src/classes/scripting/bindable_event.rs) | Instance | 2 / 0 | 1/1 | new | bell `#c8a0ff` | Çoklu argüman, bekleyen bağlantı ve Destroy temizliği |
| [BloomEffect](../../crates/sentez-reflection/src/classes/effects/bloom_effect.rs) | PostEffect | 3 / 0 | — | new | sun-high `#ff78dc` | Parlak pikselin eşik altında ve üstünde saçılması |
| [Bone](../../crates/sentez-reflection/src/classes/joints/bone.rs) | Attachment | 3 / 0 | — | new | bone `#46d2c8` | Animasyonlu üst kemiğin dünya dönüşümü |
| [Camera](../../crates/sentez-reflection/src/classes/parts/camera.rs) | PVInstance | 37 / [2](members.md#camera) | 4/10 | new | camera `#aaafb9` | Kutup geçişinde roll, FOV ve büyük koordinat hassasiyeti |
| [CanvasGroup](../../crates/sentez-reflection/src/classes/gui/canvas_group.rs) | GuiObject | 2 / [1](members.md#canvasgroup) | — | new | stack-2 `#ff6e96` | Saydam iki çocuğun örtüşme rengi ve yuvarlak maske |
| [ClickDetector](../../crates/sentez-reflection/src/classes/interaction/click_detector.rs) | Instance | 8 / 0 | — | new | click `#78c8ff` | Birincil tık ve mesafe var. Sağ tık ve hover açık |
| [Constraint](../../crates/sentez-reflection/src/classes/joints/constraint.rs) | Instance | 8 / 0 | — | kapalı | link `#46d2c8` | Bağlantı ucu silindiğinde Active ve Enabled |
| [CylindricalConstraint](../../crates/sentez-reflection/src/classes/joints/cylindrical_constraint.rs) | SlidingBallConstraint | 17 / 0 | — | new | cylinder `#46d2c8` | Kayma sınırı ile açısal sürücünün birlikte çalışması |
| [DataModel](../../crates/sentez-reflection/src/classes/services/data_model.rs) | ServiceProvider | 36 / [38](members.md#datamodel) | 1/6 | kapalı | server `#6eaaff` | İlk servis ağacı ve kapanış sırası |
| [Decal](../../crates/sentez-reflection/src/classes/effects/decal.rs) | FaceInstance | 26 / [1](members.md#decal) | — | new | photo `#78c8ff` | Yüz yönü, şeffaflık ve aynı yüzün ZIndex sırası |
| [DepthOfFieldEffect](../../crates/sentez-reflection/src/classes/effects/depth_of_field_effect.rs) | PostEffect | 4 / 0 | — | new | focus-2 `#ff78dc` | Odak önünde ve arkasındaki bulanıklık |
| [FaceInstance](../../crates/sentez-reflection/src/classes/effects/face_instance.rs) | Instance | 1 / 0 | — | kapalı | photo `#78c8ff` | Yüz değiştiğinde UV yönü ve eksen işareti |
| [Folder](../../crates/sentez-reflection/src/classes/scripting/folder.rs) | Instance | 2 / 0 | — | new | folder `#e8c464` | İç içe klasörü taşıma ve alt ağaç olay sırası |
| [ForceField](../../crates/sentez-reflection/src/classes/effects/force_field.rs) | Instance | 1 / 0 | — | new | shield `#78c8ff` | Spawn koruması Debris ile sonlanıyor. Görsel kalkan açık |
| [FormFactorPart](../../crates/sentez-reflection/src/classes/parts/form_factor_part.rs) | BasePart | 2 / 0 | — | kapalı | cube `#a0b2cc` | Eski boyut özelliklerinin kaydedilip açılması |
| [Frame](../../crates/sentez-reflection/src/classes/gui/frame.rs) | GuiObject | 1 / 0 | — | new | square `#ff6e96` | Üst boşluk, kırpma ve AnchorPoint ile sürükleme |
| [GuiBase](../../crates/sentez-reflection/src/classes/gui/gui_base.rs) | Instance | 0 / 0 | — | kapalı | point `#aaafb9` | Görsel üst sınıf kalıtımı |
| [GuiBase2d](../../crates/sentez-reflection/src/classes/gui/gui_base_2d.rs) | GuiBase | 12 / [4](members.md#guibase2d) | — | kapalı | point `#aaafb9` | Gizli öğede mutlak ölçüler ve yerelleştirme |
| [GuiButton](../../crates/sentez-reflection/src/classes/gui/gui_button.rs) | GuiObject | 14 / 0 | — | kapalı | click `#ff6e96` | Basılıyken dışarı çıkma ve bırakma, haptik referanslar |
| [GuiLabel](../../crates/sentez-reflection/src/classes/gui/gui_label.rs) | GuiObject | 0 / 0 | — | kapalı | square `#ff6e96` | Etkileşimsiz etiketin alttaki düğmeye etkisi |
| [GuiObject](../../crates/sentez-reflection/src/classes/gui/gui_object.rs) | GuiBase2d | 51 / [4](members.md#guiobject) | — | kapalı | square `#ff6e96` | Döndürülmüş öğede çizim, seçim ve tıklama tutarlılığı |
| [HingeConstraint](../../crates/sentez-reflection/src/classes/joints/hinge_constraint.rs) | Constraint | 15 / 0 | — | new | door `#46d2c8` | Servo, motor ve açı limitlerinde yön |
| [Humanoid](../../crates/sentez-reflection/src/classes/characters/humanoid.rs) | Instance | 99 / [11](members.md#humanoid) | 0/24 | new | user-circle `#ffa06e` | Oyuncu hareketi ve NPC ayrımı, düşme, ölüm ve yeniden doğuş |
| [ImageButton](../../crates/sentez-reflection/src/classes/gui/image_button.rs) | GuiButton | 17 / [2](members.md#imagebutton) | — | new | photo-check `#ff6e96` | Hover, basılı durum ve yükleme gecikmesi |
| [ImageLabel](../../crates/sentez-reflection/src/classes/gui/image_label.rs) | GuiLabel | 13 / [2](members.md#imagelabel) | — | new | photo `#ff6e96` | Fit, Crop, Slice, Tile ile yuvarlatılmış köşe kesişimi |
| [Instance](../../crates/sentez-reflection/src/classes/base/instance.rs) | Object | 59 / [1](members.md#instance) | 28/31 | kapalı | point `#aaafb9` | Parent değişiminde AncestryChanged, klonlama ve Destroy |
| [JointInstance](../../crates/sentez-reflection/src/classes/joints/joint_instance.rs) | Instance | 7 / 0 | — | kapalı | link `#46d2c8` | Part0 veya Part1 silindiğinde bağlantı dizini |
| [LayerCollector](../../crates/sentez-reflection/src/classes/gui/layer_collector.rs) | GuiBase2d | 6 / [1](members.md#layercollector) | 0/1 | kapalı | app-window `#ff6e96` | ResetOnSpawn ve ekran önceliği |
| [LocalScript](../../crates/sentez-reflection/src/classes/scripting/local_script.rs) | Script | 0 / 0 | — | new | file-code-2 `#5aa0ff` | Doğru istemci bağlamında tek başlangıç |
| [LuaSourceContainer](../../crates/sentez-reflection/src/classes/scripting/lua_source_container.rs) | Instance | 0 / 0 | — | kapalı | file-code `#78cd5a` | Son betik düzenlemesinin ilk Play’e geçişi |
| [ManualSurfaceJointInstance](../../crates/sentez-reflection/src/classes/joints/manual_surface_joint_instance.rs) | JointInstance | 0 / 0 | — | kapalı | link `#46d2c8` | Eski yüz bağlantılarının kayıt turu |
| [ManualWeld](../../crates/sentez-reflection/src/classes/joints/manual_weld.rs) | ManualSurfaceJointInstance | 0 / 0 | — | new | link `#46d2c8` | C0 ve C1 ile kaynak konumunun korunması |
| [MeshPart](../../crates/sentez-reflection/src/classes/parts/mesh_part.rs) | TriangleMeshPart | 11 / 0 | 0/2 | new | box-model-2 `#a0b2cc` | Çizim, çarpışma, özel doku ve kütle tutarlılığı |
| [Model](../../crates/sentez-reflection/src/classes/parts/model.rs) | PVInstance | 27 / 0 | 4/9 | new | box-model-2 / rs-model `#c8c8d2` | WorldPivot, PrimaryPart ve çoklu seçimin ortak ölçeği |
| [ModuleScript](../../crates/sentez-reflection/src/classes/scripting/module_script.rs) | LuaSourceContainer | 2 / 0 | — | new | file-function `#be82ff` | Aynı VM’de ikinci require, döngü ve hata önbelleği |
| [Motor](../../crates/sentez-reflection/src/classes/joints/motor.rs) | JointInstance | 4 / 0 | 0/1 | new | engine `#46d2c8` | Sentez kaynak eşlemesi kullanıyor. Hedef açı ve hız açık |
| [Motor6D](../../crates/sentez-reflection/src/classes/joints/motor6d.rs) | Motor | 3 / [1](members.md#motor6d) | — | new | engine `#46d2c8` | Transform, animasyon ve fizik sırası |
| [Mouse](../../crates/sentez-reflection/src/classes/players/mouse.rs) | Instance | 25 / 0 | — | kapalı | point `#aaafb9` | Hit, Target ve GUI’nin tükettiği tıklama |
| [NoCollisionConstraint](../../crates/sentez-reflection/src/classes/joints/no_collision_constraint.rs) | Instance | 3 / 0 | — | new | ban `#46d2c8` | Kısıt kapatılınca temasın yeniden başlaması |
| [NumberValue](../../crates/sentez-reflection/src/classes/scripting/number_value.rs) | ValueBase | 3 / 0 | — | new | decimal `#aa8cff` | Aynı sayıyı ikinci kez yazınca Changed sayısı |
| [Object](../../crates/sentez-reflection/src/classes/base/object.rs) | — | 6 / 0 | 0/2 | kapalı | point `#aaafb9` | ClassName, IsA ve değişim sinyali |
| [ObjectValue](../../crates/sentez-reflection/src/classes/scripting/object_value.rs) | ValueBase | 3 / 0 | — | new | pointer `#aa8cff` | Hedef silindiğinde referans ve Undo |
| [PVInstance](../../crates/sentez-reflection/src/classes/parts/pv_instance.rs) | Instance | 3 / [1](members.md#pvinstance) | 2/2 | kapalı | box `#c8c8d2` | PivotTo sonrası parça ve model ofseti |
| [Part](../../crates/sentez-reflection/src/classes/parts/part.rs) | FormFactorPart | 1 / 0 | — | new | cube `#a0b2cc` | Blok, küre ve silindir için çizim ve çarpışma eksenleri |
| [Player](../../crates/sentez-reflection/src/classes/players/player.rs) | Instance | 104 / [58](members.md#player) | 0/26 | new | user `#78d28c` | Team dış referansı, CharacterAdded ve yerel oyuncu ömrü |
| [PlayerGui](../../crates/sentez-reflection/src/classes/players/player_gui.rs) | BasePlayerGui | 6 / 0 | — | kapalı | layout-dashboard `#ffc446` | Kalıcı ekranların yeniden doğuşta korunması |
| [PlayerMouse](../../crates/sentez-reflection/src/classes/players/player_mouse.rs) | Mouse | 0 / 0 | — | kapalı | point `#aaafb9` | Fare hedefi ve imleç yakalama temizliği |
| [PlayerScripts](../../crates/sentez-reflection/src/classes/players/player_scripts.rs) | Instance | 8 / [8](members.md#playerscripts) | 0/8 | kapalı | user-code `#ffc446` | Kamera ve hareket modu kaydı, yeniden doğuşta tek örnek |
| [PostEffect](../../crates/sentez-reflection/src/classes/effects/post_effect.rs) | Instance | 1 / 0 | — | kapalı | color-filter `#ff78dc` | Lighting ve Camera altında efekt sırası |
| [PrismaticConstraint](../../crates/sentez-reflection/src/classes/joints/prismatic_constraint.rs) | SlidingBallConstraint | 0 / 0 | — | new | arrows-horizontal `#46d2c8` | Kayma sınırında motor ve servo |
| [ProximityPrompt](../../crates/sentez-reflection/src/classes/interaction/proximity_prompt.rs) | Instance | 25 / [1](members.md#proximityprompt) | 0/2 | new | hand-finger `#78c8ff` | Klavye ve mesafe var. HoldDuration, Attachment ve görüş hattı açık |
| [RigidConstraint](../../crates/sentez-reflection/src/classes/joints/rigid_constraint.rs) | Constraint | 0 / [1](members.md#rigidconstraint) | — | new | lock `#46d2c8` | İki Attachment arasındaki dönüş |
| [RodConstraint](../../crates/sentez-reflection/src/classes/joints/rod_constraint.rs) | Constraint | 6 / 0 | — | new | minus `#46d2c8` | Sabit uzunluk ve eğim sınırları |
| [RopeConstraint](../../crates/sentez-reflection/src/classes/joints/rope_constraint.rs) | Constraint | 9 / 0 | — | new | line-dashed `#46d2c8` | Gevşek ve gergin ipte mesafe ve görünür ip |
| [ScreenGui](../../crates/sentez-reflection/src/classes/gui/screen_gui.rs) | LayerCollector | 5 / [2](members.md#screengui) | — | new | app-window `#ff6e96` | StarterGui ve PlayerGui geçişi, üst boşluk ve DisplayOrder |
| [Script](../../crates/sentez-reflection/src/classes/scripting/script.rs) | BaseScript | 1 / [1](members.md#script) | — | new | file-code `#78cd5a` | Başlatma hatası ve art arda Play sırasında bağlantılar |
| [ScrollingFrame](../../crates/sentez-reflection/src/classes/gui/scrolling_frame.rs) | GuiObject | 22 / [10](members.md#scrollingframe) | 0/2 | new | layout-list `#ff6e96` | Kaydırırken tık iptali, atalet ve çubuk sürükleme |
| [ServiceProvider](../../crates/sentez-reflection/src/classes/services/service_provider.rs) | Instance | 7 / [1](members.md#serviceprovider) | 2/2 | kapalı | server `#6eaaff` | GetService ve FindService oluşturma farkı |
| [Sky](../../crates/sentez-reflection/src/classes/effects/sky.rs) | Instance | 21 / 0 | — | new | cloud `#8cc8ff` | Döndürülmüş gökyüzünün yansımaları |
| [SlidingBallConstraint](../../crates/sentez-reflection/src/classes/joints/sliding_ball_constraint.rs) | Constraint | 15 / 0 | — | kapalı | link `#46d2c8` | Alt sınıflarda kayma sınırı |
| [Snap](../../crates/sentez-reflection/src/classes/joints/snap.rs) | JointInstance | 0 / 0 | — | new | magnet `#46d2c8` | Eski bağlantının yüklenmesi ve kaydedilmesi |
| [SpawnLocation](../../crates/sentez-reflection/src/classes/parts/spawn_location.rs) | Part | 5 / 0 | — | new | map-pin `#78d28c` | Doğuş noktası seçimi ve koruma süresi |
| [SpringConstraint](../../crates/sentez-reflection/src/classes/joints/spring_constraint.rs) | Constraint | 11 / 0 | — | new | spiral `#46d2c8` | Okunan uzunluk sınırları kurucuya ulaşmıyor |
| [StarterCharacterScripts](../../crates/sentez-reflection/src/classes/players/starter_character_scripts.rs) | StarterPlayerScripts | 0 / 0 | — | kapalı | user-bolt `#ffc446` | Yeni karakterde betiklerin tek kez başlaması |
| [StarterPlayerScripts](../../crates/sentez-reflection/src/classes/players/starter_player_scripts.rs) | Instance | 0 / 0 | — | kapalı | user-code `#ffc446` | PlayerScripts kopyalarının çoğalmaması |
| [StringValue](../../crates/sentez-reflection/src/classes/scripting/string_value.rs) | ValueBase | 3 / 0 | — | new | letter-case `#aa8cff` | UTF-8 metin ve Changed argümanı |
| [SunRaysEffect](../../crates/sentez-reflection/src/classes/effects/sun_rays_effect.rs) | PostEffect | 2 / 0 | — | new | sun `#ff78dc` | Güneş kamera arkasındayken ışın maskesi |
| [SurfaceAppearance](../../crates/sentez-reflection/src/classes/effects/surface_appearance.rs) | Instance | 5 / [12](members.md#surfaceappearance) | — | new | texture / brush `#78c8ff` | Renk, PBR, erişim, alfa ve emissive farkları |
| [Terrain](../../crates/sentez-reflection/src/classes/parts/terrain.rs) | BasePart | 48 / [24](members.md#terrain) | 0/29 | kapalı | mountain `#6ebe6e` | Hücre, su, çarpışma ve kameraya göre yükleme |
| [TextBox](../../crates/sentez-reflection/src/classes/gui/text_box.rs) | GuiObject | 41 / [9](members.md#textbox) | 0/3 | new | forms `#ff6e96` | UTF-8 imleci, seçim, odak kaybı ve Enter |
| [TextButton](../../crates/sentez-reflection/src/classes/gui/text_button.rs) | GuiButton | 28 / [1](members.md#textbutton) | — | new | click `#ff6e96` | Metin taşması, basılı renk ve Activated |
| [TextLabel](../../crates/sentez-reflection/src/classes/gui/text_label.rs) | GuiLabel | 28 / [1](members.md#textlabel) | — | new | typography `#ff6e96` | Satır kırma, yazı ölçüsü, zengin metin ve kesilme |
| [Texture](../../crates/sentez-reflection/src/classes/effects/texture.rs) | Decal | 4 / 0 | — | new | texture `#78c8ff` | Yüz değişiminde döşeme sayısı ve stud ofseti |
| [Tool](../../crates/sentez-reflection/src/classes/parts/tool.rs) | BackpackItem | 16 / 0 | 0/2 | new | tool `#e6aa6e` | Kuşanma, bırakma, Handle ve Activated |
| [TriangleMeshPart](../../crates/sentez-reflection/src/classes/parts/triangle_mesh_part.rs) | BasePart | 8 / 0 | — | kapalı | cube `#a0b2cc` | Çarpışma hassasiyeti ve görsel ağ ayrımı |
| [UIBase](../../crates/sentez-reflection/src/classes/gui/ui_base.rs) | Instance | 0 / 0 | — | kapalı | point `#aaafb9` | Düzenleyici alt nesnesinin görsel hiyerarşideki yeri |
| [UIComponent](../../crates/sentez-reflection/src/classes/gui/ui_component.rs) | UIBase | 0 / 0 | — | kapalı | adjustments `#a0c8ff` | Ebeveyn değişince yerleşimin yenilenmesi |
| [UICorner](../../crates/sentez-reflection/src/classes/gui/ui_corner.rs) | UIComponent | 5 / 0 | — | new | border-corner-rounded `#a0c8ff` | Küçük boyutta yarıçap sınırı ve isabet alanı |
| [UIFlexItem](../../crates/sentez-reflection/src/classes/gui/ui_flex_item.rs) | UIComponent | 4 / 0 | — | new | arrows-horizontal `#a0c8ff` | Kalan alanın büyüme ve küçülme katsayılarıyla paylaşımı |
| [UIGridLayout](../../crates/sentez-reflection/src/classes/gui/ui_grid_layout.rs) | UIGridStyleLayout | 6 / 0 | — | new | layout-grid `#a0c8ff` | Son satır, hücre ölçüsü ve dolum yönü |
| [UIGridStyleLayout](../../crates/sentez-reflection/src/classes/gui/ui_grid_style_layout.rs) | UILayout | 7 / 0 | — | kapalı | adjustments `#a0c8ff` | LayoutOrder ve ad eşitliğinde sıralama |
| [UILayout](../../crates/sentez-reflection/src/classes/gui/ui_layout.rs) | UIComponent | 0 / 0 | — | kapalı | adjustments `#a0c8ff` | Gizli ve taşınmış çocuğun ölçüye etkisi |
| [UIListLayout](../../crates/sentez-reflection/src/classes/gui/ui_list_layout.rs) | UIGridStyleLayout | 5 / 0 | — | new | list `#a0c8ff` | Satır sarma ve sıkışan öğelerin konumu |
| [UIPadding](../../crates/sentez-reflection/src/classes/gui/ui_padding.rs) | UIComponent | 4 / 0 | — | new | box-padding `#a0c8ff` | Scale ve Offset birlikteyken iç ölçü |
| [ValueBase](../../crates/sentez-reflection/src/classes/scripting/value_base.rs) | Instance | 0 / 0 | — | kapalı | variable `#aa8cff` | Özelleştirilmiş Changed argümanı |
| [WedgePart](../../crates/sentez-reflection/src/classes/parts/wedge_part.rs) | FormFactorPart | 0 / 0 | — | new | triangle-square-circle `#a0b2cc` | Eğim yönünün çarpışma ve görünümle eşleşmesi |
| [Weld](../../crates/sentez-reflection/src/classes/joints/weld.rs) | JointInstance | 0 / [1](members.md#weld) | — | new | link `#46d2c8` | Kaynak oturtma, sabit uç ve bağlantı değişimi |
| [WeldConstraint](../../crates/sentez-reflection/src/classes/joints/weld_constraint.rs) | Instance | 4 / 0 | — | new | link `#46d2c8` | Paralel bağlantılardan biri silinince diğerinin korunması |
| [WorldRoot](../../crates/sentez-reflection/src/classes/parts/world_root.rs) | Model | 35 / [9](members.md#worldroot) | 18/20 | kapalı | box `#c8c8d2` | Sorgudan hemen önce taşıma ve çarpışma grubu değişimi |
