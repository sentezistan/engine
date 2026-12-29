# Sentez bugün neleri yapabiliyor?

[İş sırası](ROADMAP.md) · [Eski fark listesi](archive/GAPS.md) · [Arayüz gözlemleri](UI-PARITY.md)

İlk inceleme [76ce8d11](https://github.com/solidsoldi/lele/commit/76ce8d111e23ab8cd79afd9c0fe1c2218c8e0495) kaynak koduna dayanır. Test bağlantıları kapsamı gösterir. Pencereli kullanım ve fiziksel GPU performansı bu incelemede ölçülmedi.

| Kullanıcı işi | Mevcut dayanak | Açık kalan doğrulama |
|---|---|---|
| Sahne düzenlemek ve Play'e geçmek | [Oturum](../crates/sentez-studio/src/session/play.rs) modeli kopyalıyor ve Stop'ta geri yüklüyor. [Belgeler](../crates/sentez-studio/src/dock/documents.rs) ayrı düzenleme durumu taşıyor. | Son tuş, odağın kaybı, beklenmedik duruş ve tekrar Play zinciri (S1–S2). |
| Projeyi kaydedip açmak | [Yazıcı](../crates/sentez-project/src/place/serialize.rs) ve [Studio koruması](../crates/sentez-studio/src/session/persistence.rs) kayıpsız içerikle riskli durumları ayırıyor. [Testler](../crates/sentez-studio/src/template_picker.rs) üzerine yazmayı ve engellemeyi kapsıyor. | Çapraz referanslar, başarısız yazma ve kurtarma kopyası (S3). |
| Karakteri hareket ettirmek ve animasyon oynatmak | [Karakter testleri](../crates/sentez-runtime/tests/character/main.rs), [Animator kayıtları](../crates/sentez-luau/src/api/animation.rs) ve [Animate testleri](../crates/sentez-runtime/tests/animate.rs) mevcut. | Kontrol noktası, yeniden doğma ve GUI sayacını aynı örnekte sınamak (D1). |
| Oyun arayüzü oluşturmak | [GUI şeması](../crates/sentez-reflection/src/classes/gui/mod.rs) ve [StarterGui kopyalama](../crates/sentez-luau/src/gameplay/players.rs) var. [Yerleşim](../crates/sentez-dom/src/gui/mod.rs) ve [çizim](../crates/sentez-render/src/gui/mod.rs) `Frame`, `TextLabel` ve `TextButton` için ortak. Linux başsız testinde [sayaç](../examples/button-counter/game.snplace) iki istemcide de arttı. Birincil fare düğmesi üstteki etkin TextButton üzerinde basılıp aynı düğmede bırakılınca `MouseButton1Click` ve `Activated` birer kez gelir. | Windows başsız giriş ve yerleşim testleri geçti. `AbsolutePosition` ve `AbsoluteSize` gizli öğeler için de güncellenir. İki GUI kökü arasında taşıma ve gerçek pencere kontrolü açık. |
| Studio içinde GUI düzenlemek | [Düzenleme](../crates/sentez-studio/src/viewport/gui_edit.rs) tekli ve çoklu seçimde taşıma ve boyutlandırma sunar. Kök cetvelleri tüm viewport alanını ölçer. Escape önizlemeyi iptal eder. | Gerçek pencerede odak geçişleri ve panel eşleşmesi açık. Döndürülmüş öğeler için doğrulama açık. |
| Yerel görsel kullanmak | [Dosya tarama ve doğrulama](../crates/sentez-studio/src/panels/assets/files.rs) ile [tarayıcı](../crates/sentez-studio/src/panels/assets/browser.rs) mevcut. | Proje taşındıktan sonra runtime içinde aynı görseli yükleme (A1). WAV doğrulama ses oynatmayı kanıtlamaz. |
| Model malzemesini incelemek | Properties renk, normal ve birleşik metal/pürüzlülük haritalarının sıra ve boyutunu gösterir. GPU yolunda SurfaceAppearance ile ayrı kanal değiştirilebilir. | Farklı kanallarda eşzamanlı birden çok UV kümesi, emissive ve alfa modları açık. [Karşılaştırma](comparison/README.md) |
| Büyük sahnede çalışmak | [GPU viewport](../crates/sentez-studio/src/gpu_viewport.rs), [sahne güncelleme](../crates/sentez-studio/src/scene_update.rs) ve [performans kayıtları](PERF.md) var. | Gerçek cihazda düzenleyici, kamera ve Play ölçümlerini ayırmak (D2). |
| Bağımsız oyun çalıştırmak | [CLI](../crates/sentez-cli/src/main.rs) sahne dosyasını [oynatıcıya ekliyor](../crates/sentez-project/src/pack.rs). [Player](../crates/sentez-player/src/lib.rs) egui çizim yolunu kullanıyor. | Harici dosyaların taşınması ve Studio ile görüntü eşitliği dağıtım aşamasına ertelendi. |

## Ölçümleri yorumlama

- [API kapsamı](../crates/sentez-luau/src/api/coverage.rs) işlev kayıtlarını ölçer. Özellik, olay, görünüm ve oyun davranışı ayrıca sınanır. Eski M0 oranı güncel durum için kullanılmaz.
- Bu revizyonda gömülü değer denetimi Studio için sıfır, çalışma alanı için 416 bulgu kaydetti. Bunlar [teknik borç kayıtlarıdır](../data/config/audit_baseline.toml). Oyun motorunun tamamlanma yüzdesini göstermez.
- Bir işi kapatırken gözlenen davranışı, test yolunu ve doğrulanmayan ortamı yaz. Yeni görevleri [yol haritasına](ROADMAP.md) ekle.

## İlke denetimi (52b4b4b üzerinde)

Audit bütçesi 400 ihlal / 63 dosya (render 193, luau 74, physics 43, import 33, project 24, diğer 33).

| Kimlik | Yer | Neden aykırı / Roblox | Plan |
|---|---|---|---|
| IL-01 (kritik) | sentez-dom/src/character.rs `skinned_mesh`; render character.rs/decal.rs/scene.rs; studio editing.rs | Yalnız hazır karakter MeshId'si iskeletli çizilir. Roblox kemikli her MeshPart'ı çizer. | Dosyadaki skin verisine göre her MeshPart (görev 1f). **Düzeltildi.** |
| IL-02 | render character.rs `extract` | Mesh saydamlığı modelin PrimaryPart'ının LocalTransparencyModifier'ından okunur. Roblox'ta değer parça başınadır. | Yalnız kendi değeri; kamera betiği tüm parçalara yazar. **Düzeltildi.** |
| IL-03 | luau gameplay/players/player.rs `spawn` (eski avatar.rs) | Kullanıcının PrimaryPart'ı "HumanoidRootPart" ile ezilir. | Yalnız boşsa yaz. **Düzeltildi.** |
| IL-04 | luau gameplay/motion.rs `start` | Kontrolcü karakter parçalarının Anchored değerini değiştiriyordu. | **Düzeltildi.** Fizik katmanı `set_controlled` ile modeli izler. Betiğin Anchored değeri korunur (`controlled_parts_keep_script_anchoring`). |
| IL-05 | motion.rs `advance` | Walking/Sprinting/Crouching attribute'ları hızı ve kapsülü gizlice değiştirir. Roblox yalnız WalkSpeed kullanır. | Hız ControlModule'da WalkSpeed ile. **Düzeltildi.** |
| IL-06 | motion.rs `advance` | Aiming/Strafing attribute'u dönüşü kameraya kilitler. Roblox'ta betik AutoRotate/CFrame ile yapar. | Camera betiğine taşı. **Düzeltildi.** |
| IL-07 | dom starters.rs `ensure` | İşaretsiz eski yerde boş kaplara betik/model geri konur. | Studio açarken bir kez görünür geçiş yapar ve yeri işaretler; kayıtlı dosya Save edilene kadar değişmez. **Düzeltildi (Studio).** Headless/Player işaretsiz dosyada uyumluluk eklemesini korur. |
| IL-08 | luau runtime/loading.rs + `current_module` | Eski varsayılan modül kaynağı yerine güncel kaynak sessizce çalıştırılır. | Output uyarısı; kaydedilen kaynak artık değiştirilmeden çalışır. **Düzeltildi.** |
| IL-09 | dom block_character.rs (eski avatar.rs `primitive`) | Blok karakter modeli Rust'ta kurulur. | Düzenlenebilir StarterCharacter modeli olmalı. **Düzeltildi** (Explorer "Use Block StarterCharacter"; `RigType` artık okunmuyor). |
| IL-10 | gameplay.rs + data/gameplay/bootstrap.luau | Kamera projeksiyon metotları özel başlangıç betiğiyle takılır. | Motor API'sine taşı. **Düzeltildi** (`api/camera.rs`, başlangıç betiği silindi). |
| IL-11 | runtime play/camera.rs `game_camera` | FOV sınırı Rust'ta sabit. | camera.toml'dan oku. **Düzeltildi.** |
| IL-12 | movement.toml `default_preset` | Varsayılan his Roblox değil (tps_shoulder). | roblox_classic. **Düzeltildi.** |

İhlal sayılmayanlar: Humanoid durum/hareket hesabı, ClickDetector/ProximityPrompt tetikleme, Starter kaplarının kopyalanması, ayarlanmamış CameraType'ın Custom yapılması (Roblox varsayılanı).

Taranmadı: sentez-physics, sentez-import, sentez-project okuma/yazma, Studio panellerinin çoğu, shader'lar, audit baseline'daki 400 bulgunun tek tek incelemesi.

## TAMAMLANMADI

- Windows'ta ilk Play, ikinci Play ve yeniden doğuşta bildirilen T pozunun nedeni bulunamadı.
- Kutu seçimi eklem sınırlarından yaklaşık bir AABB hesaplıyor. Görünen yüzeyle birebir örtüşme garanti edilmiyor.
- Ekran dışında kalan pencerenin konumunu düzeltme yalnız Windows'ta uygulanıyor. Çok monitörlü gerçek pencere denenmedi.

## Dal temizliği önerisi

- Ana dala alınmış `wip/engine-runtime`, `wip/script-editor` ve `wip/studio-screen-gui` silinebilir.
- `wip/gui-input-began` dalı da arama testlerini içeren `c62ed48` ana dala alındıktan sonra silinebilir.
- `wip/il-04` bir ayrı commit içeriyor. Farkı incelenene kadar koruyun.
