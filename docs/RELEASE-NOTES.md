# Sürüm notları: build-25'ten bu yana

Yalnız kullanıcının fark edeceği değişiklikler. Ayrıntı ve ölçümler: `docs/TURN-NOTES.md`, `docs/PERF.md`, `docs/audit/mantik-2.md`.

## Oyun (Play) ve betikler

- Bir betik çok uzun çalışırsa (500 ms) ya da çok bellek yerse (256 MiB) Play durur ve Output'a nedeni yazılır. Betik `pcall` ile hatayı yakalasa bile Play durur. Sonraki Play temiz bir sanal makineyle başlar.
- Giriş (klavye/fare) işleyicisi kesilirse oyun o karede biter ve fare imleci bırakılır.
- Studio ile ayrı oynatıcı (Player) aynı giriş, kamera ve imleç kilidi kodunu kullanır; sağ tuşla sürükleme, kilit ve pencere odağı kaybı iki yerde aynı davranır.
- Output artık betiklerin kaç tanesinin bulunduğunu, başladığını, hatasız çalıştığını ve hata verdiğini ayrı sayar. Giriş, görünüm ve olay köprüsü hataları da Output'ta görünür.
- Varsayılan betik eklemeleri gerçekte eklenenlere göre bildirilir; modülün döndürdüğü değer ve karakter iskeleti doğrulanır.

## Karakter

- Karakter, kemikleri kendisinde olan bir kaplamalı MeshPart olarak çizilir; görünür boyut tam olarak eski haline döndü.
- Kaplamalı ağın yok saydığı Material ve TextureID düzenlemeleri artık sessizce yutulmaz, Output'ta bildirilir.

## Düzenleyici

- Geri al / yinele: kaydedilmiş durum doğru işaretlenir; etiket ve öznitelik değişiklikleri geri alınabilir; toplu özellik düzenlemeleri tek adımda hazırlanır, tek tek ağaç düzenlemelerinin hataları bildirilir.
- Silme veya taşımayı geri alınca Part aynı kardeş sırasına döner.
- Bir özelliğe ilk kez değer verip geri alırsanız özellik, varsayılanı yazmak yerine kaldırılır.
- Kaydedilmemiş değişiklik varken menüden Exit artık sorar. Pencerenin X düğmesi elle denenmedi.
- Ayarlarda arama: sözcük sırası önemsizdir, Türkçe eşanlamlılar çalışır, `i`/`İ`/`ı` fark etmez.
- Yanlış yapılmış kenetleme (snap) ayarları doğrulanır; bozuk ayar dosyası silinmez, tanı mesajıyla korunur.
- Varlıklar yol değişince yenilenir; dışa aktarma ancak kayıt başarılı olduktan sonra yapılır.

## Dosyalar

- NaN veya sonsuz değer içeren yer/model dosyası artık okunamaz biçimde yazılmaz; yazma reddedilir.
- Çok derin (62 ve üstü) ağaçlar tekrar okunabilir.
- Bozuk paket sonu çökme yerine hata verir. Bozuk gömülü klip varlığı çökme yerine hata verir.
- İçinde servis bulunan model dosyası canlı servisin üstüne yazılmaz, reddedilir.

## Fizik

- Raycast ve diğer fizik sorguları, model değişmediyse sahneyi yeniden taramaz; sorgudan hemen önce taşınan Part sorguda doğru yerinde görünür.
- Yalnız özellikleri değişen Part'lar yeniden okunur; ekleme, silme, taşıma (ebeveyn değişimi) ve eklemler tam taramaya döner. Bu sürümde artımlı eşitleme, tam taramayla rastgele işlem dizileriyle karşılaştırılarak sınandı.
- Her karede Part üreten oyunda sahne çıkarma 15.15 ms → 4.47 ms (5 bin Part, 3 çalıştırma ortancası); fizik adımı ve Explorer değişmedi.
- Ölçülen süreler (10 bin Part, GPU olmadan) `docs/PERF.md` içindedir.

## Bilinen eksikler

- Pencere X ile kapatma ve servisli model içe aktarmanın arayüz yolu denetim notlarında açık (`docs/audit/mantik-2.md`).
- GPU/çizim testleri ve çizim hızı ölçülmedi.
