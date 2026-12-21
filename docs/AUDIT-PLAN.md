# Sentez Engine — statik denetim ve uygulama planı

**İncelenen anlık görüntü:** Sentez main `176218f57bcc9e0ea49be3dc5153d0597c8c8687`. Statik denetimdir; derleme, test ve çalışma zamanı doğrulaması yapılmadı. Bölüm dosyaları `docs/audit/` altındadır; bu depoya yalnız bu ana rapor ve `docs/audit/mantik.md` konmuştur.

## 1. Özet — önce kaybı önle, sonra görünür durumla modeli birleştir

**32 bulgu: 2 KRİTİK · 14 YÜKSEK · 13 ORTA · 3 DÜŞÜK.** Sıralama kalıcı veri kaybı ve günlük kullanım etkisine göre. Tüm kanıtlar ve önerilen testler `audit/mantik.md` içinde.

1. **A01:** Kes, kopyalanamayan kök veya torunu da sahneden ayırabiliyor. (Aşama 1'de düzeltildi, b131a1c öncesi.)
2. **A02:** Kayıt doğrudan hedefi yazıyor. (Aşama 2'de düzeltildi.)
3. **A03:** Bilinmeyen ebeveyn atlanınca çocukları da kaybolabiliyor. (Aşama 3'te düzeltildi.)
4. **A04:** Birlikte kopyalanan iki kök arasındaki bağlantı özgün nesneyi gösterebiliyor. Tek kimlik haritası kullan.
5. **A06:** Pano kopyaları ve Undo için ayrılmış etiketli nesneler oyun sorgusuna karışabiliyor. Canlı ağaçla sınırla.
6. **A07:** Explorer gerçek oyuncu yerine ilk Humanoid'li modeli açabiliyor. LocalPlayer.Character bağını izle.
7. **A08:** Rig çiziliyor fakat parçalar üzerinden yapılan odak ve seçim onu kaçırıyor. Ortak geometri kaydı kullan.
8. **A09:** GPU ile CPU karakter kapsamı farklı. Aynı sahnenin hangi nesneleri gösterdiğini denetle.
9. **A10:** Bağımsız Player girdiyi Studio Play gibi yönlendirmiyor. Oyun ve serbest kamera modlarını ayır.
10. **A16:** Açık VM bütçesi saptanmadı. Güvenilmeyen betikleri otomatik çalıştırmadan önce iptal ve bellek sınırını tanımla.

**İlk politika kararı:** Sentez'in özgün bölümü özel kalır. rustudio (GPL-3.0) kopyalaması yalnız doğrulanmış private ortamda ve PROVENANCE kaydıyla mümkündür. Erişim durumu doğrulanana kadar rustudio aktarımı yapılmaz. Bu, yerel hata düzeltmelerini engellemez.

## 3. Bulgu tablosu

|ID|Önem|Alan|Başlık|Eylem|
|---|---|---|---|---|
|A01|KRİTİK|Pano|Kes, kopyalanmayan ağacı da ayırıyor|Kes'i tek işlem yap|
|A02|KRİTİK|Kayıt|Hedef dosyaya doğrudan yazılıyor|Atomik dosya değişimi|
|A03|YÜKSEK|Kayıt|Kayıplı açılışın üstüne kayıt serbest|Kurtarma moduna al|
|A04|YÜKSEK|Pano|Kökler arası referans özgün nesnede kalıyor|Toplu kimlik eşle|
|A05|YÜKSEK|Model|Ata ve çocuk iki kez dışa aktarılabiliyor|Kökleri normalleştir|
|A06|YÜKSEK|DOM|Pano ve silinen kopyalar GetTagged içinde|Sorguyu aktif ağaca sınırla|
|A07|YÜKSEK|Explorer|Oyuncu yerine ilk NPC açılabiliyor|LocalPlayer.Character izle|
|A08|YÜKSEK|Viewport|Görünen rig seçime ve odağa girmiyor|Ortak görünür sınır üret|
|A09|YÜKSEK|Render|CPU ve GPU aynı karakteri çizmiyor|Ortak skin ya da açık vekil|
|A10|YÜKSEK|Player|Bağımsız görüntüleyici Play girdisini izlemiyor|Ortak oyun giriş adaptörü|
|A11|YÜKSEK|Kayıt|Save As sonrası eski asset kökü tutuluyor|Önbellek kimliğine yolu kat|
|A12|YÜKSEK|Dışa aktarım|Kayıt hatası paketi durdurmuyor|Başarıyı zorunlu kıl|
|A13|YÜKSEK|Geçmiş|Kayıt sınırı Undo birleştirmesini kesmiyor|Kayıt noktasını ayır|
|A14|YÜKSEK|Geçmiş|Etiket ve öznitelik işlemleri kaydedilmiyor|İşlem kümesini genişlet|
|A15|YÜKSEK|Ayar|Sıfır adım ve kapalı snap yok sayılıyor|Yüklemede doğrula, tek snap işlemi|
|A16|YÜKSEK|Luau|VM'de açık yürütme bütçesi görünmüyor|VM sınırlarını belirle|
|A17|ORTA|Output|Olmayan modülün kullanıldığı yazılıyor|Gerçek ekleme raporu döndür|
|A18|ORTA|Output|Başlatılan betik sayısı iş kuyruğu boyu|Sonuçları ayrı say|
|A19|ORTA|Luau|Modül dönüş sayısı denetlenmiyor|Çoklu dönüşü doğrula|
|A20|ORTA|Olay|Olay ata zinciri geç hesaplanıyor|Değişim anı yolunu kaydet|
|A21|ORTA|Tanı|Giriş ve olay köprüsünde hata görünmez|Yapılı Output tanısı üret|
|A22|ORTA|Properties|Çoklu değişiklik kısmi uygulanıyor|Ön doğrulama ve toplu commit|
|A23|ORTA|Explorer|Kısmi yapıştırma sessiz|Başarı listesini eksiksiz raporla|
|A24|ORTA|Animasyon|Config hatası sessiz bind pose'a dönüşüyor|Bağlamlı tek uyarı|
|A25|ORTA|Veri|Bilinmeyen modül adı boş kaynak oluyor|Tek kaynaktan doğrulanmış envanter|
|A26|ORTA|Rig|Yanlış rig verisi panic yoluna giriyor|Yükleme öncesi topoloji doğrula|
|A27|ORTA|Spawn|Appearance durumu Character varlığına indirgenmiş|Ayrı yaşam evresi tut|
|A28|ORTA|Ayar|Bozuk tercih sessizce varsayılana dönüyor|Hatalı katmanı karantinaya al|
|A29|ORTA|Render|Görünür skin ile kök boyutu ayrışıyor|Görsel bileşeni ve collider'ı ayır|
|A30|DÜŞÜK|Belge|Hareket tarifi mevcut olmayan dosyayı gösteriyor|Tarifi Rust yoluna bağla|
|A31|DÜŞÜK|Ratchet|Aynı dosyada eşit sayılı ihlal takası görünmez|Konumdan bağımsız ihlal kimliği izle|
|A32|DÜŞÜK|Arama|Ayar araması kelime sırasına bağlı|Şema tabanlı terim dizini|

## 5. Uygulama sırası — 28 aşama

Her satır ayrı bir agent oturumudur. Efor bütçesi aşılırsa yalnız belirtilen ilk dikey dilimi bitir. Hiçbir aşama dağıtım yetkisi vermez.

**Ortak kapı:** referans SHA farkını oku; başarısız örnek → küçük değişiklik → ilgili odak testi → tavan artışı ve beklenmeyen dosya farkı yok. UI için klavye ve iki pencere boyutu, kayıt için önce/sonra içerik, VM için olay izi, GPU için adaptör kanıtı gerekir. Eksik donanım "doğrulanamadı" kalır. rustudio aktarımı gerektiren her satır ayrıca 17'ye bağlıdır.

|Aşama|Önkoşul|Tek oturum kapsamı|Bitiş ölçütü ve kapı|
|---:|---|---|---|
|1|—|A01 güvenli Kes|Kapalı kök/torunda hiçbir değişiklik yok, normal kes/yapıştır ve Undo korunur. **YAPILDI**|
|2|—|A02 tek dosya güvenli kayıt|Yarım yazı ve değiştirme hatasında eski yer tam kalır. **YAPILDI**|
|3|2|A03 kayıplı açılış|Bilinmeyen düğüm/özellik raporu ve özgün dosyayı ezme engeli. **YAPILDI**|
|4|1|A05 seçim kökleri/model anahtarları|Ata+torun bir defa; yinelenen key import öncesi ret.|
|5|4|A04 orman klonu|İki kök iç bağlantısı doğru, dış bağlantı politikası testli.|
|6|5|A06 aktif etiket sorgusu|Pano ve silinmiş nesne yok, Undo sonrası tek kayıt.|
|7|2|A11–12 kayıt sonucu|Yol değişince sky tabanı yenilenir; başarısız kayıtta paketleyici çağrılmaz.|
|8|2|A13 geçmiş kayıt işareti|Sahte saat ve Undo/Redo dirty doğrulaması.|
|9|8|A14 tag ve attribute işlemleri|Ters kayıt tam; eşdeğer yazı olay üretmiyor.|
|10|5,8|A22–23 toplu düzenleme|Kısmi başarı yok; geçersiz hedef sebebi ve tek Undo.|
|11|—|A07 karakteri göster|Önce NPC, sonra iki respawn ve Server izleri doğru.|
|12|11|A08 ortak sınır kaydı|Edit rig seçimi, kutusu ve F aynı ID; Play araç yazımı kapalı. **YAPILDI**|
|13|12|A29 kök/görsel ayrımı|Collider ile görsel ayrı raporlanır, çift çizim yok. **YAPILDI**|
|14|13|A09 CPU vekil görünümü|CPU/GPU nesne kapsama farkı açık, poz yenilenmesi testli. **YAPILDI**|
|15|—|A16 VM bütçesi taslağı ve süre sınırı|İzole iptal sonrası yeni VM temiz; bellek sınırı kanıtlanmadan güvenli etiketi yok.|
|16|15|A18,21 hata sonuçları|İş/adet/hata bağlamları ve stderr yerine görünür tanı.|
|17|—|Haklar ve köken kapısı|Sahip ve private sınırı, metadata ve P kaydı doğrulanır veya kopyalama kilitli kalır.|
|18|16|A17,24,25 başlangıç tanısı|Boş/kısmi/eski modül, bozuk Config ve yanlış kaynak adında gerçek sonuç gösterilir.|
|19|16|A19,20 olay ve dönüş sözleşmesi|Modül dönüş matrisi, taşınan ata olay izi ve açık fark listesi.|
|20|11,18,19|A27 spawn evresi|Appearance işareti, respawn ve Stop temizliği aynı izde.|
|21|14,20|A10 ortak giriş köprüsü|Pencere giriş tekrarı Studio ve Player'da aynı.|
|22|—|A15,28 tercih yükleme|Bozuk tercihler yedekli; sonlu snap ve kapalı davranışı doğrulanır.|
|23|22|A32 ayar kayıt sistemi ilk dilim|Snap ve render ölçeği tek aramada; override, sıfırla ve geri al.|
|24|3,11|Ana ekran ve Explorer P0 ilk dilim|Klavye ile aç, kayıp raporu, doğru karaktere git.|
|25|12,17|P09–10 odağa ve seçime adaptasyon|Önce odak/boş durum; isabet testi farkları belgelenir.|
|26|17,20|P05–06 hareket karşılaştırma fikstürü|Üç frekans izi ve toleranslar.|
|27|—|A30–31 tarif ve ratchet koruması|Yanlış yol gider, eşit sayılı takas reddedilir; yeni baseline artışı yok.|
|28|27|İlk literal partisi ve sürdürme kuralı|Tek ailede en fazla 20 eşleşme kaldırılır, davranış korunur.|

## 7. Açık noktalar

- Cargo yok; metadata, derleme, test, çalışma zamanı tekrar üretimi, gerçek Roblox API sırası, GPU ve performans ölçümleri bu denetimde doğrulanamadı. "Bulunamadı" kesin yokluk değildir.
- Güvenli varsayılanlar: özgün veriyi koru, kayıplı yazmayı reddet, destek yoksa açıkça belirt, aktarımı kapalı tut.
