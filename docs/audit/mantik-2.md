# İkinci mantık denetimi

Kök `4575210`. A01–A32 (`mantik.md`) tekrarlanmadı. Yalnız testle yeniden üretilen bulgular "hata" sayıldı. Kaydet/yükle, geri al/yinele, Play→Stop, içe aktarma, fizik ve bozuk varlık yolları tarandı.

## Doğrulanmış hatalar (önem sırasıyla)

|ID|Önem|Alan|Başlık|Kanıt (test ile üretildi)|Etki|
|---|---|---|---|---|---|
|B01|YÜKSEK|Kayıt|Sonlu olmayan sayı (NaN, ±inf) kaydedilir, dosya bir daha açılmaz|`crates/sentez-project/tests`: `Transparency`, `Size` (Vector3) ve öznitelik NaN iken `place::to_json` başarılı, `from_json` `invalid type: null, expected f64` ile tüm dosyayı reddeder|Özellik paneline `nan`/`inf` yazmak yeterli. Kayıt "başarılı" görünür, atomik değişim iyi dosyanın yerine okunamaz dosyayı koyar: tüm sahne kaybolur.|
|B02|YÜKSEK|Studio|Çıkış kaydedilmemiş değişiklikte sormuyor|`template_picker::probe_exit...`: `dirty` iken `run_action("file.exit")` `quit = true` yapar. Otomatik kayıt yok. Proje değiştirme ve kapatma soruyor, Exit sormuyor.|Kaydedilmemiş çalışma tek tıkla kaybolur.|
|B03|ORTA|Geri al|Silme/taşıma geri alınca kardeş sırası bozuluyor|`crates/sentez-dom/tests`: `SetParent` işlemi eski dizini tutmuyor; geri alınan nesne ebeveynin sonuna eklenir|Sıra Explorer'da ve kayıtta kalıcı değişir (betik/arayüz sırası, `GetChildren` sırası).|
|B04|ORTA|Kayıt|62 ve daha derin iç içe ağaç kaydedilir, yüklenemez|`deep_nesting_survives_save_and_load`: derinlik 62'de `from_json` serde_json özyineleme sınırına takılır|B01'in aynı sınıfı: yazılan dosya okunamaz.|
|B08|ORTA|Fizik sorgusu|Sorgu, sorgudan hemen önce taşınan Part'ı adım atılmadan görmüyor|`sentez-physics/tests/query_sync.rs`: `a_part_moved_right_before_the_query_is_seen` eski kodda `Target` yerine eski konumu döndürür (rapier collider konumu yalnız adımda güncelleniyordu)|Betik `part.Position = ...` ardından aynı karede `workspace:Raycast` eski yeri vurur. Düzeltildi (0700065), testle.|

## Denenip hata çıkmayanlar

- Play→Stop: betik ad, konum, öznitelik, etiket, silme, yeni nesne, Workspace/Lighting değerlerini değiştirir; Stop sonrası `place::to_json`, `dirty`, seçim ve geri al etiketi aynen döner (`stop_returns_the_scene_and_the_editor_state_exactly`).
- Şablonların kaydet→yükle→kaydet çıktısı bayt bayt aynı; öznitelik, etiket, Ref, metadata ve `i64::MAX` korunur.
- İçe aktarma: bozuk indeksli glTF/OBJ `catch_unwind` ile okunur hata olur (mevcut testler).
- G2 aralığı testleri (budget, player, studio session) geçti.

## Şüpheler

|Şüphe|Durum|Kanıt|
|---|---|---|
|Pencere kapatma düğmesi (`close_requested`) işlenmiyor|AÇIK (kısmen)|B02 `close_guard` ve Exit testli, olay yalnız egui girdisiyle simüle edildi; gerçek pencerede X denenmedi|
|`pack::read_payload` uzunluk taşması (B05)|KAPALI|`pack::tests::a_trailer_length_that_overflows_is_not_a_payload` (e65dc13)|
|Geri alınan ilk atama açık varsayılan yazıyor (B06)|KAPALI|`sentez-dom/tests/history_props.rs`: `undo_of_a_first_assignment_leaves_the_property_unassigned`, `undo_of_a_second_assignment_restores_the_earlier_explicit_value` (01da080)|
|`import_model` servis düğümlü dosyada canlı servise yazıyor (B07)|KAPALI (dosya yolu), AÇIK (arayüz)|`sentez-project/tests/roundtrip.rs`: `a_model_file_with_a_service_never_writes_into_the_live_service` (d315217); arayüzden servis seçip modele kaydetme yolu elle denenmedi|
|2c0edd1 CI sonucu|AÇIK|belirteçle okunamadı|

## Düzeltme durumu

- B01 + B04 (83dc6a0): `place::to_json` ve `selection_to_json` çıktıyı geri okuyabildiğini doğrulamadan yazmaz; `ProjectError::Unreadable` hatanın yolunu (örn. `"Size" > "Vector3" > "x": null`) söyler, mevcut dosya dokunulmaz kalır. Sınır: 62+ derinlikteki ağaç artık kaydedilemez (reddedilir), kaybolmaz; derinlik sınırını kaldırmak yığın taşması riski taşıdığı için yapılmadı. Daha önce NaN ile kaydedilmiş dosyalar hâlâ açılmaz.
- B03 (d845cb2): `Op::SetParent` eski dizini tutar, geri alma kardeş sırasını geri koyar. Testler `sentez-dom/tests/history_order.rs`.
- B02 (0aece38): Exit ve pencere kapatma, `dirty` iken mevcut "Discard" onayını açar. Testler `template_picker` (Exit onayı, `close_guard` CancelClose). Gerçek pencerede X düğmesi elle denenmedi; `eframe`in `close_requested` olayı yalnız egui girdisiyle simüle edildi.
- Açık kalanlar için yukarıdaki Şüpheler tablosu.
- Doğrulama: `sentez-project`, `sentez-dom`, `sentez-luau`, `sentez-runtime`, `sentez-physics` testleri tam geçti; `sentez-studio` filtreli (`session`, `template_picker`, `tree_ops`, `viewport::parity`, `play`) 54/54; clippy `-D warnings` sentez-project, sentez-dom, sentez-studio temiz. Tam `cargo test --workspace`, GPU testleri ve Windows CI çalıştırılmadı (bu ortamda 1 GB bellek; tam Studio arayüz karesi çalıştırmak bellek yetmediği için denenemedi).
- B08 (0700065): `PhysicsWorld::sync` revision değişmediyse işi atlar ve değişince Part gövde konumlarını collider'lara yayar. Testler `sentez-physics/tests/query_sync.rs` (15) ve `sentez-luau/tests/physics_query_sync.rs` (2): taşıma, boyut, ekleme, silme, Workspace dışına alma, CanQuery, CanCollide, Massless, eklem, NoCollisionConstraint, eski değere dönme, yeni dünya (Play yeniden başlatma), düşüp silinen Part, grup değişikliği. Düşen Part silmeyi atlayan koruma ve konum yayılımı mutasyonla/eski kodla denendi, test düşüyor.
- Doğrulama (0700065 sonrası, crate crate): `cargo clippy -p <crate> --all-targets -- -D warnings` ve `cargo test -p <crate>` sentez-types, -dom, -reflection, -anim, -project, -import, -physics, -luau, -runtime, -render, -player, -cli, -studio için hata vermedi (studio 263 geçti, 2 ignored). Çalıştırılmadı: GPU testleri (`required-features`), Windows CI.
