# Kod haritası

Yollar `crates/sentez-<crate>/src/` yerine `<crate>/` diye kısaltılır (`tests/` yolları `<crate>/tests/`).

## Studio düzenleme akışı

Dosya yerleşimi ve örnek değişiklikler için [organizasyon rehberini](ORGANIZATION.md) kullanın.

| İş | Sahibi |
|---|---|
| Başlangıç ekranı, proje kitaplığı ve şablonlar | `studio/template_picker/{home,sidebar,preview}.rs`, `studio/ui/widgets/{sidebar_item,project_card}.rs`, `project/templates.rs`, `data/theme/home.toml` |
| File → Project Settings | `studio/project_settings.rs`, `studio/config/project_settings.rs`, `data/config/studio/project_settings.toml`, `studio/project_settings/tests.rs`. Değerler servis özelliklerinde saklanır. |
| [Input Actions](INPUT-ACTIONS.md) | `dom/input_actions.rs` ve `data/config/engine/input_actions.toml` proje verisini, `studio/project_settings/input_actions.rs` düzenlemeyi, `luau/gameplay/user_input_service/input_actions.rs` oturum durumunu yönetir. |
| [Bileşenler](COMPONENTS.md) | `luau/src/luau/component.luau` etiket üyeliğini ve bağlantı ömrünü yönetir. `luau/globals.rs` çağıran betiği sağlar. `studio/panels/properties/tags.rs` toplu düzenleyicidir. Testler `sentez-luau/tests/runtime/component.rs` ve `studio/panels/properties/tags/tests.rs`. |
| [Yerel paketler](PACKAGES.md) | `project/packages/{mod,graph,install}.rs` bildirim, sürüm grafiği ve kurulum. `studio/project_settings/packages.rs` dosya seçimi, Luau sözdizimi ve işlem geçmişi. Örnek `examples/packages/MathKit.snpkg`. |
| Araç çubuğu | `studio/chrome/top_row.rs` (Assistant), `studio/ui/widgets/material.rs` (doku önizlemeleri ve malzeme seçimi), `studio/panels/properties/mod.rs` (ortak renk seçimi). |
| [Assistant](ASSISTANT.md) | `studio/panels/assistant/` içinde `studio/panels/mod.rs` (Explorer, Output ve Script Editor taslak istekleri), `header.rs` (sohbet arama, seçim, adlandırma ve silme onayı), `history.rs` (eski kayıtları okuma, sohbet taslakları ve yerel kayıt), `markdown.rs` (mesaj biçimi ve tablolar), `studio/script_editor/view.rs` (ortak Luau renklendirme), `questions.rs` (seçenekli sorular ve yanıt onayı), `activity.rs` (mesaj başına araç durumları), `tools.rs` (onaylı script okuma ve yalıtılmış Play), `attachments.rs` (tek gönderimlik dosya seçimi, görsel boyutlandırma ve protokol biçimleri), `composer.rs` (metin ölçümü, eylem satırları ve model alt bilgisi), `outline.rs` (sohbetin görev listesi, ilerleme ve Agent taslağı), `review.rs` (öneri onayı), `studio/ui/widgets/assistant.rs` (odak çerçeveli girişler, ekler, uzun soru seçenekleri ve seçim düğmeleri), `context.rs` (sınırlı sahne, script ve API bağlamı), `budget.rs` (istek boyutu ve eski araç çıktılarının kısaltılması), `context_meter.rs` (seçim ve tahmini token göstergesi), `messages.rs` (sohbet balonları, satır içi düzenleme ve seçme), `code_block.rs` (kod başlığı, kopyalama, yatay kaydırma ve Luau vurgulama), `studio/snapshot/mod.rs` (boş sohbet, dolu sohbet ve sağlayıcı görüntüleri), `settings.rs` (sağlayıcı profilleri), `settings/page.rs` (bağlantı kartlarının görünümü), `settings/cards.rs` (kart taslakları, profil kaydı ve eşzamanlı model sorguları), `search.rs` (nesne ve script araması), `models.rs` (model arama ve seçim), `provider.rs` (HTTP taşıma ve kimlik doğrulama), `protocol.rs` (Chat Completions, Responses, Anthropic ve Gemini mesajları), `transport.rs` (istek iptali ve süreç sahipliği), `stream.rs` (SSE), `native.rs` (ortak araç şemaları ve çağrı doğrulama), `function_calls.rs` (sağlayıcıya göre araçlar ve sonuç mesajları), `native_stream.rs` (Responses, Anthropic ve Gemini olayları), `vault.rs` (Windows kimlik bilgileri), `task.rs` (çok adımlı akış), `patch.rs` (seçili kaynakta benzersiz metin değişiklikleri), `diff.rs` (renkli kod karşılaştırma), `plan.rs` (doğrulama ve tek geri alma adımı), `mod.rs` (panel). Elle eklemeyle ortak kurallar `studio/tree_ops/insert.rs`. Sınırlar `data/config/studio/assistant.toml`. |
| [Sahne yönetimi](SCENES.md) | `reflection/classes/{services/scene_service,scripting/scene}.rs`, `luau/api/scene_service.rs`, `luau/runtime/scripts.rs` (ortak çalıştırma kuralları), `luau/signals/dom.rs` (yıkım). Testler `sentez-luau/tests/runtime/scene_service.rs`. |
| [Prefab](PREFABS.md) | `dom/prefab.rs` kaynak kontrolü, `luau/api/prefab.rs` oluşturma, `studio/session/prefab/{mod,links,changes}.rs` komutlar, eşleme ve değişiklik aktarımı. `studio/panels/properties/prefab.rs` düzenleyici. |
| [Özel kaynaklar](CUSTOM-RESOURCES.md) | `reflection/classes/scripting/{resource_schema,custom_resource}.rs`, `dom/custom_resource.rs` (tip denetimi ve miras), `dom/attributes.rs` (ad kuralları), `luau/api/custom_resource.rs`, `studio/panels/properties/resource.rs`. Kayıt testi `project/place/tests.rs`. |
| Gamepad | `runtime/play/input/gamepad.rs` (Windows XInput), `luau/gameplay/user_input_service/gamepad.rs` (bağlantı ve düğme sorguları) |
| [Yerel dosyalar](FILESYSTEM.md) | `runtime/lib.rs` (mount_project), `luau/api/file_system_service.rs`, `luau/files/{mod,resources,volume}.rs`, `data/config/engine/filesystem.toml`, `luau/tests/runtime/file_system_service.rs` |
| Yeni proje varsayılanı ve isteğe bağlı karakter içeriği | `data/templates/*.toml` (default_project, starter_content, CharacterAutoLoads), `project/templates.rs` (visible, instantiate), `dom/starters.rs` (mark, ensure), `runtime/tests/starters.rs` |
| Karakter paketi seçimi | `studio/template_picker/home.rs`, `project/templates.rs` (instantiate_with_character, requires_character), `dom/starters.rs` (install_package), `data/config/player/player.toml` (paket adları) |
| Hareket ve yaşam kuralları | `data/gameplay/movement_rules.luau`, `data/gameplay/life_rules.luau`, `luau/gameplay/character_rules.rs` (yükleme), `luau/gameplay/motion.rs` (fizik adımı), `luau/gameplay/humanoid.rs` (durum ve olaylar), `runtime/tests/character/character_package.rs` |
| Asset Manager yerleşimi ve araç çubukları | `studio/panels/assets/chrome.rs`, klasör geçmişi `navigation.rs`, sıralama ve görünür satırlar `browser.rs` |
| MeshPart renk, ContentId ve Content doku önceliği | `reflection/src/classes/effects/surface_appearance.rs`, `render/surface_appearance.rs`, `render/gpu/{surface,skin}.rs` |
| MeshPart çarpışma ve kütle | `runtime/lib.rs` yerel model kaynağını bağlar. `render/mesh_part/collision.rs` köşeleri birleştirir. `physics/mesh_part.rs` geometri ve birim yoğunluktaki kütle verisini saklar. `physics/world/queries.rs` ve `luau/api/base_part.rs` kütle merkezi sorgularını sağlar. Testler `physics/mesh_part/tests.rs` ve `runtime/tests/mesh_part.rs`. |
| Gömülü malzeme haritaları | `studio/panels/properties/mesh_part.rs` (satırlar), `render/mesh_part/materials.rs` (kanal ve boyut bilgisi) |
| Mesh malzemesi ve UV | `import/gltf_importer.rs` (GLB kanalları), `render/skinned.rs` (UV ve görüntü dizinleri), `render/surface_appearance.rs` (nesneye özel haritalar) |
| GPU aygıt kaybı | `studio/gpu_recovery.rs` bir kez CPU sahne görünümüyle yeniden başlatır. `studio/gpu_viewport.rs` hedef boyutunu sınırlar. Arayüz wgpu kullanmaya devam eder. |
| GPU görüntü efektleri | `render/post_effect.rs` etkin Lighting alt nesnelerini okur. `render/gpu/globals.rs` kare verisini hazırlar. `render/gpu/shaders/post.wgsl` alan derinliği, HDR parıltı ve ton eşlemeyi uygular. Piksel testleri `tests/gpu_render/post_effect.rs`. |
| Ortam ışığı ve yansıma | `render/lighting.rs` ve `render/scene.rs` ayarları okur. `gpu/shaders/lighting.wgsl` ortak GGX hesabını, `atmosphere.wgsl` gökyüzü örneklemesini yapar. `tests/gpu_render/sky_selection.rs` mat ve cilalı yüzeyleri karşılaştırır. |
| Mesh malzemesinin GPU çizimi | `render/gpu/skin.rs` (gruplama), `render/gpu/skin/material.rs` (doğrusal haritalar), `render/gpu/shaders/part.wgsl` (aydınlatma) |
| Varlık kartları ve simgeler | `studio/ui/widgets/asset.rs`, `data/theme/assets.toml`, etiketler `data/config/studio/ui_text.toml` |
| Asset Manager dosya türleri ve doğrulayıcılar | `data/config/studio/asset_formats.toml`, `studio/panels/assets/files.rs` |
| Model içe aktarma ve MeshPart atama | `studio/panels/assets/mesh.rs`, `render/mesh_part.rs` (kaynak seçimi), `render/mesh_part/cache.rs` (önbellek ve harici dosya takibi), `render/skinned.rs` (geometri) |
| Ortak eklem uzayları ve fizik bağlantıları | `dom/attachment.rs`, `dom/virtual_props.rs`, `physics/attachment.rs`, `luau/joints/rigid_constraint.rs` |
| İsteğe bağlı kontrol hedefi | `data/gameplay/control_module.luau` (SetTarget, GetTarget, IsJumpHeld), `player_module.luau` ve `camera_module.luau` (karakter dönüşü), `runtime/tests/character/controls.rs` |
| Dikey kapsül hareketi | `physics/kinematic.rs` (duvar, eğim, basamak ve zemin sorgusu), `physics/kinematic/tests.rs` (karaktersiz sahne), `luau/gameplay/motion.rs` (oyuncu ayarları ve durum geçişleri) |
| Marker3D konumu ve editör görünürlüğü | `reflection/classes/joints/marker_3d.rs`, `dom/attachment.rs`, `studio/gizmo/joints.rs`, `runtime/tests/marker_3d.rs` |
| Mesh ölçeği ve iskelet pozu | `render/mesh_pose.rs` (genel dönüşümler), `render/mesh_part.rs` (kaynak seçimi), `render/character.rs` (hazır model ve dışa aktarma) |
| Attachment ve Bone | `studio/gizmo/joints.rs` (dönüşüm, görünürlük ve seçim), `studio/gizmo/joints/paint.rs` (çizim), `studio/viewport/transform_tool.rs` (sürükleme), `data/config/studio/gizmo.toml` |
| Paket yayımlama ve hata geri dönüşü | `project/pack/publish.rs`, `studio/actions/export.rs`, `cli/main.rs` |
| Metre dönüşümü | `studio/units.rs`, `data/config/engine/units.toml`. Dosya ve Luau koordinatları korunur. Yeni modelde bir kaynak birimi bir metredir. |
| Proje varlık yolu kuralları | `types/asset_id.rs`, dışa aktarma doğrulaması `project/pack.rs` |
| Kalıcı varlık kimlikleri | `types/asset_id/index.rs` (okuma ve doğrulama), `studio/panels/assets/identity.rs` (atama, kilit ve atomik güncelleme), `data/config/engine/resource_index.toml` |
| Asset Manager içinde taşıma | `studio/panels/assets/relocate.rs` (hedef ve model bağımlılıkları), `studio/panels/assets/files.rs` (sahne ve kaynak dizini güncellemesi) |
| Model dosyalarının ters bağımlılıkları | `import/{registry,gltf_importer,obj_importer}.rs` (dosya adları), `studio/panels/assets/{catalog,dependencies}.rs` (arka plan taraması ve koruma) |
| Eski projelerde başlangıç içeriği, blok karakter ve geri alma | `studio/session/starters.rs`, `studio/session/tests/history.rs` |
| Varlık önizlemeleri | `studio/panels/assets/thumbnails.rs`, kuyruk boyutu `data/theme/assets.toml` |
| Görüntü ve model sürümleri | `render/resource.rs` (dosya yolu, değişiklik zamanı, boyut), `render/image_store.rs` (paylaşılan RGBA verisi), `render/gpu/image_versions.rs` (GPU yüklemeleri), `data/config/engine/mesh_cache.toml` (sınırlar) |
| Varlık listesi ve Content seçici | `studio/panels/assets/catalog.rs` arka plan taramasını, `files.rs` disk erişimini, `browser.rs` görünümü yönetir. |
| Komut çalıştırma ve Undo birleştirme | `studio/session/editing.rs`, giriş alanı `studio/command_bar.rs` |
| Çoğaltma ve silme | `studio/tree_ops/clipboard.rs` ve `studio/tree_ops/structure.rs` |
| Insert Object adayları ve öneri sırası | `studio/parenting.rs`, `studio/panels/explorer/insert_popup.rs`, `studio/config/insertables.rs` |
| Ekleme, taşıma, yapıştırma | `studio/tree_ops/{insert,structure,clipboard,drop_rules}.rs`, senaryolar `studio/tree_ops/tests.rs` |
| Toplu özellik düzenleme | `studio/panels/properties/mod.rs` hedefleri tekilleştirir. `dom/datamodel/properties.rs` içindeki `set_property_batch` tüm değerleri yazmadan önce doğrular. Bağımlı yazımlar için geçici model kullanılır. |
| Properties satırları ve değerler | `studio/panels/properties/{collect,components,format,editors,reference}.rs`, kapsam `reflected_tests.rs` |
| Hücre, ızgara ve slider | `studio/ui/widgets/{cell,property_row,slider}.rs`, sıra ve adım `studio/config/properties.rs`, ölçü ve renk `studio/config/theme.rs` |

## Konular

Kopyalama sırasında dosya anahtarları ve desteklenmeyen alt ağaçlar için `dom/datamodel/cloning.rs`, `dom/instance.rs` ve `project/tests/unsupported.rs` dosyalarına bakın.

| Konu | Yer |
|---|---|
| Sınıf/enum tanımları | `reflection/classes/` (grup başına dosya; `gui/`, `services/` konuya göre) |
| Veri modeli, geçmiş, yer açma | `dom/datamodel/`, `dom/history.rs`, `dom/starters.rs` |
| 2D GUI yerleşimi | `dom/gui/` (`screen_gui`, `gui_object`, `canvas_group`, `scrolling_frame`, `ui_corner`, `ui_padding`, `layouts/`, `publish`, `drag`; ortak `properties`, `rect`) |
| Undo/Redo ve sahipsiz nesne temizliği | `dom/history.rs`, `dom/history/retirement.rs`, `studio/session/editing.rs` |
| Yerel GUI ve egui yüzey dokuları | `render/image_cache.rs` (arka plan yükleme ve görünmeyen dokuları bırakma) |
| 2D GUI çizimi | `render/gui/` (`text_label`, `image_label`, `scrolling_frame`; ortak `gui_object`, `clip`) |
| GUI metin ölçümü | `render/gui/font_face.rs` proje fontlarını ve kalın eşlerini seçer. `render/gui/rich_text.rs` biçimlendirme ve kontur birleşimleri, `text_layout.rs` boyut seçimi ve salt okunur ölçümler, `text_label.rs` çizim. Studio yerleşim önbelleği ve Play girdisi aynı ölçümü çağırır. Testler `render/gui/text_layout/tests.rs`. |
| Otomatik boyut ve kısıtlar | `dom/gui/automatic_size.rs` içerik ölçümü ve TextMetrics, `dom/gui/ui_constraint.rs` boyut, oran ve yazı sınırları. Sınıflar `reflection/classes/gui/ui_*constraint.rs`. Testler `dom/gui/tests.rs`. |
| Penceresiz GUI | `runtime/headless_gui.rs` CLI için font bağlamını tutar. Mantıksal ekran boyutu `data/config/player/player.toml` içindeki `gui.headless_size` alanından gelir. |
| FontFace | `render/gui/font_face.rs` proje fontlarını kaydeder ve aileyi seçer. `data/config/engine/fonts.toml` sınırları ve yazı stillerini belirler. Testler `render/gui/font_face/tests.rs`. |
| Luau sınıf üyeleri | `luau/api/` (sınıf adlı dosya; ortak `arguments.rs`) |
| Oyuncu, karakter, girdi | `luau/gameplay/` (`players/`, `humanoid`, `motion`, `tool`, `backpack`, `starter_player`, `base_script`, `user_input_service/`; ortak `instance_calls.rs`) |
| Script çalıştırma ve kare sırası | `luau/runtime/`, `luau/runtime/frame.rs` |
| Bağlantılar, olay zamanlaması ve DOM aktarımı | `luau/signals.rs`, `luau/signals/timing.rs`, `luau/signals/dom.rs`, `luau/scheduler.rs` |
| Renk düzenleme | `studio/ui/widgets/{brick_color,color_dialog,swatch}.rs` paleti ve HSV/RGB/Hex girişlerini çizer. `studio/panels/properties/mod.rs` canlı önizlemeyi tek geri alma adımında tutar. Özel renkler oturuma aittir. |
| BrickColor | `data/config/engine/brick_colors.toml` paleti, `dom/brick_color.rs` dizinleri ve en yakın rengi tanımlar. `luau/datatypes/brick_color.rs`, `luau/convert.rs`, `studio/ui/widgets/brick_color.rs` ve `render/scene/constraint.rs` aynı veriyi kullanır. |
| Veri türleri | `luau/datatypes/`, `types/` |
| Fizik | `physics/world/parts.rs` (sabitlenmemiş parçaların dizini), `world/stepping.rs` (simülasyon ve geri yazım), `world/queries.rs` (uyku durumu ve sorgular), `joints.rs`, `groups.rs` |
| 3D çizim | `render/gpu/`, `render/depth/` (CPU referansı), `render/scene.rs` |
| Animasyon | `anim/` (`animator.rs` öncelik, harmanlama ve biten kayıtların temizliği, `track.rs` geçişler, `tests.rs` eşzamanlı geçiş testleri), `luau/api/animation/` |
| ForceField | `render/scene/force_field.rs` görünür kalkanı üretir. Renk ve ölçüler `data/config/engine/force_field.toml` içinde. `render/depth/mod.rs` saydam üçgenleri arkadan öne çizer. |
| Nesne gölgeleri | `render/scene.rs` ve `mesh_part.rs` CastShadow okur. `gpu/instances.rs` ve `gpu/skin.rs` gölge aralıklarını hazırlar. CPU yolu `depth/shadow.rs`. MeshPart.DoubleSided için `gpu/pipelines.rs` yüz elemesini, `gpu/skin.rs` gruplamayı yönetir. |
| Etkileşim istemleri | `runtime/play/input/prompts.rs` ortak çizim ve isabet alanları, `data/config/player/prompts.toml` görünüm, `luau/gameplay/user_input_service/mouse.rs` fare sabitken hedef yenileme. |
| Play GUI girdisi | `dom/datamodel/journal.rs` eşit öncelikli ekranların etkinleştirme sırasını tutar. `dom/gui/gui_object.rs` görünür alanı, `runtime/play/input/gui_button.rs` tıklama ve metin odağı için ortak hedefi belirler. |
| Gizmo | `studio/gizmo/` (`drag` tutamaç sürükleme, `part_drag` serbest sürükleme, `apply` modele yazma ve model pivotu), `studio/viewport/transform_tool.rs` |
| Düzenlenen GUI metni, autosave | `studio/session/gui_text.rs`, `studio/session/autosave.rs` |
| Kayıt/açma, paketleme | `project/place/`, `project/pack.rs`, `runtime/tests/pack.rs` |
| İçe aktarma | `import/` |
| Oynatıcı, CLI | `player/`, `cli/` |
| Viewport sağ tık menüsü | `studio/viewport/context_menu.rs`, `data/config/studio/viewport_menu.toml` |
| GUI düzenleme | `studio/viewport/gui_edit.rs`, `gui_edit/{transform,anchor,group,snap,reorder}.rs`, `gui_edit/{inline,toolbar,cache,tests}.rs`, `studio/ui/widgets/gui_toolbar.rs` |
| Editör döngüsü | `studio/app.rs` komut, oturum ve iletişim kutusu işlemlerini sıralar. Duraklatma `studio/session/play.rs` içinde. |
| Animasyon adımı | `luau/api/animation.rs`, özellik eşleme `animation/properties.rs`, kemik pozu `animation/pose.rs` |
| Yön küpü | `studio/viewport/view_cube.rs`, `studio/viewport/view_cube/{embedded,mesh,fallback,tests}.rs`, `data/config/studio/view_cube.toml` |
| Ayarlar | `data/config/studio/`, `data/config/engine/`, `data/config/player/`; tema `data/theme/` |

## Testler

Birim testleri kodun adını taşır (`dom/gui/tests.rs`, `studio/script_editor/analysis/tests.rs`, `studio/session/tests/*.rs`).
Entegrasyon paketleri: `luau/tests/runtime/`, `runtime/tests/character/`, `render/tests/gpu_render/` (konu başına dosya).

## Sınıflar

Durum, koddan mekanik olarak çıkarılır; davranışın Roblox ile eşliğini kanıtlamaz:

- **çalışıyor**: tanım dışında kod var, bir testte adı geçiyor ve kayıtlı yansıtılmış işlevleri eksiksiz (varsa).
- **kısmi**: kod var ama test yok ya da `sentez-cli parity` eksik işlev sayıyor (Luau tarafında yazılanları saymaz).
- **bağımlılık** satırları kalıtım, servis ağacı, şablon, fizik veya testler için tutulur. Bunlar tam uygulama sayılmaz.

Toplam 120 tanımın 19'u servis. Bu tablodaki çalışma etiketleri belirtilen kod yoluyla sınırlı. Güncel [sınıf ve servis tablosu](comparison/classes.md) bildirim farklarını ve VM kayıtlarını ayrı gösterir.

| İnceleme | Sahibi |
|---|---|
| Servis ayarları ve sınıf yaşam döngüsü | `dom/services.rs`, `dom/datamodel/hierarchy.rs`, `luau/tests/runtime/class_contract.rs` |
| Rustudio sınıf ve simge karşılaştırması | `scripts/compare-classes.py`, `scripts/test-comparison.py`, `.github/workflows/comparison.yml` |
| Sınıf simgeleri | `studio/config/class_icons.rs`, `data/theme/class_icons.toml` |
| Görünür yüzler ve doku yükleme | `render/cull.rs`, `render/gpu/surface.rs`, `render/gpu/skin.rs` |
| Eklem uçları ve bağlantı sorguları | `physics/world/joint_sync.rs`, `physics/world/queries.rs`, `physics/tests/query_sync.rs` |

| Sınıf | Durum | Tanım | Kod | Kanıt |
|---|---|---|---|---|
| Animation | çalışıyor | `characters/animation.rs` | `luau/api/animation.rs`, `luau/api/animation/animator.rs` | test: `luau/tests/animation.rs` |
| AnimationController | bağımlılık | `characters/animation_controller.rs` | — | test: `luau/tests/animation.rs` |
| AnimationTrack | kısmi | `characters/animation_track.rs` | `luau/api/animation/animation_track.rs`, `luau/api/animation.rs`, `luau/api/animation/animator.rs` | API 6/12; test yok; kod: `luau/api/animation/animation_track.rs` |
| Animator | kısmi | `characters/animator.rs` | `luau/api/animation/animator.rs`, `luau/api/animation.rs`, `dom/block_character.rs` | API 2/6; test: `luau/tests/animation.rs` |
| Atmosphere | kısmi | `effects/atmosphere.rs` | `render/atmosphere.rs`, `render/gpu/shaders/atmosphere.wgsl` | test: `render/src/atmosphere/tests.rs`, `render/tests/gpu_render/atmosphere.rs` |
| Attachment | çalışıyor | `joints/attachment.rs` | `physics/attachment.rs` (kısıt çerçevesi); oluşturma `studio/actions/model.rs` | test: `physics/tests/constraints.rs` |
| Backpack | kısmi | `players/backpack.rs` | `luau/gameplay/backpack.rs`, `luau/gameplay/players/starter_refill.rs` | Karaktersiz katılım ve yeniden doğma · `runtime/tests/starters.rs` |
| BackpackItem | bağımlılık | `parts/backpack_item.rs` | — | üst sınıf |
| BallSocketConstraint | çalışıyor | `joints/ball_socket_constraint.rs` | `physics/joints/ball_socket_constraint.rs` (sınırlar, sürtünme ve sekme), `physics/world/link_impulse.rs` | test: `physics/tests/constraints.rs` |
| BasePart | kısmi | `parts/base_part.rs` | `luau/api/base_part.rs`, `luau/api/model.rs`, `luau/api/pv_instance.rs` | API 18/24; test: `luau/tests/runtime/language.rs` |
| BasePlayerGui | bağımlılık | `players/base_player_gui.rs` | — | üst sınıf |
| BaseScript | bağımlılık | `scripting/base_script.rs` | — | üst sınıf |
| BindableEvent | çalışıyor | `scripting/bindable_event.rs` | `luau/api/bindable_event.rs` | API 1/1; test: `luau/tests/runtime/language.rs` |
| BloomEffect | bağımlılık | `effects/bloom_effect.rs` | — | test: `studio/parenting.rs` |
| Bone | çalışıyor | `joints/bone.rs` | `render/bone.rs` (dünya çerçevesi) | test: `dom/character.rs` |
| Camera | kısmi | `parts/camera.rs` | `luau/api/camera.rs`, `dom/virtual_props.rs`, `studio/actions/model.rs` | API 4/10; test: `dom/virtual_props.rs` |
| CanvasGroup | kısmi | `gui/canvas_group.rs` | `dom/gui/canvas_group.rs` maske, `render/gui/canvas_group.rs` renk ve yazılım yolu, `render/gui/canvas_gpu.rs` GPU katmanları ve `canvas_gpu/target.rs` doku ömrü | `dom/tests/gui_layouts.rs`, `render/gui/tests.rs`, `render/gui/canvas_gpu/tests.rs` |
| ClickDetector | kısmi | `interaction/click_detector.rs` | `luau/gameplay/user_input_service/click_detector.rs` | test: `runtime/tests/character/controls.rs` |
| CollectionService | kısmi | `services/collection_service.rs` | `luau/api/collection_service.rs`, `luau/api/collection_service/handle.rs`, `luau/api/selector.rs`, `dom/datamodel/tags.rs` | 10 işlev kayıtlı. Sayısal karşılaştırma, tırnaklı alanlar ve sorgu kapatılırken bekleyen çağrıların iptali. Testler `sentez-luau/tests/runtime/collection_service.rs` |
| Constraint | bağımlılık | `joints/constraint.rs` | — | üst sınıf |
| ContextActionService | kısmi | `services/context_action_service.rs` | `luau/gameplay/user_input_service/{context_action_service,input_actions}.rs` | `luau/tests/runtime/{input_actions,camera_input}.rs` |
| CylindricalConstraint | kısmi | `joints/cylindrical_constraint.rs` | `physics/joints/cylindrical_constraint.rs` | test: `physics/tests/constraints.rs` |
| DataModel | kısmi | `services/data_model.rs` | `luau/api/data_model.rs`, `dom/datamodel/mod.rs` | API 1/6; test yok; kod: `luau/api/data_model.rs` |
| Debris | kısmi | `services/debris.rs` | `luau/luau/debris.luau` (`AddItem`) | API 1/1; test: `luau/tests/runtime/scheduling.rs` |
| Decal | çalışıyor | `effects/decal.rs` | `render/decal.rs` | test: `project/templates.rs` |
| DepthOfFieldEffect | bağımlılık | `effects/depth_of_field_effect.rs` | — | şablon, fizik, ekleme veya test bağımlılığı |
| FaceInstance | bağımlılık | `effects/face_instance.rs` | — | üst sınıf |
| Folder | çalışıyor | `scripting/folder.rs` | kendi kodu yok: yalnız gruplama ve ağaç süzgeçlerinde sınıf denetimi | test: `dom/datamodel/tests.rs` |
| ForceField | çalışıyor | `effects/force_field.rs` | `luau/gameplay/players/force_field.rs`, `luau/gameplay/humanoid.rs` | test: `render/tests/gpu_render/lighting.rs` |
| FormFactorPart | bağımlılık | `parts/form_factor_part.rs` | — | üst sınıf |
| Frame | çalışıyor | `gui/frame.rs` | `studio/tree_ops/insert.rs`, `studio/tree_ops/structure.rs` | test: `dom/gui/tests.rs` |
| GuiBase | bağımlılık | `gui/gui_base.rs` | — | üst sınıf |
| GuiBase2d | bağımlılık | `gui/gui_base_2d.rs` | — | üst sınıf |
| GuiButton | kısmi | `gui/gui_button.rs` | `runtime/play/input/gui_button.rs` | test: `runtime/play/input/tests.rs` |
| GuiLabel | bağımlılık | `gui/gui_label.rs` | — | üst sınıf |
| GuiObject | kısmi | `gui/gui_object.rs` | `dom/gui/mod.rs` içerik alanını, `dom/gui/gui_object.rs` boyut eksenlerini belirler. Studio aynı ölçüleri `viewport/gui_edit/transform.rs` üzerinden kullanır. | `dom/gui/tests.rs`, `studio/viewport/gui_edit/tests.rs` |
| HingeConstraint | çalışıyor | `joints/hinge_constraint.rs` | `physics/joints/hinge_constraint.rs` | test: `physics/tests/constraints.rs` |
| HttpService | kısmi | `services/http_service.rs` | `luau/api/http_service.rs` | API 10/12; test: `luau/tests/runtime/physics.rs` |
| Humanoid | çalışıyor | `characters/humanoid.rs` | `luau/gameplay/humanoid.rs`, `luau/api/animation.rs`, `luau/api/animation/animator.rs` | otomatik ve elle durum geçişleri `luau/gameplay/humanoid.rs` içinde. Kamera engel taraması `data/gameplay/camera_module.luau` içinde. Hareket ve FloorMaterial takibi yalnız oyuncu karakterinde (`luau/gameplay/motion.rs`); test: `luau/tests/animation.rs`, `luau/tests/runtime/{player,physics}.rs` |
| ImageButton | kısmi | `gui/image_button.rs` | kendi kodu yok: çizim `render/gui/image_label.rs`, tıklama `GuiButton` | test yok |
| ImageLabel | kısmi | `gui/image_label.rs` | `render/gui/image_label.rs`, `render/gui/mod.rs`, `studio/tree_ops/insert.rs` | test yok; kod: `render/gui/image_label.rs` |
| Instance | kısmi | `base/instance.rs` | `luau/api/instance.rs` | API 28/31; test: `luau/tests/runtime/language.rs` |
| JointInstance | bağımlılık | `joints/joint_instance.rs` | — | üst sınıf |
| LayerCollector | kısmi | `gui/layer_collector.rs` | kendi kodu yok: `ResetOnSpawn` yalnız `PlayerGui` yenilemesinde okunur (`players/player_gui.rs`); `gui/properties.rs` yalnız sınıf denetimi | test yok |
| Lighting | çalışıyor | `services/lighting.rs` | `render/lighting.rs` | test: `dom/services.rs` |
| LocalScript | çalışıyor | `scripting/local_script.rs` | kendi kodu yok: `Script` ile aynı başlatma yolu (`gameplay/base_script.rs`) | test: `runtime/tests/animate.rs` |
| LuaSourceContainer | kısmi | `scripting/lua_source_container.rs` | kendi kodu yok: soyut taban; Studio yalnız sınıf denetimi yapar | test yok |
| ManualSurfaceJointInstance | bağımlılık | `joints/manual_surface_joint_instance.rs` | — | üst sınıf |
| ManualWeld | bağımlılık | `joints/manual_weld.rs` | — | şablon, fizik, ekleme veya test bağımlılığı |
| MeshPart | çalışıyor | `parts/mesh_part.rs` | `dom/mesh_part.rs`, `render/mesh_part.rs` | test: `luau/tests/animation.rs` |
| Model | kısmi | `parts/model.rs` | `luau/api/model.rs`, `luau/api/animation.rs`, `luau/api/pv_instance.rs` | API 4/9; test: `dom/datamodel/tests.rs` |
| ModuleScript | çalışıyor | `scripting/module_script.rs` | `luau/runtime/module_script.rs` | test: `luau/tests/runtime/language.rs` |
| Motor | kısmi | `joints/motor.rs` | kendi kodu yok: `Weld` kısıtı (`physics.toml` eşlemesi); `joints.rs` içindeki "Motor" `ActuatorType` öğesidir, sınıf değil | test yok |
| Motor6D | çalışıyor | `joints/motor6d.rs` | kendi kodu yok: `JointInstance` yolu (`luau/joints.rs`, `physics/joints/weld.rs`); blok karakter yalnız örnek oluşturur | test: `studio/panels/properties/reflected_tests.rs` |
| Mouse | kısmi | `players/mouse.rs` | `luau/gameplay/user_input_service/mouse.rs` | test yok; kod: `luau/gameplay/user_input_service/mouse.rs` |
| NoCollisionConstraint | çalışıyor | `joints/no_collision_constraint.rs` | `physics/no_collision_constraint.rs` | test: `physics/tests/query_sync.rs` |
| NumberValue | bağımlılık | `scripting/number_value.rs` | — | şablon, fizik, ekleme veya test bağımlılığı |
| Object | bağımlılık | `base/object.rs` | — | üst sınıf |
| ObjectValue | bağımlılık | `scripting/object_value.rs` | — | test: `studio/tree_ops/tests.rs` |
| PVInstance | kısmi | `parts/pv_instance.rs` | `luau/api/pv_instance.rs` | API 2/2; test yok; kod: `luau/api/pv_instance.rs` |
| Part | çalışıyor | `parts/part.rs` | `dom/block_character.rs`, `dom/character.rs`, `studio/bench/profile.rs` | test: `dom/datamodel/tests.rs` |
| PhysicsService | çalışıyor | `services/physics_service.rs` | `luau/api/physics_service.rs` | API 8/8; test: `luau/tests/runtime/physics.rs` |
| Player | çalışıyor | `players/player.rs` | `luau/gameplay/players/player.rs`, `luau/gameplay/players.rs`, `luau/gameplay/tool.rs` | test: `studio/panels/properties/reflected_tests.rs` |
| PlayerGui | kısmi | `players/player_gui.rs` | `luau/gameplay/players/player_gui.rs`, `luau/gameplay/players/starter_refill.rs` | Karaktersiz katılım, kalıcı ekranlar · `runtime/tests/starters.rs`, `runtime/tests/character/starter_character.rs` |
| PlayerMouse | kısmi | `players/player_mouse.rs` | kendi kodu yok: `Mouse` üyelerini kullanır (`user_input_service/mouse.rs`); yalnız örnek oluşturulur | test yok |
| PlayerScripts | çalışıyor | `players/player_scripts.rs` | `luau/gameplay/players/player_scripts.rs` | test: `luau/tests/runtime/player.rs` |
| Players | çalışıyor | `services/players.rs` | `luau/gameplay/players.rs`, `luau/gameplay/players/player.rs`, `luau/gameplay/tool.rs` | test: `physics/groups.rs` |
| PostEffect | bağımlılık | `effects/post_effect.rs` | — | üst sınıf |
| PrismaticConstraint | kısmi | `joints/prismatic_constraint.rs` | `physics/joints/prismatic_constraint.rs` | test: `physics/tests/constraints.rs` |
| ProximityPrompt | kısmi | `interaction/proximity_prompt.rs` | `luau/gameplay/user_input_service/proximity_prompt.rs` | `proximity_prompt/target.rs` hiyerarşi önbelleği, görüş, kamera izdüşümü ve Exclusivity. `proximity_prompt.rs` görünür listeyi, tuşları ve basılı tutma olaylarını yönetir. Testler `runtime/tests/character/proximity_prompt.rs` |
| ReplicatedFirst | bağımlılık | `services/replicated_first.rs` | — | varsayılan servis |
| ReplicatedStorage | bağımlılık | `services/replicated_storage.rs` | — | test: `luau/tests/runtime/language.rs` |
| RigidConstraint | çalışıyor | `joints/rigid_constraint.rs` | `luau/joints/rigid_constraint.rs` | test: `runtime/tests/grip.rs` |
| RodConstraint | kısmi | `joints/rod_constraint.rs` | `physics/joints/rod_constraint.rs` | test: `physics/tests/constraints.rs` |
| RopeConstraint | çalışıyor | `joints/rope_constraint.rs` | `physics/joints/rope_constraint.rs`, `studio/actions/model.rs` | test: `physics/tests/constraints.rs` |
| RunService | kısmi | `services/run_service.rs` | `luau/api/run_service.rs`, `luau/api/run_service/render_step.rs`, `luau/runtime/frame.rs`, `luau/gameplay/motion.rs` | API 11/20 · `luau/tests/budget.rs`, `luau/tests/runtime/{physics,scheduling,signals}.rs`. Aynı karede kaldırılan bağlantı atlanır. Yeni bağlantı sonraki karede çalışır. |
| ScreenGui | çalışıyor | `gui/screen_gui.rs` | `dom/gui/screen_gui.rs`, `studio/tree_ops/insert.rs` | test: `dom/gui/tests.rs` |
| Script | çalışıyor | `scripting/script.rs` | `luau/gameplay/base_script.rs`, `studio/snapshot/setup.rs` | test: `luau/tests/diagnostics.rs` |
| ScrollingFrame | doğrulanacak | `gui/scrolling_frame.rs` | `dom/gui/scrolling_frame.rs` tuval ve pencereyi hesaplar. `Scroll::thumbs` sağ ve sol çubukların geometrisini `dom/gui/drag.rs` ve `render/gui/scrolling_frame.rs` için üretir. | test: `dom/gui/tests.rs` |
| ServerScriptService | bağımlılık | `services/server_script_service.rs` | — | test: `luau/tests/diagnostics.rs` |
| ServerStorage | bağımlılık | `services/server_storage.rs` | — | varsayılan servis |
| ServiceProvider | kısmi | `services/service_provider.rs` | `luau/api/service_provider.rs` | API 2/2; test yok; kod: `luau/api/service_provider.rs` |
| Sky | bağımlılık | `effects/sky.rs` | — | test: `project/templates.rs` |
| SlidingBallConstraint | bağımlılık | `joints/sliding_ball_constraint.rs` | — | üst sınıf |
| Snap | bağımlılık | `joints/snap.rs` | — | şablon, fizik, ekleme veya test bağımlılığı |
| SoundService | bağımlılık | `services/sound_service.rs` | — | varsayılan servis |
| SpawnLocation | çalışıyor | `parts/spawn_location.rs` | `luau/gameplay/players/spawn_location.rs` | test: `project/templates.rs` |
| SpringConstraint | kısmi | `joints/spring_constraint.rs` | Kuvvet sınırı `physics/joints/spring_constraint.rs`, bağlantı uzaklığı `dom/attachment.rs` ve `dom/virtual_props.rs` | test: `physics/tests/constraints.rs` |
| StarterCharacterScripts | çalışıyor | `players/starter_character_scripts.rs` | kendi kodu yok: ortak kopyalama ile karaktere aktarılır (`players/player.rs`) | test: `studio/panels/properties/reflected_tests.rs` |
| StarterGui | çalışıyor | `services/starter_gui.rs` | kendi kodu yok: `PlayerGui` yenilemesinin kaynağı (`players/starter_refill.rs`); ekran toplama `ScreenGui` kodunda | test: `dom/gui/tests.rs` |
| StarterPack | kısmi | `services/starter_pack.rs` | kendi kodu yok: `Backpack` yenilemesinin kaynağı (`players/starter_refill.rs`) | test yok |
| StarterPlayer | çalışıyor | `services/starter_player.rs` | `luau/gameplay/starter_player.rs`, `luau/gameplay/motion.rs`, `luau/gameplay/players/player.rs` | test: `dom/datamodel/tests.rs` |
| StarterPlayerScripts | çalışıyor | `players/starter_player_scripts.rs` | kendi kodu yok: ortak kopyalama ile `PlayerScripts`e aktarılır (`players/player_scripts.rs`) | test: `studio/panels/properties/reflected_tests.rs` |
| StringValue | bağımlılık | `scripting/string_value.rs` | — | şablon, fizik, ekleme veya test bağımlılığı |
| SunRaysEffect | kısmi | `effects/sun_rays_effect.rs` | `render/post_effect.rs`, `render/gpu/shaders/post.wgsl` | test: `render/tests/gpu_render/atmosphere.rs` |
| SurfaceAppearance | kısmi | `effects/surface_appearance.rs` | `render/surface_appearance.rs`, `render/gpu/skin/material.rs` | test `render/tests/gpu_skinned.rs` |
| Team | çalışıyor | `players/team.rs` | `dom/datamodel/team.rs`, `luau/api/teams.rs` | `luau/tests/runtime/teams.rs` |
| Teams | çalışıyor | `services/teams.rs` | `luau/api/teams.rs`, `dom/datamodel/team.rs` ve `luau/gameplay/players/player.rs` | `GetTeams`, `RebalanceTeams`, katılımda takım seçimi |
| Terrain | bağımlılık | `parts/terrain.rs` | Parça süzgeçlerinde tanınıyor. Voksel işlevi yok. | test `dom/virtual_props.rs` |
| TextBox | kısmi | `gui/text_box.rs` | `runtime/play/text_box.rs` (odak ve yazı girişi); metin ve PlaceholderText çizimi `render/gui/text_label.rs` | test: `runtime/play/input/tests.rs`, `render/gui/tests.rs` |
| TextButton | çalışıyor | `gui/text_button.rs` | kendi kodu yok: metin çizimi `render/gui/text_label.rs`, tıklama `GuiButton` | test: `runtime/play/input/tests.rs` |
| TextLabel | kısmi | `gui/text_label.rs` | `render/gui/text_label.rs`, `render/gui/mod.rs`, `studio/tree_ops/insert.rs` | test yok; kod: `render/gui/text_label.rs` |
| Texture | çalışıyor | `effects/texture.rs` | `render/decal.rs` (üst sınıf `Decal`) | test: `project/templates.rs` |
| Tool | kısmi | `parts/tool.rs` | `luau/gameplay/tool.rs`, `luau/joints/tool.rs` | test yok; kod: `luau/gameplay/tool.rs` |
| TriangleMeshPart | bağımlılık | `parts/triangle_mesh_part.rs` | — | üst sınıf |
| UIBase | bağımlılık | `gui/ui_base.rs` | — | üst sınıf |
| UIComponent | bağımlılık | `gui/ui_component.rs` | — | üst sınıf |
| UICorner | çalışıyor | `gui/ui_corner.rs` | `dom/gui/ui_corner.rs`, `dom/datamodel/properties.rs` | test: `dom/gui/tests.rs` |
| UIFlexItem | çalışıyor | `gui/ui_flex_item.rs` | `dom/gui/layouts/ui_flex_item.rs` | test: `dom/tests/gui_layouts.rs` |
| UIGridLayout | çalışıyor | `gui/ui_grid_layout.rs` | `dom/gui/layouts/ui_grid_layout.rs`, `dom/gui/mod.rs`, `dom/gui/publish.rs` | test: `dom/tests/gui_layouts.rs` |
| UIGridStyleLayout | bağımlılık | `gui/ui_grid_style_layout.rs` | — | üst sınıf |
| UILayout | bağımlılık | `gui/ui_layout.rs` | — | üst sınıf |
| UIListLayout | çalışıyor | `gui/ui_list_layout.rs` | `dom/gui/layouts/ui_list_layout.rs`, `dom/gui/mod.rs`, `dom/gui/publish.rs` | test: `dom/gui/tests.rs` |
| UIPadding | kısmi | `gui/ui_padding.rs` | `dom/gui/ui_padding.rs` | test yok; kod: `dom/gui/ui_padding.rs` |
| UserInputService | çalışıyor | `services/user_input_service.rs` | `luau/gameplay/user_input_service.rs` | test: `runtime/play/input/tests.rs` |
| ValueBase | bağımlılık | `scripting/value_base.rs` | — | üst sınıf |
| WedgePart | çalışıyor | `parts/wedge_part.rs` | `render/wedge_part.rs`, `physics/wedge_part.rs` | test: `studio/panels/explorer/insert_popup.rs` |
| Weld | çalışıyor | `joints/weld.rs` | `physics/joints/weld.rs`, `luau/joints.rs` | test: `physics/tests/query_sync.rs` |
| WeldConstraint | çalışıyor | `joints/weld_constraint.rs` | `physics/joints/weld_constraint.rs`, `studio/actions/model.rs` | test: `physics/tests/constraints.rs` |
| Workspace | kısmi | `services/workspace.rs` | `luau/api/workspace.rs`, `luau/api/base_part.rs`, `dom/virtual_props.rs` | API 5/12; test: `dom/datamodel/tests.rs` |
| WorldRoot | kısmi | `parts/world_root.rs` | `luau/api/world_root.rs`, `luau/api/world_root/sweep_capsule.rs`, `luau/api/physics_service.rs` | Sentez SweepCapsule sorgusu ve filtreleri · `luau/tests/runtime/physics.rs`, `docs/CHARACTER.md` |

- `sentez-render/src/mesh_stream.rs` loads project models for live viewports. Cache budgets and polling intervals live in `data/config/engine/mesh_cache.toml`.

- `sentez-render/src/pick/tree.rs` builds the shared rigid mesh triangle hierarchy during model import.

- `sentez-types/src/timing.rs` reads the headless host rate from `data/config/engine/timing.toml`. Studio distance fields are configured in `data/config/engine/units.toml`.

- `.github/workflows/scene-profile.yml` compares warmed Studio benchmarks on one runner and captures `snapshot/joint_capture.rs` with the GPU integration suite.

- `sentez-render/src/gpu/skin/geometry.rs` splits large indexed geometry at triangle boundaries for the current GPU. Mesh units are configurable in `engine/units.toml` for unitless formats.

- `dom/datamodel/properties.rs` batches simulation writeback in `write_motion`. `physics/queries.rs` refreshes the query index on demand after movement or structural changes.

- `render/scene/constraint.rs` builds visible rope, rod and spring segments. `studio/scene_update.rs` hashes each segment independently. Regression coverage lives in `render/scene/constraint/tests.rs`.
- `render/scene/constraint/rope.rs` computes catenary points and vertical tails. `data/config/engine/constraint_geometry.toml` controls rope and spring sampling.
- `render/mesh_part/collision.rs` remaps oversized precise meshes using `collision_grids` in `data/config/engine/mesh_cache.toml`. Edge pairing tests live in `render/mesh_part/collision/tests.rs`.
- `physics/src/joints/{rope_constraint,rod_constraint}.rs` define winch tension, rebound and cone limits. `physics/src/world/link_impulse.rs` applies them at attachment points each fixed step. Tests live in `physics/tests/constraints.rs`.
- `sentez-physics/src/joints/axis_drive.rs` applies limits, motors and servos. Hinge and prismatic readers supply the angular and linear settings respectively. Cylinders use both. Velocity gain lives in `data/config/engine/physics.toml`.
- `sentez-dom/src/attachment.rs` computes signed angle and slide position from live attachment frames. `sentez-physics/src/world/joint_sync.rs` tracks active drives for fixed-step velocity updates.
