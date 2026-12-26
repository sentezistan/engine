# Sentez Engine — sonraki geliştiriciye görev

Bu dosyayı çalışma talimatı olarak kullan. Depo sentezistan/engine. Amaç, geliştiricinin neyin çalıştığını Explorer’dan anlayabildiği, varsayılanları kaldırabildiği, kendi oyun sistemini yazabildiği bir motor.

## 1. Önce doğru sürümü bul

- PR #2 ve #3 birleşti. PR #4 için GitHub’daki güncel duruma bak. Açıksa feature/starter-character dalının en yeni commit’inden devam et. Birleştiyse güncel main’i kullan. Aynı değişiklikleri ikinci kez uygulama.
- AGENTS.md, docs/ROADMAP.md, PLAN.md, GAPS.md, CHARACTER.md ve TURN-NOTES.md sonunu oku. git status ile kullanıcı değişikliklerini ayır. Son Windows CI hatasını kaydet. Değişiklikten önce ve en sonda bash scripts/check.sh çalıştır, çıkış kodunu ve logu sakla. İnternet yoksa Cargo --offline veya CARGO_NET_OFFLINE=true kullan. Uzun logları tail ile göster.
- Son tam Linux denetimi kamerasız eski bir dosyada captured_press_blocks_camera_motion testinde durdu. CameraModule için yapılan son düzeltmeyi ve tüm paketi tekrar doğrula. GPU için Linux’ta Mesa 22.3.6 Lavapipe kullanılabildi. Windows performans eşiğini yükseltme. Workflow beklerken bağımsız işleri sürdür. En sonda doğru commit’in CI sonucuna bak.
- Rustudio referansı https://github.com/rustudio-org/rustudio . İncelenen sürüm 1c0e264. Önce ilgili kaynak ve Roblox Studio davranışını karşılaştır. Ölçüleri, olay sırasını ve bilinçli farkları belgeleyip bağımsız uygula. Kod, ikon veya varlık kopyalama.

## 2. Katmanları ayır

| Dosya | Sorumluluk |
|---|---|
| crates/sentez-dom/src/character.rs | Rig verisini doğrular, kök parça, Humanoid, Animator, mesh ve kemiklerden örnek model kurar. Yeni proje şablonunun üretiminde kullanılır. |
| crates/sentez-render/src/character.rs | İskelet ve mesh verisini çizime hazırlar. |
| crates/sentez-runtime/tests/character.rs | Otomatik regresyon testleri. Oyunun parçası olarak çalışmaz. |
| crates/sentez-luau/src/gameplay/ | Oyuncu yaşam döngüsü, klonlama, olaylar, Humanoid ve fizik bağlantısı. |
| data/gameplay/ | Düzenlenebilir başlangıç betiklerinin kaynakları. bootstrap.luau içeride kamera projeksiyon metotlarını kurar. |

Aynı dosya adını silme gerekçesi sayma. Her özel davranış için şu soruyu sor. Kullanıcı bütün örnek betikleri ve modeli sildiğinde bu işlev hâlâ gerekli mi? Kamera matematiği, fizik, Instance API’si ve olaylar gerekli. WASD, omuz kamerası, animasyon tercihleri ve hazır model kullanıcı tarafından değiştirilebilmeli.

## 3. Önce mantık hatalarını ara

Aşağıdaki maddeler sınanacak risklerdir. Kanıt olmadan hata veya tamamlandı diye yazma. Her bulguya kimlik ver. docs/GAPS.md içinde durum, önem, dosya ve fonksiyon, referans sürümü, en küçük tekrar adımları, beklenen ve gözlenen sonuç, test adı, düzeltme commit’i ve kalan sınır tut. Karakter ayrıntılarını docs/CHARACTER.md içine ekle. Her hata için önce kırmızı test, sonra küçük düzeltme, ardından aynı test ve komşu davranışlar. İlgisiz hatayı yalnız kaydet.

1. Veri kaybı. Yeni, eski ve klasör biçimli proje aç. StarterPlayer içini tamamen veya kısmen sil. Kaydet, kapat, aç, Play/Stop iki kez, Run ve Player dene. Yeni projelerde başlangıç işareti var. İşaretsiz eski yerlerde starters::ensure içerik üretebilir. Eski dosyayı sessizce değiştirmeden açık geçiş seçeneği tasarla. Restore komutunun başka klasörü veya aynı adlı farklı türü ezmediğini ve Undo ile döndüğünü doğrula.
2. Gizli kod. ensure, populate, restore, current_module, require, Clone, Destroy, set_runtime_property, varsayılan atama ve isim kontrollerini izle. Edit/Run sırasında istemci modülü çalışmamalı. Boş veya devre dışı yükleyici, özel Config ve yalnız kullanıcı LocalScript’i dene. Bir modül örneği yalnız bir kez çalışmalı. Eski kaydedilmiş modüller ve yeni yükleyicinin uyumluluğunu sınayıp veri kaybı olmadan geçiş sağla. Betiklerin Source okumasını ve Roblox erişim kısıtlarını incele.
3. Karakter. StarterCharacter olmasa da oyuncu oluşmalı. CharacterAutoLoads=false, özel Character, eksik kök, farklı PrimaryPart, Archivable=false, özel Motor6D ve standart dışı rig dene. İlk doğum, ölüm, elle LoadCharacter ve gecikmiş respawn çakışmasını ölç. Geçersiz kopya sağlam karakteri yok etmemeli. On yeniden doğmada olay, giriş, animasyon ve bağlantı sayılarını karşılaştır.
4. Kullanıcı ayarı. CameraType Scriptable/Fixed, özel CameraSubject, fare kilidi, imleç, FOV ve saydamlığın modül durunca geri verilmesini dene. Kalıcı PlayerGui kimliği ve betik çalışma sayısını, Backpack ve Tool kopyalarını, Stop sonrası temizliği ölç. Özel betiğin ayarını her karede motorun geri yazıp yazmadığını araştır.
5. Yanıltıcı API. Önceki taramada 299 sınıftan 171’i en az bir ekleme filtresini geçti, 37’sinde sınıfa özgü eksik metot görüldü. Güncel sayıyı tekrar ölç. Sound, VideoFrame, ParticleEmitter, Tool, TextBox ve ProximityPrompt için gerçek Luau çağrısı, olay ve görünür sonuç test et. Kayıtlı üye sayısını işlevsel destek sayma. Sessiz başarısızlık bırakma.

## 4. Ardından ürün sırası

- Karakter modül hiyerarşisi, Studio ve Player’da düzenlemelerin etkisi, Humanoid durumları, hareket, zoom, birinci şahıs, shift lock, Tool ve PlayEmote, animasyon geçişleri.
- Viewport’ta yalnız kontur, seçili ve seçilmemiş yüzey piksel karşılaştırması, hover ve kamera yön küpü. Küpe tıklama sahneye geçmemeli.
- Script Editor tamamlama, imza, çift kapama, end/until, girinti, yorum, bul/değiştir, tanı ve geri alma. Ardından Explorer sağ tık menüsü, Output seçim/kopyalama ve filtreler, üst bar ve aynı ölçüde önce/sonra görüntüleri.
- LocalScript CFrame:ToOrientation, ToEulerAnglesYXZ ve XYZ için dönüşü tekrar kurarak test et. Sonra kalan grafik farkları.

Yalnız motor. examples/ ve .github/ değiştirme. Yeni sabitleri data içindeki TOML dosyalarında tek kaynaktan yönet. DOM’a Luau veya egui ekleme. unwrap yalnız testte. audit_baseline yükseltme. Her alt maddeyi test edip ayrı commit yap. Author ve committer sentezistan <371982302+sentezistan@users.noreply.github.com>. Ek imza, force push veya doğrudan main push yok. PR ile ilerle. Süre azalırsa yeni işe başlama. docs/TURN-NOTES.md sonuna TAMAMLANMADI kaydı ekle. Kısa Türkçe raporda geçti, başarısız, çalıştırılmadı ve elle denenmesi gerekenleri ayrı yaz.
