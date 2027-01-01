# Özellik destek tablosu

Bu ilk tablo [49ab12f](https://github.com/solidsoldi/lele/tree/49ab12f) kaynak incelemesini kapsar. [Sınıf bildirimleri](classes.md) tek başına çalışma kanıtı değildir. Sıra kodları [iş planına](../ROADMAP.md) gider.

**Kısmi** uygulanmış davranışla birlikte bilinen bir eksik olduğunu, **açık** ilgili bağlantının kaynakta bulunamadığını, **doğrulanacak** uygulamanın bulunduğunu gösterir. **Doğrulandı** yazmak için ilgili test, Actions sonucu ve sınırları ekle. Durum yalnız satırdaki davranış için geçerlidir.

| İş | Özellik | Durum | Mevcut davranış | Açık kontrol |
|---|---|---|---|---|
| F1–F2 | RopeConstraint | Doğrulanacak | CurrentDistance, sarkma, vinç hedefi, hız ve kuvvet sınırı, gerilmede geri sekme | [Çekiş ve sekme testleri](../../crates/sentez-physics/tests/constraints.rs), görsel doğrulama |
| F1–F2 | RodConstraint | Doğrulanacak | Düz çubuk, iki yönlü mesafe sınırı ve iki uçta açı düzeltmesi | [Sıkışma ve salınım testleri](../../crates/sentez-physics/tests/constraints.rs), hareketli iki uç ve görsel doğrulama |
| F1–F2 | SpringConstraint | Kısmi | Spiral çizimi ve [kuvvet sınırı testleri](../../crates/sentez-physics/tests/constraints.rs) | Görsel doğrulama ve sınırların Actions sonucu |
| F2 | BallSocketConstraint | Doğrulanacak | Açısal sürtünme, koni ve burulma sınırlarında geri sekme | [Çalışırken tork değişimi ve ters sınırlar](../../crates/sentez-physics/tests/constraints.rs) |
| F2 | HingeConstraint ve PrismaticConstraint | Doğrulanacak | [Motor ivmesi, servo hızı ve limitte geri sekme](../../crates/sentez-physics/src/joints/axis_drive.rs) | İki yönde geri sekme ve yük altında doğrulama |
| F2 | CylindricalConstraint | Doğrulanacak | Kayma ekseninden bağımsız eğimli dönüş, AngularRestitution | [Eğim değişimi, geri sekme ve hareketli çubuk testleri](../../crates/sentez-physics/tests/constraints.rs) |
| F3 | MeshPart | Doğrulanacak | [Kademeli sadeleştirme ve Luau kütle merkezi](../../crates/sentez-runtime/tests/mesh_part.rs), [önbellek ve atalet](../../crates/sentez-physics/src/mesh_part/tests.rs) | Actions ve büyük sahne profili. Izgara ince boşlukları daraltabilir. Bütçeye uyan kapalı yüzey üretilemezse tek dışbükey gövde denenir. Kütle seçilen çarpışma geometrisine bağlıdır. |
| U1 | GuiObject | Doğrulanacak | [SizeConstraint ve AnchorPoint](../../crates/sentez-dom/src/gui/gui_object.rs), içerik alanına göre sürükleme ve birim dönüşümü | [Farklı ekran boyutları](../../crates/sentez-dom/src/gui/tests.rs) ve [kenar sabitleme](../../crates/sentez-studio/src/viewport/gui_edit/tests.rs) |
| U1 | ScrollingFrame | Doğrulanacak | [Otomatik tuval, yön, sol/sağ çubuk yerleşimi, ortak çizim ve sürükleme alanı, iç içe kaydırma](../../crates/sentez-dom/src/gui/scrolling_frame.rs), AbsoluteCanvasSize ve AbsoluteWindowSize | [Yerleşim testleri](../../crates/sentez-dom/src/gui/tests.rs) ve farklı ekranlarda görsel kontrol |
| U2 | GUI katmanları | Doğrulanacak | DisplayOrder eşitliğinde son etkinleştirilen ekran önde. Düğme, metin odağı ve kaydırma aynı kırpma alanını kullanır. | [Katman ve kaydırma](../../crates/sentez-dom/src/gui/tests.rs), [etkin panel ve tıklama](../../crates/sentez-runtime/src/play/input/tests.rs) |
| U2 | CanvasGroup | Kısmi | [GPU katmanları](../../crates/sentez-render/src/gui/canvas_gpu.rs) Studio ve Player içinde ardışık alt ağaçların metin, panel ve yüklü görsellerini birleştirir. Renk ve saydamlık her katmanda bir kez uygulanır. | Ayrık çizim sırası, GPU sınırları ve henüz yüklenen görseller yazılım yoluna dönebilir. Aktif metin editörü ayrı çizilir. Sınırlar `data/config/engine/canvas_gpu.toml` içindedir. |
| U2 | TextLabel, TextButton ve TextBox | Kısmi | [Ölçüm](../../crates/sentez-render/src/gui/text_layout.rs) gizli öğeler dahil Studio, Play ve CLI yerleşiminde çalışır. Odakta kaynak metin gösterilir. RichText vurgu, büyük/küçük harf, smallcaps, yorum, renk, boyut, ağırlık, saydamlık ve konturu destekler. | Proje yazı tiplerinde `Title.ttf` veya `Title-Regular.ttf` için `Title-Bold.ttf` seçilir. Eşleşme yoksa kalınlık yaklaşık çizilir. Round, Bevel ve Miter konturları sekiz örnekle yaklaşık çizilir. |
| U2 | FontFace | Kısmi | [Yerel TTF ve OTF dosyaları](../ASSETS.md) Properties, çizim, ölçüm ve metin alanında kullanılabilir. | Değerler metin olarak saklanır. Yerleşik aileler stil eşlemesi kullanır. Luau Font nesnesi ve canlı dosya yenileme açık. |
| U2 | AutomaticSize, UIListLayout ve UIGridLayout | Kısmi | [İçerik ölçümü](../../crates/sentez-dom/src/gui/automatic_size.rs) görünür çocuklar, metin ve iç boşlukları kullanır. Boyut ve oran kısıtları hücre veya öğeye uygulanır. | Yüzdeli iç boşluk son boyuta göre çözülür. Çocuk boyutuna bağlı döngüsel ölçüler ve iç içe flex yerleşimleri farklı çözünürlüklerde doğrulanacak. |
| U2 | UITextSizeConstraint | Doğrulanacak | Sabit ve ölçekli temel yazı tipi ile düzenleme alanı aynı alt ve üst sınırı kullanır. | [Gizli metin, odak ve boyut testleri](../../crates/sentez-render/src/gui/text_layout/tests.rs) için Actions sonucu. |
| K1 | Humanoid.EvaluateStateMachine | Kısmi | Otomatik hareket kapalıyken elle seçilen durum korunur. Durum olayları çıkış ve giriş sırasıyla gönderilir. [Durum testleri](../../crates/sentez-runtime/tests/character/humanoid.rs) | Sürekli hız değişimi ve NPC hareketi |
| K1 | Kamera engelleri | Kısmi | Klasik ve omuz kamerası aynı küresel taramayı kullanır. [Kenar testi](../../crates/sentez-runtime/tests/character/controls.rs) | Başlangıçta duvarla kesişen kamera hedefi |
| K1 | Humanoid.FloorMaterial | Kısmi | Oyuncu denetleyicisi temas edilen parçanın malzemesini izler. Zıplamada ve kenardan düşüşte Air değerine döner. [Hareket testleri](../../crates/sentez-luau/tests/runtime/player.rs) | NPC ve Terrain temasları |
| K2 | Teams | Kısmi | Katılımda en az üyeli otomatik takım seçilir. Eşitlikte servis sırası geçerlidir. Yeniden doğuşta takım ve tarafsızlık korunur. [Takım testleri](../../crates/sentez-luau/tests/runtime/teams.rs) | Aynı TeamColor için ilk takım geçerli. |
| E1 | ProximityPrompt | Kısmi | [BasePart, Model, Attachment, görüş ve en yakın klavye hedefi, InputHoldBegin/End ve süreli tetikleme](../../crates/sentez-luau/src/gameplay/user_input_service/proximity_prompt.rs) | Varsayılan panel, tıklama, ilerleme, GamepadKeyCode, Exclusivity, PromptShown ve PromptHidden desteklenir. Fiziksel kontrolcü bağlantısı açık. |
| E1 | ClickDetector | Kısmi | [Parça ve üst nesnelerde sol ve sağ tık, hareket ve odak kaybında hover](../../crates/sentez-luau/src/gameplay/user_input_service/click_detector.rs) | Yerel CursorIcon, CursorIconContent ve sabit fare altında hedef takibi var. |
| R1 | SurfaceAppearance | Kısmi | ColorMap, NormalMap, RoughnessMap ve MetalnessMap için ContentId boşsa Content kullanılır. | AlphaMode ve emissive kanalları açık. |
| R1 | ForceField | Kısmi | TakeDamage koruması ve Visible ile yönetilen yarı saydam küre. Model ve BasePart hareketini izler. | Parıltı animasyonu ve büyük karakter boyutları |
| R1 | BasePart.CastShadow | Kısmi | CPU üçgenleri, GPU parçaları ve mesh gölge geçişleri nesne ayarını izler. | CPU mesh gölgeleri yaklaşık geometri kullanır. |
| R1 | MeshPart.DoubleSided | Kısmi | GPU renk, gölge ve seçim geçişlerinde tek veya çift yüz seçimi. [Piksel testi](../../crates/sentez-render/tests/gpu_skinned.rs) | CPU yaklaşık geometri kullanır. |
| R2 | Lighting | Kısmi | [Brightness, ClockTime, GlobalShadows, EnvironmentDiffuseScale, EnvironmentSpecularScale (GPU) ve ExposureCompensation](../../crates/sentez-render/src/lighting.rs) | OutdoorAmbient, FogStart ve FogEnd |
| R2 | Sky | Açık | Varsayılan gökyüzü | Özel Skybox yüzleri ve StarCount |
| R2 | Atmosphere | Kısmi | [Motor kalite ayarları](../../data/config/engine/render_quality.toml) | Sahne nesnesinden canlı ayar |
| R2 | BloomEffect ve DepthOfFieldEffect | Kısmi | [Lighting altındaki etkin efektler, Medium ve üstü GPU](../../crates/sentez-render/src/post_effect.rs) | Kamera altındaki efektler ve saydam yüzey derinliği |
| R2 | SunRaysEffect | Açık | Sınıf tanımlı | Görüntüye etkisi |
| L1 | CollectionService | Doğrulanacak | Canlı takip ve sorgu filtreleri | Silme ve yeniden bağlanma |

## F1 görsel regresyon senaryosu

[Sahne testleri](../../crates/sentez-render/src/scene/constraint/tests.rs) henüz Actions üzerinde doğrulanmadı. [Rustudio referansında](https://github.com/rustudio-org/rustudio/blob/30edc2b795bd36e5efc0525c39bf0528ac579e07/crates/rustudio-render/src/effects_constraints.rs) olduğu gibi Visible, Enabled değerinden bağımsızdır. Studio yeni bağlantıları görünür ekler. Gevşek ip zincir eğrisiyle çizilir. Dik konumda ip aşağı sarkar ve geri döner. Yay çizimi 100 sarıma kadar desteklenir. Silindir parçalarının yüksek sarım sayılarındaki maliyeti henüz ölçülmedi.

1. Sabit iki parçanın Attachment uçlarını 6 stud ayır. Uzunluğu 10 olan görünür bir RopeConstraint bağla. Edit ve Play görüntülerinde orta nokta uçların altında olmalı.
2. Aralığı 10 stud yap. İp düzleşmeli. Kamerayı döndürünce uçlar bağlantı noktalarından ayrılmamalı.
3. Visible kapalıyken ip kaybolmalı, CurrentDistance değişmemeli. Tekrar açıp bir ucu kaldırınca çizim kaybolmalı ve sonraki kare hata vermemeli.
