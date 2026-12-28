# Studio iş sırası

[Ürün hedefi](PLAN.md) · [Mevcut yetenekler](GAPS.md) · [Rustudio davranış örnekleri](REFERENCE.md) · [Eski kilometre taşları](archive/ROADMAP.md)

**S1–S3 ve G1–G4 doğrulama aşamasında.** G2 ve G3 için gerçek pencere kontrolü açık. Kutular tüm kabul senaryosu doğrulandığında kapatılır. Geçen davranışı yeniden yazma.

## 1 · Düzenleme ve Play güvenilirliği

| İş | Uygulanan değişiklik ve regresyon testi | Elle kontrol |
|---|---|---|
| S1 | [Son tuş ve iki Play döngüsü](../crates/sentez-studio/src/script_editor/tests.rs), Stop sonrası belge, araç ve ekleme noktası | Odak değiştirmeden Play'e bas, ikinci Stop'ta aynı sekmeye dön. |
| S2 | [Gizlenen viewport](../crates/sentez-studio/src/viewport/camera_input.rs), [F2 ve Escape](../crates/sentez-studio/src/panels/explorer/tests.rs) | Gerçek pencerede sağ tuş basılıyken sekme değiştir, Alt+Tab yap ve Stop'a bas. |
| S3 | [Referans koruması](../crates/sentez-studio/src/session/tests.rs), [zamanlanmış kopya ve açık seçim](../crates/sentez-studio/src/session/autosave.rs) | Kayıtlı projede iki dakika sonra yeniden aç, iki seçeneği dene. İlk kez kaydedilmemiş sahneler kapsam dışı. |

- [ ] **S1 · Play öncesi son değişikliği koru.** Bir betik sekmesinde son satırı değiştirip odağı başka yere taşımadan Play'e bas. Yeni satır ilk çalıştırmada etkili olsun. Stop sonrasında son düzenleme, kaydedilmemiş durum ve seçim geri gelsin. İkinci Play'de olay bağlantıları çoğalmasın. Normal Stop, başlangıç hatası ve süre bütçesi aşımını ayrı sınayarak başla. İlgili yerler [belgeler](../crates/sentez-studio/src/dock/documents.rs), [oturum](../crates/sentez-studio/src/session/play.rs) ve [oturum testleri](../crates/sentez-studio/src/session/tests.rs).
- [ ] **S2 · Giriş sahipliği.** S1 sonrasında sağ tuşla kamerayı döndürürken sekme değiştir, pencere odağını kaybet ve Stop'a bas. Her durumda imleç serbest kalsın. Betik yazarken Delete sahne nesnesini silmesin. Explorer'da F2 tüm adı seçsin, Escape değişikliği iptal etsin. Edit ve Play için aynı olay dizisini sınayarak iki kez işlenen girişi yakala.
- [ ] **S3 · Kaydetme ve kurtarma.** Desteklenmeyen alt ağaç, özellik ve bunlara giden referanslarla bir dosya oluştur. Bilinen bir özelliği değiştir, kaydet ve yeniden aç. Kayıpsız durumda uyarı sürsün. Kaybolacak veri veya başarısız yazma varsa orijinal dosyanın baytları değişmesin. Ardından ayrı kurtarma kopyası, zaman damgası ve açık kullanıcı seçimiyle geri yükleme ekle. [Proje biçimi](PROJECT.md) ve [kaydetme kodu](../crates/sentez-studio/src/session/persistence.rs).

**Geçiş koşulu** · Aynı oturumda düzenle → Play → Stop → geri al → yinele → kaydet → yeniden aç zinciri ikinci kez de aynı sonucu verir. Gerçek pencere odak testi ayrıca kaydedilir.

## 2 · İlk çalışan oyun arayüzü

| Sıra | Beklenen çıktı | Kabul testi |
|---|---|---|
| G1 · S1 sonrası | ScreenGui, Frame ve TextLabel için ebeveyne göre konum, boyut, AnchorPoint, görünürlük, kırpma ve katman sırası | İki pencere boyutunda beklenen dikdörtgenleri sayısal karşılaştır. İç içe kırpılan öğe sınırın dışında çizilmesin. Testler: [yerleşim ve isabet](../crates/sentez-dom/src/gui/mod.rs), [kırpılmış çizim](../crates/sentez-render/src/gui/mod.rs), [Play'de PlayerGui](../crates/sentez-runtime/tests/gui.rs). Ortam: CI, Windows, başsız. Açık: gerçek pencerede gözle kontrol; `Rotation`, `SizeConstraint`, `AutomaticSize`, `TextScaled`, `RichText`, yazı tipi seçimi, kenarlık ve üst çubuk boşluğu uygulanmadı. |
| G2 · G1 + S2 | TextButton, Luau tıklama olayı ve giriş yönlendirme | Üstteki etkin düğme bir kez tetiklensin. Arkadaki dünya aynı basışı almasın. Odağı kaybetmek veya düğmeyi gizlemek basılı durumu temizlesin. Linux başsız [giriş testleri](../crates/sentez-runtime/src/play/input/tests.rs) ve [iki istemcide sayaç](../crates/sentez-studio/src/viewport/parity_tests.rs) geçti. Windows CI ve gerçek pencerede Play → Stop → Play açık. |
| G3 · G2 | Studio içinde GUI seçme, taşıma, boyutlandırma | Sabit kenar kaymasın. Escape başlangıç değerini geri getirsin. Bir sürükleme tek Undo adımı olsun. Properties, Explorer ve çizim eşleşsin. [Seçim ve sürükleme testleri](../crates/sentez-studio/src/viewport/gui_edit.rs) tek öğeyi kapsıyor. Windows ve gerçek pencerede panel eşleşmesi açık. |
| G4 · G2 | UIListLayout, UIPadding ve ScrollingFrame | [Yerleşim](../crates/sentez-dom/tests/gui_layouts.rs) ve [bırakma anında kaydırma](../crates/sentez-runtime/src/play/input/tests.rs) Windows başsız testlerinde geçti. Bir öğeyi iki kök arasında taşımak eski ve yeni görünümü güncellesin. |

Play ve Edit için `layout_and_publish` görünür öğeleri ve gizli nesnelerin geometrisini aynı geçişte hesaplar. Edit önizlemesi ayrı tutulur. [GUI tanımlarını](../crates/sentez-reflection/src/classes/gui/mod.rs) ve [PlayerGui oluşturma akışını](../crates/sentez-luau/src/gameplay/players.rs) kullan. Yerleşim sonuçları çizim ve isabet testinin ortak girdisi olsun. DOM içine egui veya Luau bağımlılığı ekleme. Olayları mevcut sinyal sistemi üzerinden ilet.

## 3 · Yerel içerik ve örnek oyun

- [ ] **A1 · Proje içeriği.** [ImageLabel ve ImageButton](../crates/sentez-render/src/gui/image_label.rs) yerel dosyaları yeniden denetliyor. Taşınabilirlik ve geri alma kontrolünü tamamla. Aynı görseli iki nesnede kullan, değiştir, geri al, proje klasörünü taşı ve yeniden aç. Eksik dosya açıklayıcı tanı üretsin. Kök dışına çıkan yollar ve sembolik bağlantılar reddedilsin. [Mevcut dosya kuralları](../crates/sentez-studio/src/panels/assets/files.rs).
- [ ] **D1 · Kontrol noktalı parkur.** S1–S3, G1–G3 ve A1 sonrasında [Obby](../examples/obby) tabanlı ayrı örnek oluştur. Sayaç, yeniden doğma, sıfırlama ve görsel simgeyi [kabul senaryosuna](PLAN.md) göre doğrula. G4 uzun liste gereken oyunlar için ayrı kalabilir.
- [ ] **D2 · Kalite kontrolü.** Aynı sahnede ilk açılış, hareketsiz kare, kamera hareketi, Play başlangıcı ve Stop sürelerini ayrı kaydet. Çözünürlük, sahne boyutu, donanım ve arka ucu belirt. Önceki ölçümle aynı koşullarda medyan ve p95 karşılaştır. [Performans notları](PERF.md).

## 4 · Parkurdan sonraki sıra

1. TweenService ile iptal edilebilir düğme ve kapı geçişleri. Aynı özelliğe ikinci geçiş başlayınca ilkinin sonlanma olayını sına.
2. Yerel ses, ses düzeyi, döngü ve Stop temizliği. Tekrar Play önceki sesi taşımamalı.
3. Yakınlık etkileşimi, NPC hareketi ve yerel ilerleme kaydıyla ikinci örnek oyun. Oyuncu kaydını düzenlenen proje dosyasından ayır.

## Her değişiklikte

- Regresyon testi, kapsam sınırı ve ilgili belge birlikte güncellenir. CI sonuçları ile elle yapılan kontroller ayrı yazılır.
- Görsel değişikliklerde aynı kamera ve ölçüde önce/sonra görüntüsü kullan. Giriş sorunları için olay sırasını da kaydet.
- Gömülü değer bütçesini yükseltme. Kalan borcu ilgili modül üzerinde çalışırken düşür. Kaynak [audit_baseline.toml](../data/config/audit_baseline.toml).
- API kapsamını işlev bazında takip et. Yeni yansıma kaydının testini çalışan Luau çağrısından ayrı tut.
