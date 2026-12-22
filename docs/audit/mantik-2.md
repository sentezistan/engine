# İkinci mantık denetimi

Kök `4575210`. A01–A32 (`mantik.md`) tekrarlanmadı. Yalnız testle yeniden üretilen bulgular "hata" sayıldı. Kaydet/yükle, geri al/yinele, Play→Stop, içe aktarma, fizik ve bozuk varlık yolları tarandı.

## Doğrulanmış hatalar (önem sırasıyla)

|ID|Önem|Alan|Başlık|Kanıt (test ile üretildi)|Etki|
|---|---|---|---|---|---|
|B01|YÜKSEK|Kayıt|Sonlu olmayan sayı (NaN, ±inf) kaydedilir, dosya bir daha açılmaz|`crates/sentez-project/tests`: `Transparency`, `Size` (Vector3) ve öznitelik NaN iken `place::to_json` başarılı, `from_json` `invalid type: null, expected f64` ile tüm dosyayı reddeder|Özellik paneline `nan`/`inf` yazmak yeterli. Kayıt "başarılı" görünür, atomik değişim iyi dosyanın yerine okunamaz dosyayı koyar: tüm sahne kaybolur.|
|B02|YÜKSEK|Studio|Çıkış kaydedilmemiş değişiklikte sormuyor|`template_picker::probe_exit...`: `dirty` iken `run_action("file.exit")` `quit = true` yapar. Otomatik kayıt yok. Proje değiştirme ve kapatma soruyor, Exit sormuyor.|Kaydedilmemiş çalışma tek tıkla kaybolur.|
|B03|ORTA|Geri al|Silme/taşıma geri alınca kardeş sırası bozuluyor|`crates/sentez-dom/tests`: `SetParent` işlemi eski dizini tutmuyor; geri alınan nesne ebeveynin sonuna eklenir|Sıra Explorer'da ve kayıtta kalıcı değişir (betik/arayüz sırası, `GetChildren` sırası).|
|B04|ORTA|Kayıt|62 ve daha derin iç içe ağaç kaydedilir, yüklenemez|`deep_nesting_survives_save_and_load`: derinlik 62'de `from_json` serde_json özyineleme sınırına takılır|B01'in aynı sınıfı: yazılan dosya okunamaz.|

## Denenip hata çıkmayanlar

- Play→Stop: betik ad, konum, öznitelik, etiket, silme, yeni nesne, Workspace/Lighting değerlerini değiştirir; Stop sonrası `place::to_json`, `dirty`, seçim ve geri al etiketi aynen döner (`stop_returns_the_scene_and_the_editor_state_exactly`).
- Şablonların kaydet→yükle→kaydet çıktısı bayt bayt aynı; öznitelik, etiket, Ref, metadata ve `i64::MAX` korunur.
- İçe aktarma: bozuk indeksli glTF/OBJ `catch_unwind` ile okunur hata olur (mevcut testler).
- G2 aralığı testleri (budget, player, studio session) geçti.

## Şüpheler (testle üretilmedi)

- Pencerenin kapatma düğmesi (`close_requested`) için hiçbir iş yok (kaynakta işleyici yok); B02 ile aynı sınıf, başsız test yok.
- `pack::read_payload`: dosya sonundaki uzunluk alanı `u64::MAX`a yakınsa `len + 16` taşar; yalnız bozuk paketli exe'de.
- Geri alınan, daha önce atanmamış özellik açık varsayılan değer olarak yazılır; `dirty` false iken kayıt metni değişebilir.
- `import_model` model dosyasında servis düğümü varsa mevcut servise yazar; arayüzden servis seçip modele kaydetme yolu denenmedi.
- 2c0edd1 CI sonucu belirteçle okunamadı.
