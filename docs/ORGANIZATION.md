# Sentez Engine geliştirme rehberi

Bir değişikliğe başlamadan önce kökteki [AGENTS.md](../AGENTS.md), [son tur notları](TURN-NOTES.md) ve [kod haritası](CODE-MAP.md) üzerinden ilgili dosyayı ve mevcut testini bulun. [Mimari](ARCHITECTURE.md) bağımlılık yönünü, [plan](PLAN.md) kapsamı açıklar. Bu rehber bir davranışı nereye ekleyeceğinizi ve hangi sınırları koruyacağınızı anlatır.

## 1. Değişikliğin sahibini bulma

Önce kullanıcının gözlemlediği sonucu tek cümlede tanımlayın. Örneğin “Frame.Size, Transform altında görünüyor”. Özelliğin reflection tanımında Data yazıyorsa önce Studio kategori geçersiz kılmalarını kontrol edin. Reflection değişikliği bütün tüketicileri etkiler. Yalnız editörde oluşan bir sıralama hatası için kaydedilen modeli değiştirmeyin.

| Soru | İlk bakılacak yer | Değişiklik sınırı |
|---|---|---|
| Sınıf hangi üyeleri miras alıyor? | `crates/sentez-reflection/src/classes/` | Sınıf, üye, varsayılan değer, etiket ve erişim |
| Aynı özellik başka bir değerden mi hesaplanıyor? | `sentez-dom/src/virtual_props.rs` | Okuma, yazma ve bildirim tutarlılığı |
| Luau çağrısı hangi koda düşüyor? | `sentez-luau/src/api/` ve kayıt işlevi | Argümanlar, dönüşler, hata, sinyal |
| Nesneye hangi menüden ulaşılıyor? | `data/config/studio/` ve `sentez-studio/src/actions/` | Komut kimliği ve komutun çalışması |
| Değer diske yanlış mı yazılıyor? | `sentez-project/src/place/` | Okuma, değer dönüşümü, yazma ve eski dosya uyumu |
| Düzenleme Play sonrasında kalıyor mu? | `sentez-studio/src/session/play.rs` ve `sentez-runtime` | Oturum, simülasyon kopyası, durdurma ve temizlik |

Tablolarda crate adları `crates/` köküne göredir. Aşağıdaki kısa kaynak yolları ilgili crate'in `src/` klasöründen başlar.

## 2. Crate sınırları

- **sentez-types** temel matematik, kimlikler, Variant ve üretilen API anahtarlarını taşır. Bir Vector3 işlemi burada olmalı. Sahnedeki seçimi bilmemeli.
- **sentez-reflection** sınıf verisini ve ClassDb sorgularını sağlar. Aynı sınıfın ikinci bir özellik listesini editörde oluşturmayın.
- **sentez-dom** nesne ağacı, özellikler, etiketler, klonlama ve değişiklik günlüğünü yönetir. Luau, egui ve GPU nesneleri bu katmana girmez.
- **sentez-anim** klipler, AnimationTrack durumu ve kemik önceliği hesabını içerir. Modelde hangi kemiğin bulunduğu tüketici katmanın işidir.
- **sentez-physics** fizik dünyasını, çarpışma gruplarını, eklemleri ve sorguları yönetir. Bir sorgunun Luau tablosuna dönüştürülmesi bağlayıcıda kalır.
- **sentez-luau** script yürütme, userdata, API kayıtları, sinyaller ve zamanlayıcıyı taşır. Tek iş parçacıklı VM'de Rc ve RefCell kullanın. Callback çağırmadan önce DOM ödünçlerini bırakın.
- **sentez-render** sahne verisini çizime dönüştürür. Materyal, seçim kaplaması ve gölgelendirici değişikliklerinde CPU ve GPU yollarını inceleyin.
- **sentez-import** dış formatların okunmasını ve sınırlarını ele alır. Dosya seçici Studio'da kalır. Boyut ve format kurallarını `data/config/engine/import_formats.toml` üzerinden okuyun.
- **sentez-project** place, şablon, klasör projesi ve dışa aktarılan paketi yönetir. UI durumunu place içine yazmayın. Ayrıntılar [PROJECT.md](PROJECT.md) içinde.
- **sentez-runtime** simülasyonun yaşam döngüsünü ve alt sistemlerin birlikte çalışmasını yönetir. Studio, Player ve CLI için ortak davranışı burada birleştirin.
- **sentez-studio** düzenleyici oturumu, paneller, komutlar, seçim, geçmiş ve araçları içerir.
- **sentez-player** oynatıcı giriş noktasıdır. Editör paneli bağımlılığı eklemeyin.
- **sentez-cli** başsız komutları ve kapsam raporlarını sağlar. Simülasyon kuralını komut içinde yeniden yazmayın.

Yeni bağımlılıktan önce iki crate'in Cargo.toml dosyalarını okuyun. Alt katmanın üst katmana ihtiyaç duyduğu görünüyorsa önce veriyi üst katmanda hazırlayıp alt katmana parametre olarak geçirmeyi değerlendirin. Tek bir panelin ihtiyacı için ortak tipleri genişletmeyin.

## 3. Dosya ve modül düzeni

1. Sınıf adını snake_case biçimine çevirin. ScrollingFrame davranışı `scrolling_frame.rs`, PhysicsService metotları `physics_service.rs` içinde yaşar. Ortak BasePart davranışını Part ve MeshPart dosyalarına çoğaltmayın.
2. Aynı tipin bağımsız sorumlulukları oluştuğunda dizine geçin. `datamodel/mod.rs` tip ve kurucuyu, `hierarchy.rs` ebeveynliği, `journal.rs` kayıtları, `properties.rs` değer erişimini tutar. Her dosyada aynı tip için ilgili impl bulunabilir.
3. Tek çağrı ileten modül, boş dosya ve genel `helpers` klasörü açmayın. Bir kontrolü kullanan iki panel aynı davranışı istiyorsa ortak widget'a taşıyın. Aynı görünen iki sınıfın farklı yaşam döngülerini tek işlevde bayraklarla birleştirmeyin.
4. Satır sayısı bölme ölçütü değildir. Bir değişikliğin hangi nedenle yapıldığına ve hangi testlerle doğrulandığına bakın. Birlikte değişen küçük tip ile algoritmasını aynı yerde tutun.
5. Herkese açık, amacı açık olmayan işlevlere kısa İngilizce açıklama ekleyin. Yorumda bir kısıtın nedenini yazın. İsimleri, döngüyü veya dosya geçmişini tekrarlamayın.
6. Taşıma sırasında çağıranları, mod bildirimlerini, test modüllerini, include yollarını ve CODE-MAP bağlantılarını birlikte güncelleyin. Bağımsız davranış değişikliğini ayrı commit'e ayırın.

## 4. Sınıf, servis ve veri tipi ekleme

### Sınıf veya özellik

1. [CLASS-SYSTEM.md](CLASS-SYSTEM.md) ve [SCHEMA.md](SCHEMA.md) üzerinden aynı aileden bir tanımı bulun. `classes/<grup>/<sınıf>.rs` ve `classes/mod.rs` bağlantısını kontrol edin. Miras alınan üyeyi alt sınıfta yeniden tanımlamayın.
2. Tip, varsayılan, Studio okunabilirliği, yazma yetkisi ve save/load işaretlerini ayrı değerlendirin. Gizli bir üyeyi göstermek için çalışma zamanı güvenlik etiketini kaldırmayın.
3. Hesaplanan özellikte tek yetkili değer seçin. Örneğin Position yazıldığında CFrame dönüşünü koruyun. İki yönde okuma, olay sayısı ve geri alma testi ekleyin.
4. Özellik adı için `sentez_types::names` kullanın. Üretilen adların kaynağı sabitlenmiş API'dir. Referans projeden Rust tanımı veya varlık taşımayın.
5. Yeni sınıfın Explorer ikonu gerekiyorsa `data/theme/class_icons.toml` kaydı ekleyin. Varsayılan hedef ve ilk özellikler `insertables.toml` içindedir. Oluşturulamayan sınıfı menüye zorla eklemeyin.

### Servis ve metot

- Önce mevcut servis edinme yolunu ve `api/service_provider.rs` davranışını inceleyin. Aynı servisin iki kez alınmasında aynı nesnenin döndüğünü doğrulayın. Editörün ikinci bir servis yaratmasına izin vermeyin.
- Örneğin BasePart metodu için `api/base_part.rs` içinde uygulama ve register kaydı birlikte değişir. Parametre ve dönüş dönüşümlerini mevcut `convert.rs` üzerinden yapın. WorldRoot sorgusunda geometrik hesap fizik katmanında kalır.
- Reflection üyenin varlığını bildirir. Registry çalıştırılabilir üyeyi seçer. Eksik uygulama `X.Y is not implemented in Sentez Engine yet` hatasını üretmelidir. Sessiz başarı, boş tablo veya uydurma sıfır döndürmeyin.
- Bekleyen metot için `luau/prelude.luau` içindeki methods yolunu inceleyin. Zaman aşımı, nesnenin yok edilmesi ve bekleyenin temizlenmesini sınayın. Sinyalleri `signals::fire` üzerinden yayınlayın.
- Bir özellik gerçekten servise aitse sınıf dosyasında kalır. RunService gibi birden fazla sorumluluğu olan serviste kayıt tek yerde, işlevler ilgili alt modülde kalır.

### Yeni değer tipi

Önce types yapısını ve Variant kolunu ekleyin. Reflection datatype üye adlarını, Luau userdata ve convert dönüşümlerini, kaydetme ve yüklemeyi izleyin. Properties tarafında özet metni, tüm değer düzenlemesini ve bileşen düzenlemesini ayrı ayrı sınayın. Bir türü yalnız yazdırılabilir yapmak kaydetme desteği sağlamaz.

## 5. Explorer işlemlerinin ayrımı

| Karar | Kaynak |
|---|---|
| Sınıf menüde oluşturulabilir mi? | `parenting::insertable`, reflection etiketleri ve `exclude_tags` |
| Hangi grupta görünür? | `parenting::category`, sınıf kaydı, `category_rule` ve yedek kategori |
| Hangi sınıflar üstte önerilir? | `panels/explorer/insert_popup.rs`, `insert_suggestions` ve varsayılan ebeveynler |
| Açık hedef yoksa nereye eklenir? | `tree_ops/insert.rs` seçimi ve varsayılan hedefi çözer |
| Taşıma yapısal olarak geçerli mi? | `tree_ops/drop_rules.rs` ve DOM hiyerarşisi |
| Kopya hangi hedefe gider? | `tree_ops/clipboard.rs` kaynak ebeveyni ve Paste Into seçimini ayırır |

Örnek olarak ServerScriptService altında Part araması sonuç vermelidir. Önerilerde bulunması gerekmez. Boş aramada önerilen nesneyi ikinci kez listelemeyin. Arama, bütün oluşturulabilir sınıflar üzerinde çalışır. Öneriyi izin kontrolüne bağlamayın.

Kök, servis, kayıp hedef, kendine ve alt nesneye taşıma kontrollerini koruyun. Paste Into seçili hedefi kullanır. Normal Paste özgün ebeveyni, o kaldırılmışsa Workspace'i kullanır. Archivable kontrolünü ve karma seçimleri sınayın. Grup ve çoklu taşıma tek geri alma işlemiyle eski ebeveynlere dönmelidir.

## 6. Properties ve ortak kontroller

- `panels/properties/collect.rs` seçilen nesnelerin ortak ad ve tiplerini bulur. Bir satırın values dizisi seçim sırasını izler. Salt okunurluk bütün seçim için güvenli olmalıdır. Görüntüleme filtresi ile ham reflection kapsam testini ayırın.
- `data/config/studio/properties.toml` kategori ve kategori içi sıra, gizleme, başlangıç katlama ve slider aralıklarını belirler. Aynı isimli farklı özellikleri kontrol edin. Frame.Size bir UDim2, Part.Size bir Vector3'tür. İki üye için tek bir genel kategori zorlaması yanlış sonuç üretir.
- `mod.rs` sorgu, seçili satır, genişleme, sütun bölücü ve düzenleme isteğini yönetir. Arama sırasında eşleşen kategoriler açılır. Alan temizlendiğinde önceki katlama durumunu sınayın. Görünen etiketi widget kimliği olarak tek başına kullanmayın. Aynı X etiketi birden fazla özellikte bulunabilir.
- `editors.rs` tipe göre kontrol seçer. `format.rs` metin dönüştürür. `components.rs` bileşenleri ayırır ve uygular. `reference.rs` nesne seçimini yönetir. Bir seçimde her nesne için kendi eski değerinden başlayın.
- Tek renk kanalını değiştirirken diğer iki kanalı ekrandaki yuvarlanmış sayılardan kurmayın. CFrame konumu düzenlenirken özgün dönüş matrisini koruyun. Boş bileşen, yanlış sayıda alan, NaN, sonsuz ve f32 taşmasını sınayın.
- `ui/widgets/property_row.rs` satır ve değer hücresinin sınırlarını hesaplar. Panel aynı sütun hesabını yeniden yapmamalıdır. `cell.rs` metin düzenlemeyi, `slider.rs` sayı alanı, oklar ve sürüklemeyi yönetir. Bir değeri sadece çizmek modele yazmamalıdır. Kesirli bir değer, grid dışı bir değer ve karma seçimle deneyin.
- Widget ölçüleri, renkler ve simgeler tema ve Studio TOML dosyalarından okunur. Dar panelde negatif genişlik, kaydırmada taşma, devre dışı durumda tıklama, fokus kaybı ve Escape'i kontrol edin. Yeni bir panel için `panels/mod.rs`, `layout.toml` ve ilgili komut kaydını birlikte inceleyin.

## 7. Verinin tek kaynağı

| Veri | Düzenlenecek yer | Kontrol |
|---|---|---|
| Menü, ribbon, kısayol | `data/config/studio/{menus,ribbon,shortcuts}.toml` | Komut, dispatch ve klavye odağı |
| Arayüz metni | `data/config/studio/ui_text.toml` ve ilgili tip, mevcut ortak metinlerde `data/config/engine/strings.toml` | Eksik anahtar ve yer tutucu sayısı |
| Renk, ölçü, ikon | `data/theme/`, `data/config/studio/widget_metrics.toml` | Tema tipi, ikon adı ve dar ekran |
| Simülasyon, kamera, render | `data/config/engine/` | Başsız ve etkileşimli tüketiciler |
| Oyuncu girişi, hareket | `data/config/player/player.toml`, `data/characters/default/movement.toml` | Play ve Player eşdeğerliği |
| Başlangıç scriptleri | `data/gameplay/`, `defaults.toml`, DOM `starters.rs` SOURCES | require sırası, eski proje, yeniden doğma |
| Materyal ve içerik | `data/materials/`, `data/skies/`, `CREDITS.md` | Kaynak, lisans, gömülü envanter ve dışa aktarma |

TOML alanı eklerken Serde yapısını aynı commit'te güncelleyin. Alanın birimi, aralığı ve geçersiz girdi davranışı anlaşılır olmalı. Mevcut bir temanın yüklenmesi için zorunlu alanları denetleyin. Audit artarsa değerin ait olduğu veri dosyasını bulun. Baseline yükseltmeyin. Üretim sırasında Roblox ağına bağlanmayın ve depoya Roblox varlığı eklemeyin.

## 8. Oturum, performans ve kalıcılık

- Editör değişikliklerini `EditorSession::edit` üzerinden kaydedin. Aynı sürüklemede birleştirme anahtarı hedef ve özelliği ayırmalıdır. İlgisiz iki düzenlemeyi aynı geçmiş kaydında birleştirmeyin. Boş değişiklik dirty durumunu değiştirmemelidir.
- Properties önbelleğinde belge dönemi, DOM revizyonu ve seçim birlikte geçerlidir. Aynı kimliklerin yeni belgede tekrar kullanılmasını hesaba katın. Kaydırma veya hover için bütün sınıfları yeniden taramayın. Kapalı satırların etiketlerini tekrar tekrar üretmeyin.
- Edit, Play ve Stop geçişlerinde kullanıcı scriptlerini Edit'te otomatik başlatmayın. Gizli sekme ve odak kaybında giriş yakalamayı bırakın. Fare hareketi mesafesini ikinci kez kare süresiyle çarpmayın.
- Performans değişikliği için [PERF.md](PERF.md) senaryosunu ve önceki ölçümü kaydedin. Kare süresi ve giriş gecikmesini ayırın. Statik panel etkileşiminin viewport çözünürlüğünü düşürmediğini denetleyin.
- Dosya değişikliklerinde kaydet, yeniden aç, yeniden kaydet döngüsünü kontrol edin. Proje taşındığında göreli asset yollarını, eksik dosya bildirimlerini ve paket içeriğini sınayın. Üretilmiş benchmark ve ekran görüntüsü değişikliklerini işlev commit'ine katmayın.

## 9. Test ve teslim

| Değişiklik | En yakın test | Ek doğrulama |
|---|---|---|
| Luau metodu | `sentez-luau/tests/runtime/<konu>.rs` ve `main.rs` kaydı | Geçerli çağrı, yanlış tip, eksik uygulama |
| DOM | İlgili modülün `tests.rs` dosyası | Klon, bildirim, geri alma ve kaydetme |
| Explorer | `tree_ops/tests.rs`, popup testleri | Arama, Enter, kes, yapıştır, grup, döngü |
| Properties | `reflected_tests.rs`, components ve format testleri | Çoklu seçim, salt okunur değer, yazmadan çizim |
| Görsel kontrol | İlgili widget testi ve Studio görüntüsü | Dar ve geniş pencere, farklı ölçekler |
| Fizik veya render | İlgili crate testleri ve GPU sahneleri | İki çizim yolu, gölge açık ve kapalı |

Önce hatalı davranışı gözlemlenebilir bir beklentiye çevirin. Eski test farklı bir ürün kuralı tarif ediyorsa neden değiştiğini tur notuna yazın ve korunacak negatif senaryoyu ayrı test edin. Mevcut testleri veya sınıf tanımlarını silmeyin.

Doğrulama komutları AGENTS.md içinde bulunur. Kullanıcının yerel çalıştırma kısıtını izleyin. Yalnız CI kullanıldığında push SHA'sını doğru koşuyla eşleştirin. Yeni push önceki koşuyu iptal edebilir. Yalnız belge değişiklikleri CI başlatmayabilir. Audit, Clippy, workspace testleri ve CLI sonucunu ayırın. Windows üzerinde bir pencere açılmadıysa görsel eşdeğerlik iddiasında bulunmayın.

Son olarak CODE-MAP içindeki yolları, gerekiyorsa sınıf veya proje formatı belgesini ve TURN-NOTES içindeki son bölümü güncelleyin. Referans sürümü, değişen davranış, kalan fark ve doğrulama kapsamı sonraki geliştiricinin aynı deneyi tekrarlamasına yetecek kadar açık olmalıdır.
