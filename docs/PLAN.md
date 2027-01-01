# Sentez Engine geliştirme planı

**Hedef** · Bir geliştirici Studio içinde küçük bir 3B oyun kurabilsin, Luau ile oynanışı değiştirebilsin ve çalışmasını kaybetmeden tekrar tekrar deneyebilsin.

Öncelik [Studio yol haritasında](ROADMAP.md). Bugünkü kapsam ve eksikler [durum incelemesinde](GAPS.md), dış projeden alınan davranış örnekleri [Rustudio incelemesinde](REFERENCE.md). Önceki [plan](archive/PLAN.md) ve [M0–M10 tablosu](archive/ROADMAP.md) tarihsel kayıtlardır.

## Genel amaçlı motor için uygulama sırası

Her adımda mevcut parkur ve kayıtlı projeler çalışmaya devam etmeli. Yeni davranışlar eski sahnelere sessizce uygulanmaz.

1. **Boş başlangıç.** Home'da Empty seçili gelir. Kaydet, aç ve Play sonrasında zemin, doğma noktası, karakter veya hazır oyun betiği eklenmez. Kamera ve Terrain altyapısı korunur. Baseplate açıkça seçilebilir.
2. **Sahne işaretleri.** Marker3D konum ve yön taşır. Editör simgesi oyun görüntüsüne veya fiziğe girmez. Üst nesne dönüşümü, geri alma ve kayıt sınanır. Eski SpawnLocation projeleri korunur.
3. **Kontrol ve hareket.** Oyuncu kimliğini kontrol edilen nesneden ayır. Rust çarpışma, zemin, eğim ve hareket çözümünü sunar. Luau girdiyi harekete çevirir. Kamera, araç ve karakter arasında geçişte eski kontrolcü devreden çıkmalıdır.
4. **İsteğe bağlı karakter paketi.** Varsayılan model ve animasyonlar paket verisi olur. Kamera takibi, zıplama toleransı, can, takım, doğma noktası seçimi ve yeniden doğma kararları düzenlenebilir Luau modüllerine taşınır. Rust iskelet çizimi ve fizik sorgularını sağlar. Paket kaldırıldığında Play içeriği geri getirmemelidir.
5. **Tekrar kullanılabilir oyun içeriği.** Girdi eylemleri, prefab, özel kaynaklar ve sahne geçişlerini sırayla ekle. Karaktersiz bir masa oyunu ve kontrol edilebilir araçla doğrula.
6. **Ölçek ve yayınlama.** Fizik, UI, görüntüleme, Luau ve Studio açıklarını mevcut yol haritasında izle. Ardından navigasyon, 2B, dünya akışı, ağ ve bağımsız dışa aktarma için ayrı kabul senaryoları hazırla.

## Genel oyun geliştirme sırası

1. **Proje ayarları.** File → Project Settings üzerinden fizik, aydınlatma ve oyuncu ayarlarını düzenle. Properties ve proje ayarları aynı servis değerlerini paylaşır. Studio tercihleri bilgisayara özeldir.
2. **[Yerel dosya sistemi](FILESYSTEM.md).** FileSystemService metin ve klasör işlemlerini sağlar. `res://` salt okunur proje kaynaklarını gösterir. `user://`, `cache://` ve `temp://` her oyuna ayrı alan sağlar. Studio Play ve Player verileri ayrı tutulur.
3. **Kaynak yönetimi.** [Kalıcı kaynak kimlikleri](ASSETS.md) Asset Manager üzerinden taşıma ve proje kopyalama sırasında korunur. Model taşınırken harici dosyaları da kopyalanır. Asset Manager model bağımlılıklarını arka planda tarar. Modeller ve görüntüler aynı dosya sürümü kurallarını kullanır. Önizleme, UI ve sahne aynı görüntünün çözülmüş piksellerini paylaşır. Betik içindeki yollar ve Studio dışındaki taşıma işlemleri otomatik izlenmez.
4. **[Girdi eylemleri](INPUT-ACTIONS.md).** Project Settings klavye, fare ve gamepad düğmelerini eşler. Bağlam değişince etkin eylemler bırakılır. Analog eksenler ve Windows dışındaki gamepad sürücüleri sonraki kapsamda.
5. **[Bileşenler](COMPONENTS.md).** Properties → Tags toplu etiket düzenler. Luau `Component.bind` mevcut ve yeni üyelere davranış bağlar. Üyelik bittiğinde kayıtlı bağlantılar ve temizlik işlevleri serbest bırakılır.
6. **[Özel kaynaklar](CUSTOM-RESOURCES.md).** ResourceSchema varsayılanları, CustomResource yerel değerleri tutar. Properties ve Luau aynı alan kurallarını kullanır. ObjectValue aynı kaynağı birden fazla nesneye bağlar. Kaynaklar sahne dosyasının parçasıdır.
7. **[Prefab](PREFABS.md).** Bağlı örnekler, özellik güncellemeleri, Apply, Revert, Unpack ve geri alma. Çocuk ekleme ve silme sırasında otomatik birleştirme ileride yapılacak.
8. **[Sahne yönetimi](SCENES.md).** SceneService bir aktif sahneyi yükler, değiştirir ve boşaltır. Keep seçili nesneyi geçişten korur. Ayrı dosyalardan arka planda yükleme ve bölgesel dünya akışı sonraki kapsamda.
9. **[Paket yöneticisi](PACKAGES.md).** Project Settings → Local Packages ile yerel Luau modüllerini kur, güncelle ve kaldır. Sürümler ve bağımlılıklar birlikte doğrulanır. Çevrimiçi depo ve otomatik indirme kapsam dışıdır.

Ayrı bir `SaveService` planlanmıyor. Yerel ilerleme için oyun kodu kendi dosya biçimini ve kayıt kurallarını seçer. Multiplayer için yetkili verilerin doğrulanması ve saklanması ileride sunucu tarafında tasarlanacak. Yerel dosyalar sunucu verisinin doğruluk kaynağı olamaz.

## Karakter paketinin güncel kapsamı

Yeni proje formunda karakter paketi sahneden ayrı seçilir. Empty için başlangıçta kapalıdır. Baseplate paketsiz oluşturulduğunda zemin korunur ve doğma platformu eklenmez. Hazır kontrol modülü giriş hedefini kameradan bağımsız seçebilir.

Hız, zıplama, iniş ve düşüş kuralları MovementRules içindedir. LifeRules oyuncunun hasar, koruma, ölüm ve yeniden doğma davranışını belirler. Rust sabit adımı, çarpışmaları, Humanoid durumlarını ve olayları yönetir. Paket sözleşmesi [karakter belgesinde](CHARACTER.md) yer alır.

Karakter paketinin mevcut projelere kurulumu, kaldırılması ve yükseltilmesi paket yöneticisi aşamasında ele alınacak.

## Uyumluluk senaryosu · Studio içinde oynanabilir bir parkur

Başlangıç noktası [Obby](../examples/obby). Mevcut örnek çalışır durumda korunacak. Aşağıdaki akış yeni kabul senaryosudur.

1. Home üzerinden bir proje aç. Explorer'dan bir platform seç, taşı ve Properties üzerinden rengini değiştir. Geri al ve yinele.
2. Bir kontrol noktası ekle. Luau ile teması yakala. Aynı karakterin birden çok parçası değdiğinde ilerleme yalnız bir kez artsın.
3. Play'e bas. Ekrandaki sayaç ilerlemeyi göstersin. Düşünce son kontrol noktasına dön. Yeniden başlat düğmesi yalnız oyun durumunu sıfırlasın.
4. Stop'a bas. Denemeden önceki sahne, son betik değişikliği, açık belge ve kaydedilmemiş çalışma korunsun. Oyun sırasında üretilen nesneler kalmasın.
5. Kaydet, Studio'yu kapat, projeyi yeniden aç. Aynı parkuru baştan sona tekrar oyna. Proje klasörünü taşı ve yerel görsellerin hâlâ açıldığını doğrula.

Bu senaryoyu tamamlamak için kullanıcıya özel Rust kodu yazılmamalı. Oyun kuralları örneğin Luau kaynaklarında, tekrar kullanılabilir davranışlar motor katmanlarında kalır.

## Öncelik ilkeleri

- **Önce güvenilir düzenleme.** Kaydetme, geri alma, Play/Stop veya giriş odağı bozulduğunda yeni özellik işi bekler.
- **Önce uçtan uca kullanım.** API kapsamı, örnek oyunun ihtiyaç duyduğu çağrı ve olaylarla genişler. Reflection kaydı, çalışan davranışın kanıtı sayılmaz.
- **Ortak hesaplama.** GUI çizimi, tıklama ve seçim aynı yerleşim sonucunu kullanır. Studio araçları düzenleme geçmişine, oyun olayları runtime'a aittir.
- **Çevrimdışı çalışma.** Proje varlıkları yerel ve taşınabilir kalır. Roblox hesabı, CDN veya servis bağlantısı eklenmez.
- **Ölçülebilir kalite.** Aynı sahne ve kamera ile önce doğruluğu, sonra kare süresini ölç. Başsız CPU ölçümü, fiziksel GPU ve pencereli kullanım ayrı raporlanır.

## Sonraki aşamaya geçiş

Parkur senaryosu geçince ikinci örnek olarak etkileşimli küçük bir keşif sahnesi seç. Burada ses, animasyon geçişleri, etkileşim istemi ve yerel ilerleme kaydı sınanır. Bir özellik ancak genel bir kullanım örneği, hata davranışı ve regresyon testiyle tamamlanır.

**Sonraya bırakılanlar** · Bağımsız Player görsel eşitliği, EXE ve varlık paketleme, mağaza entegrasyonları, çok oyunculu sunucular, eklenti pazarı ve kapsamlı görsel efektler. Mevcut Player ve CLI korunur. Dağıtım planı, Studio içindeki oyun geliştirme akışı doğrulandıktan sonra tekrar ele alınır.

## Plan bakımı

İş sırasını yalnız [ROADMAP.md](ROADMAP.md) belirler. Bir iş kapanırken testin yolu, doğrulanan ortam ve açık kalan sınır aynı değişiklikte güncellenir. [GAPS.md](GAPS.md) kullanıcı açısından değişen yetenekleri kaydeder. Eski ölçümler, sürüm notları ve referans taramaları güncel sonuç gibi aktarılmaz.
