# Sentez bugün neleri yapabiliyor?

[İş sırası](ROADMAP.md) · [Eski fark listesi](archive/GAPS.md) · [Arayüz gözlemleri](UI-PARITY.md)

Bu tablo [76ce8d11](https://github.com/sentezistan/engine/commit/76ce8d111e23ab8cd79afd9c0fe1c2218c8e0495) kaynak koduna dayanır. Test bağlantıları kapsamı gösterir. Pencereli kullanım ve fiziksel GPU performansı bu incelemede ölçülmedi.

| Kullanıcı işi | Mevcut dayanak | Açık kalan doğrulama |
|---|---|---|
| Sahne düzenlemek ve Play'e geçmek | [Oturum](../crates/sentez-studio/src/session/play.rs) modeli kopyalıyor ve Stop'ta geri yüklüyor. [Belgeler](../crates/sentez-studio/src/dock/documents.rs) ayrı düzenleme durumu taşıyor. | Son tuş, odağın kaybı, beklenmedik duruş ve tekrar Play zinciri (S1–S2). |
| Projeyi kaydedip açmak | [Yazıcı](../crates/sentez-project/src/place/serialize.rs) ve [Studio koruması](../crates/sentez-studio/src/session/persistence.rs) kayıpsız içerikle riskli durumları ayırıyor. [Testler](../crates/sentez-studio/src/template_picker.rs) üzerine yazmayı ve engellemeyi kapsıyor. | Çapraz referanslar, başarısız yazma ve kurtarma kopyası (S3). |
| Karakteri hareket ettirmek ve animasyon oynatmak | [Karakter testleri](../crates/sentez-runtime/tests/character.rs), [Animator kayıtları](../crates/sentez-luau/src/api/animation.rs) ve [Animate testleri](../crates/sentez-runtime/tests/animate.rs) mevcut. | Kontrol noktası, yeniden doğma ve GUI sayacını aynı örnekte sınamak (D1). |
| Oyun arayüzü oluşturmak | [GUI şeması](../crates/sentez-reflection/src/classes/gui.rs) ve [StarterGui kopyalama](../crates/sentez-luau/src/gameplay/players.rs) var. [Yerleşim](../crates/sentez-dom/src/gui.rs) ve [çizim](../crates/sentez-render/src/gui.rs) `Frame`, `TextLabel` ve `TextButton` için ortak. Linux başsız testinde [sayaç](../examples/button-counter/game.snplace) iki istemcide de arttı. Birincil fare düğmesi üstteki etkin TextButton üzerinde basılıp aynı düğmede bırakılınca `MouseButton1Click` ve `Activated` birer kez gelir. | Windows ve gerçek pencere kontrolü açık. G3 için gerçek pencerede panel eşleşmesi, diğer giriş türleri ve G4 açık. `AbsolutePosition` ve `AbsoluteSize` betiklere henüz yazılmıyor. |
| Studio içinde GUI düzenlemek | [Düzenleme](../crates/sentez-studio/src/viewport/gui_edit.rs) tek Frame, TextLabel veya TextButton için konum ve boyut ofsetlerini değiştirir. Escape önizlemeyi iptal eder. | Gerçek pencerede odak geçişleri ve panel eşleşmesi açık. Döndürülmüş ve çoklu seçim kapsam dışı. |
| Yerel görsel kullanmak | [Dosya tarama ve doğrulama](../crates/sentez-studio/src/panels/assets/files.rs) ile [tarayıcı](../crates/sentez-studio/src/panels/assets/browser.rs) mevcut. | Proje taşındıktan sonra runtime içinde aynı görseli yükleme (A1). WAV doğrulama ses oynatmayı kanıtlamaz. |
| Büyük sahnede çalışmak | [GPU viewport](../crates/sentez-studio/src/gpu_viewport.rs), [sahne güncelleme](../crates/sentez-studio/src/scene_update.rs) ve [performans kayıtları](PERF.md) var. | Gerçek cihazda düzenleyici, kamera ve Play ölçümlerini ayırmak (D2). |
| Bağımsız oyun çalıştırmak | [CLI](../crates/sentez-cli/src/main.rs) sahne dosyasını [oynatıcıya ekliyor](../crates/sentez-project/src/pack.rs). [Player](../crates/sentez-player/src/lib.rs) egui çizim yolunu kullanıyor. | Harici dosyaların taşınması ve Studio ile görüntü eşitliği dağıtım aşamasına ertelendi. |

## Ölçümleri yorumlama

- [API kapsamı](../crates/sentez-luau/src/api/coverage.rs) işlev kayıtlarını ölçer. Özellik, olay, görünüm ve oyun davranışı ayrıca sınanır. Eski M0 oranı güncel durum için kullanılmaz.
- Bu revizyonda gömülü değer denetimi Studio için sıfır, çalışma alanı için 416 bulgu kaydetti. Bunlar [teknik borç kayıtlarıdır](../data/config/audit_baseline.toml). Oyun motorunun tamamlanma yüzdesini göstermez.
- Bir işi kapatırken gözlenen davranışı, test yolunu ve doğrulanmayan ortamı yaz. Yeni görevleri [yol haritasına](ROADMAP.md) ekle.
