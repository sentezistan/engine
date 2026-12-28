# Rustudio davranış incelemesi

[İş sırası](ROADMAP.md) · [Sentez durum incelemesi](GAPS.md) · [Eski tarama ve izleme notları](archive/REFERENCE.md)

## İnceleme kapsamı

İncelenen kaynak [rustudio-org/rustudio @ 560adf00](https://github.com/rustudio-org/rustudio/commit/560adf0084159505a94939c752dbe4f9b1ed5bae). [Workspace](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/Cargo.toml#L5) sürümü 0.11.4, lisans tanımı `GPL-3.0-only`. Sentez'in [workspace tanımı](../Cargo.toml) `MIT OR Apache-2.0`. Bu çalışmada kaynak kod, varlık ve bağımlılık taşınmadı.

Bu tarama seçili kaynak dosyalarına ve regresyon testlerine dayanıyor. Rustudio çalıştırılmadı. Aşağıdaki senaryolar Sentez için öneridir. Bir referans testinin varlığı Sentez'in o davranışı desteklediği anlamına gelmez.

## Güncel karşılaştırma

[7f68735](https://github.com/rustudio-org/rustudio/commit/7f68735b0b5162ea98251f7f46ccb14970c3c3f1) üzerinde incelenen ek davranışlar aşağıdadır.

- [Sağ tık](https://github.com/rustudio-org/rustudio/blob/7f68735b0b5162ea98251f7f46ccb14970c3c3f1/src/viewport_menu.rs#L66) seçili grubu korur. Sentez düzenleme modunda ortak popup bileşenini kullanır.
- [Kamera dönüşü](https://github.com/rustudio-org/rustudio/blob/7f68735b0b5162ea98251f7f46ccb14970c3c3f1/crates/rustudio-render/src/camera.rs#L172) odak uzaklığını saklar. Sentez son odaklama veya yakınlaştırma derinliğini kullanır.
- [GLB içe aktarma](https://github.com/rustudio-org/rustudio/blob/7f68735b0b5162ea98251f7f46ccb14970c3c3f1/crates/rustudio-core/src/asset_import.rs#L1650) malzemeleri SurfaceAppearance nesnelerine ayırabilir. Sentez gömülü haritaları kaynak dosyada tutar. Ayrı bir dosya olmadan TextureID üretilmez.

## İlk uygulanacak davranışlar

| Sentez işi | Rustudio'daki kanıt | Sentez'e uyarlama |
|---|---|---|
| S1 | [Play hemen öncesi düzenleme](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-player/src/play_worker.rs#L5752) ve [bozuk betikle çıkış](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-player/src/play_worker.rs#L5791) | Son düzenlemeyi belge tamponundan al, oyun denemesinin başlangıç durumunu bundan sonra yakala. Stop ve hata dönüşünü aynı durumla karşılaştır. |
| S2 | [Delete tuşunun sahibi](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/src/play_tools.rs#L1198) ve [aracın geri gelmesi](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/src/play_tools.rs#L798) | Metin, oyun ve sahne seçimi aynı tuşu birlikte tüketmesin. Son aktif düzenleme aracını Stop sonrası doğrula. |
| S2 | [F2 ile ad seçimi](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/src/explorer.rs#L2301) ve [imleç ve yineleme geçmişi](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/src/script_editor.rs#L6572) | F2 sonrası ilk tuş adı değiştirsin. Sadece imleci hareket ettirmek Undo kaydı üretmesin veya Redo geçmişini silmesin. |
| G1 | [isabet alanı](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui.rs#L3958) ve [döndürülmüş kırpma](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui_walk.rs#L11340) | Çizim sırasını, görünür bölgeyi ve öğe kimliğini birlikte üret. Önce eksen hizalı örnekleri geçir. Döndürülmüş öğeleri ayrı test et. |
| G2 | [dünya üzerinde başlayan basış](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-player/src/play_game.rs#L6241) ve [GUI üzerinde başlayan basış](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-player/src/play_game.rs#L6290) | Basışı alan hedefi düğme bazında sakla. İmleç panelden çıksa da bırakma veya iptal doğru hedefe gitsin. Dünyada fazladan tıklama oluşmasın. |
| G2 | [odak ve metin girişi](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui_input.rs#L11080) ve [hover temizliği](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui_input.rs#L10569) | Pencere odağı veya görünürlük kaybında basılı ve üzerine gelinmiş durumları temizle. TextBox eklenirken metin girişini de kapat. |
| G3 | [sürükleme iptali](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/src/gui_gizmo.rs#L1254) ve [AnchorPoint ile boyutlandırma](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/src/gui_gizmo.rs#L2561) | Sürükleme başındaki değerleri sakla. Hareketi başlangıçtan hesapla. İptalde geri yükle, bitişte geçmişe tek işlem ekle. |
| G4 | [düğme üstünde kaydırma](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui_input.rs#L11228) ve [iki kök arasında taşıma](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui_walk.rs#L11431) | Kaydırma başladığında aday tıklamayı iptal et. Taşıma işleminde eski ve yeni kökün yerleşimlerini yeniden hesapla. |
| A1 | [aynı kaynağa birden çok referans](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-core/src/local_assets.rs#L997) | Yerel görselin tüm kullanımlarını bul. Değiştirmeyi tek işlem olarak geri al ve yeniden açarak doğrula. Bulut yükleme akışını dışarıda bırak. |
| D2 | [viewport boyut değişimi](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-player/src/game_view.rs#L9376) ve [önbellek karşılaştırması](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui_perf_bench.rs#L751) | Panel sınırı sürüklenirken hedef oluşturma sayısını ölç. Önbellek açıldığında konum, boyut, kırpma ve seçilen hedefin aynı kaldığını doğrula. |

## Mimari kararlar

**Play.** Rustudio'nun işçi ve istemci yönetimi daha geniş bir problem çözüyor. Sentez'de önce [mevcut oturumun](../crates/sentez-studio/src/session/play.rs) kopyala ve geri yükle davranışını sınayacağız. Luau tek iş parçacığında kalacak. Ayrı sunucu veya ağ katmanı bu işin önkoşulu değil.

**GUI.** İlk denemede her karede yerleşimi hesapla. Aynı konumda çakışan iki düğme, dışarı taşan çocuk ve gizlenen ebeveyn içeren küçük bir sahneyi doğruluk ölçütü olarak tut. Maliyet ortaya çıktığında [kaydırma](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui_perf_bench.rs#L381) ve [üzerine gelme](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-engine/src/gui_perf_bench.rs#L416) örneklerindeki gibi ayrı iş yükleri kullan. Önbelleği ancak eşdeğerlik testiyle ekle.

**Varlıklar.** [Rustudio varlık işleme kuyruğu](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-core/src/asset_work.rs#L1) ayrıştırma maliyetini çizimden ayırıyor. Sentez'de önce yerel yol, dosya türü ve eksik içerik davranışını tek yerde tanımla. Büyük dosyada takılma ölçülürse yalnız dosya okuma ve çözümlemeyi arka plana taşı. DOM değişikliklerini ve Luau olaylarını ana akışta uygula.

## Referans takibi

Aşağıdaki değerler [ref-diff.sh](../scripts/ref-diff.sh) için son genel tarama başlangıcıdır. Üstteki seçili inceleme tüm ara değişiklikleri kapsamadığından izleme başlangıcı korunmuştur.

| Alan | Değer |
|---|---|
| Reference version tag | **v0.10.4** |
| Reference commit | **`a57bc23aa2986722035f63904c1fd911c470c554`** |

Genel taramada değişiklikleri editör, oyun çalıştırma, grafik ve kapsam dışı servisler olarak ayır. Her aday için kaynak commit'i, gözlenebilir sonucu, Sentez testini ve kalan farkı kaydet. Sadece tüm aralık değerlendirildikten sonra tablodaki izleme başlangıcını ilerlet.


## Viewport ve G3

Aynı sürümde [kamera](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/crates/rustudio-render/src/camera.rs#L389) kaydırmayı odak mesafesine göre ölçekliyor. [Viewport](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/src/viewport.rs#L2538) tekerlek ışınını imleçten geçiriyor ve orta tuşla kaydırıyor. [GUI tutamaçları](https://github.com/rustudio-org/rustudio/blob/560adf0084159505a94939c752dbe4f9b1ed5bae/src/gui_gizmo.rs#L597) boyut değişiminde bağlantı noktasını hesaba katıyor. Sentez'de bu davranışlar kendi kamera, yerleşim ve işlem geçmişiyle uygulandı. Rustudio çalıştırılmadı.
