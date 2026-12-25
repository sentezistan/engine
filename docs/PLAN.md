# Sentez Engine geliştirme planı

**Hedef** · Bir geliştirici Studio içinde küçük bir 3B oyun kurabilsin, Luau ile oynanışı değiştirebilsin ve çalışmasını kaybetmeden tekrar tekrar deneyebilsin.

Öncelik [Studio yol haritasında](ROADMAP.md). Bugünkü kapsam ve eksikler [durum incelemesinde](GAPS.md), dış projeden alınan davranış örnekleri [Rustudio incelemesinde](REFERENCE.md). Önceki [plan](archive/PLAN.md) ve [M0–M10 tablosu](archive/ROADMAP.md) tarihsel kayıtlardır.

## İlk hedef · Studio içinde oynanabilir bir parkur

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
