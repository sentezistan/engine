# Özellik destek tablosu

Bu ilk tablo [49ab12f](https://github.com/solidsoldi/lele/tree/49ab12f) kaynak incelemesini kapsar. [Sınıf bildirimleri](classes.md) tek başına çalışma kanıtı değildir. Sıra kodları [iş planına](../ROADMAP.md) gider.

**Kısmi** uygulanmış davranışla birlikte bilinen bir eksik olduğunu, **açık** ilgili bağlantının kaynakta bulunamadığını, **doğrulanacak** uygulamanın bulunduğunu gösterir. **Doğrulandı** yazmak için ilgili test, Actions sonucu ve sınırları ekle. Durum yalnız satırdaki davranış için geçerlidir.

| İş | Özellik | Durum | Mevcut davranış | Açık kontrol |
|---|---|---|---|---|
| F1–F2 | RopeConstraint | Kısmi | Mesafe sınırı ve CurrentDistance | İp çizimi, Winch, Restitution |
| F1–F2 | RodConstraint | Kısmi | Uç mesafesi okunuyor | Çizim, sıkışma ve açı sınırları |
| F1–F2 | SpringConstraint | Kısmi | [Uzunluk ve kuvvet sınırı testleri](../../crates/sentez-physics/tests/constraints.rs) | Yay çizimi ve sınırların Actions sonucu |
| F3 | MeshPart | Doğrulanacak | [Yerel katı mesh ayrıştırma testleri](../../crates/sentez-runtime/tests/mesh_part.rs) | Büyük model, kütle merkezi ve atalet |
| U2 | CanvasGroup | Kısmi | [Kırpma maskesi](../../crates/sentez-dom/src/gui/canvas_group.rs) | GroupColor3 ve GroupTransparency |
| U2 | TextLabel ve TextButton | Kısmi | [Metin boyutu ve satır kaydırma](../../crates/sentez-render/src/gui/text_label.rs) | TextScaled ve RichText |
| K2 | Teams | Doğrulanacak | Üyelik, olaylar ve dengeleme | Yeniden doğuşta atama |
| E1 | ProximityPrompt | Kısmi | [BasePart, tuş ve mesafe](../../crates/sentez-luau/src/gameplay/user_input_service/proximity_prompt.rs) | Görsel istem, tutma, görüş, Model ve Attachment |
| E1 | ClickDetector | Kısmi | [Yakında sol tıklama](../../crates/sentez-luau/src/gameplay/user_input_service/click_detector.rs) | Hover, sağ tık ve imleç |
| R1 | ForceField | Kısmi | TakeDamage koruması | Visible efekti |
| R1 | BasePart.CastShadow ve MeshPart.DoubleSided | Açık | Özellikler tanımlı | Nesne bazında gölge ve arka yüz çizimi |
| R2 | Lighting | Kısmi | [ClockTime ve GlobalShadows](../../crates/sentez-render/src/lighting.rs) | Brightness, OutdoorAmbient, ExposureCompensation, FogStart ve FogEnd |
| R2 | Sky | Açık | Varsayılan gökyüzü | Özel Skybox yüzleri ve StarCount |
| R2 | Atmosphere ve BloomEffect | Kısmi | [Motor kalite ayarları](../../data/config/engine/render_quality.toml) | Sahne nesnelerinden canlı ayar |
| R2 | SunRaysEffect ve DepthOfFieldEffect | Açık | Sınıflar tanımlı | Görüntüye etkileri |
| L1 | CollectionService | Doğrulanacak | Canlı takip ve sorgu filtreleri | Silme ve yeniden bağlanma |

## F1 görsel regresyon senaryosu

1. Sabit iki parçanın Attachment uçlarını 6 stud ayır. Uzunluğu 10 olan görünür bir RopeConstraint bağla. Edit ve Play görüntülerinde orta nokta uçların altında olmalı.
2. Aralığı 10 stud yap. İp düzleşmeli. Kamerayı döndürünce uçlar bağlantı noktalarından ayrılmamalı.
3. Visible kapalıyken ip kaybolmalı, CurrentDistance değişmemeli. Tekrar açıp bir ucu kaldırınca çizim kaybolmalı ve sonraki kare hata vermemeli.
