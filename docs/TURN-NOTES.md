Eski bölümler: [archive/TURN-NOTES-2026.md](archive/TURN-NOTES-2026.md).

# Arayüz 1:1 turu (başlangıç 6b842a1)
- 1: Sağ tık menüsü `ui/widgets/popup_menu.rs` (Explorer, Output, Assets): içerik genişliği (min 200), tek sağa hizalı kısayol sütunu, hover alt menü (yana, ilk satır hizalı), testli. `shots/context-menu.png`; ölçüler `widget_metrics.toml` `popup_*`.
- 2: Yön küpü yeniden: 92×92, sağdan 100, yuvarlatılmış gövde, yüzeyle dönen yazı, hover, eksenler, oklar. `shots/view-cube.png`. İki madde de gerçek pencerede denenmedi.
- 3: Stüdyonun kendi başlık çubuğu (`chrome/title_bar.rs`, `data/config/window.toml`): menüler, ortada yer adı, küçült/büyüt/kapat (kapat hover kırmızı), sürükle/çift tık, 4 px kenardan boyutlandırma; kapatma kaydedilmemiş uyarısından geçer; Studio Settings "Use the system title bar". `shots/title-bar.png`.
  TAMAMLANMADI: Windows 11 Snap Layouts açılır kutusu (büyüt düğmesinde hover; Win32 subclass gerekir). Windows'ta hiç denenmedi (snap, DPI, büyütülmüş pencere dahil).
- 4: Gezgin/Properties okları dolu üçgen, Properties yazısı 12.5, Output başlığı çöp + dişli (kopyala sağ tıkta), panel başlığında "ayrı pencerede aç" (`dock/popout.rs`, işletim sistemi penceresi; kapatınca yerine döner). `shots/ui-panels.png`.
  TAMAMLANMADI: ayrılmış pencereler yerleşim dosyasına kaydedilmiyor; Toolbox/Terrain/Character panelleri yok (motor özelliği gerekir); ayrı pencere gerçek pencerede denenmedi.

# Studio ve motor (18dc4ac sonrası)
- 4.1 Sentez logosu oynatma satırından File önüne taşındı. Menü satırı 28, başlık 32 punto.
  Başlık ölçüleri için menu_mark_fits_caption eklendi.
- 4.2 Menü ve metin renkleri 1c0e264 kaynak değerlerine alındı. Ribbon seçimi üzerindeki parlaklık çarpanı kaldırıldı.
  widget_states_follow_palette açık menü, hover, seçim ve arka planı denetler.
- 4.3 Aynı araç komutu tekrar verilince seçim kalkar. Play araçsız başlar, Stop eski araca döner.
  tools_toggle_and_play_restores_edit_tool beş komutu denetler.
- 4.4 inserted_gui_has_visible_bounds Frame için 0×0 ile başarısız oldu. Ekleme kuralları TOML'da, tüm GuiObject arka planları ortak çizimde. Play'de araç seçilince birincil tuş oyundan ayrılıyor.
  TAMAMLANMADI: Görsel içerik ve özel sınıf çizimleri, farklı DPI ve üst inset eşliği.
- 4.5 Tek panelde düz panel_dark başlık, diğer yapraklarda dar sekme. only_lone_panels_get_headers kapsamı denetliyor.
  X11'de File önündeki tek logo, Select kapalı durumu, başlıklar ve sayaç Edit/Play görüntüleri incelendi. TAMAMLANMADI: Bire bir piksel eşliği.
- X11 Player sayacı tıklamada 1 oldu. Önceki Mesa ile MSAA ve cam testleri kırmızıydı, Mesa 26.1.6 lavapipe ile ikisi geçti.
  TAMAMLANMADI: Toplu test sürüyor. Menü açma testi logo yerine File düğmesini hedefleyecek şekilde güncellendi.
- 4.6 Regex ve yakalama grupları, All Scripts satır bağlantıları, TOML snippet'leri (fnlocal, ifthen, forip) tamamlama listesinde.
  TAMAMLANMADI: Çoklu snippet durakları yok. X11'de ScreenGui seçim tutamakları shots/gui-selected-x11.png içinde.
  67 editör testi geçti. TAMAMLANMADI: Gerçek pencerede betik sekmesi açma denemesi sahnede kaldı, arama çubuğu görsel onayı açık.
- 4.6 X11 tekrarında Explorer üzerinden Main açıldı, Ctrl+F ve All Scripts görünümü shots/editor-x11.png ile kontrol edildi.
  4.1–4.5 için Mesa 26.1.6 ile 12 GPU, 10 skin ve 3 performans testi geçti. 10 bin parça eşiği aynı.
- 4.7 BallSocket salınımı için iki açısal eksen Rapier koni sınırına bağlandı. X ekseni twist ayarları ayrı.
  TAMAMLANMADI: Çapraz salınım ve serbest twist için ball_cone_limits_diagonal_swing_without_locking_twist doğrulaması bekleniyor.
- 4.8 CFrame XYZ ve YXZ dönüş sıraları, ToOrientation ve eş kurucular. Tekil açılar ve matris çarpımları için Luau testi eklendi.
  TAMAMLANMADI: Mevcut oyunlarda birleşik açı uyumluluğunun doğrulanması.
- 4.8 Paketleme, assets ağacını alt dizinlerle hedefin yanına kopyalar. Player, gömülü oyun için yürütülebilir dosyanın klasörünü kullanır.
  TAMAMLANMADI: Paketleme testi çalıştırılacak. Sembolik bağlantılar taşınmaz.
- 4.8 İskeletli seçimde shader ile aynı kemik matrislerinden üçgen testi kullanılıyor. Tıklama, sürükleme ve hover poz verisi alıyor.
  TAMAMLANMADI: pick_tracks_palette_motion ile eski ve yeni konumu ve gerçek pencere davranışını doğrula.
- 4.8 Pop-out panellerin işletim sistemi konumu ve iç boyutu yerleşim JSON'unda saklanıyor. Eski dosyalarda pencere listesi boş.
  TAMAMLANMADI: Negatif koordinat dönüş testi ve çok monitörlü gerçek pencere kontrolü.
- 4.8 Kamera betiği oyuncunun mesafe sınırlarını ve birinci şahıs kilidini kullanır. Animate geçişlerinde bitiş geri çağrıları oynatım kimliğini denetler.
  TAMAMLANMADI: Birinci şahıs ve kısa düşüş testleri ile fare hissi doğrulaması.
- 4.8 Humanoid düşme ve ragdoll olayları, ayağa kalkış, ayrılan oyuncunun yeniden doğma iptali ve Tool kuşanma, bırakma, etkinleştirme API'leri eklendi.
  TAMAMLANMADI: Tool tutuş eklemi, otomatik giriş, karakter ve yeniden doğma regresyonlarının çalıştırılması.
- 4.8 Clippy'nin sabit uzunluklu üçgen dizisi uyarısı için as_chunks kullanıldı.
  4.1–4.5 Studio 320 geçti, 6 mevcut test yok sayıldı. Referans ölçülerinden hesaplanan File tıklaması geçti.
- 4.8 ControlModule kuşanılan Tool için yapılandırılan girişe, ManualActivationOnly ve odak kaybına bakıyor.
  Hedefli 14 regresyon geçti. TAMAMLANMADI: Otomatik giriş testi ve tüm çalışma alanı denetimi sürüyor.
- IL-04 dalında 33 karakter testi geçti. 398b46d değişiklikleri, yeni karakter testleri de korunarak motor WIP dalına aktarıldı.
  TAMAMLANMADI: Birleşik sürümün fizik, çalışma zamanı ve Studio testleri bitmeden main'e alınmayacak.
- 4.4 Rustudio mech.rs üst boşluğu 58. Studio Insert, IgnoreGuiInset=false yazar. Açık false ortak düzen ve isabet alanını küçültür, eski kayıtlarda eksik değer tam ekran kalır.
  TAMAMLANMADI: Yeni ölçek, tıklama ve Insert testleri ile yerel pencerede inset doğrulaması bekleniyor.
- 4.8 Kamera, saydamlık değiştiricisini ilk değere geri alır. Betiğin kamera geçişi sırasında yazdığı farklı değer korunur.
  Kilitli birinci şahıs testi önceki değerin korunmasını da denetliyor. Karakter ve GUI davranışları CHARACTER.md içinde güncellendi.
- Yön küpü: perspektifli, köşeleri paylaşan tam yüzler; her açıda kapalı olduğu alan testiyle denetleniyor.
- GUI: ImageLabel/ImageButton (project:// görsel, ScaleType Stretch/Fit/Crop), ScrollingFrame (tekerlek, kırpma, çubuk), UICorner, UIListLayout, UIPadding, AbsolutePosition/Size/ContentSize ortak yerleşimde. X11'de Play: shots/gui-play-x11.png; TextButton tıklaması sayacı artırdı.
  Zemini olmayan denemede sayaç sıfırlanıyordu: karakter boşlukta ölüp ResetOnSpawn GUI'yi yeniliyor (hata değil).
  TAMAMLANMADI: Slice/Tile, liste Wraps/Flex, UIGridLayout, yuvarlak köşeli kırpma, görünmeyen öğelerin Absolute değerleri, sürükleyerek kaydırma.

# Tutuş, GUI ve arayüz turu (başlangıç 272728d)
- 1 T pozu: tek seferlik iniş/sıçrama klibi bitince yerine geçen olmadan sönüyor, bağlama pozu görünüyordu; Animate klip bitmeden devrediyor, ilk karışım solmadan başlıyor. Test `runtime/tests/grip.rs`. Eski kayıtlı Animate kaynakları Restore ile güncellenir.
- 2 Tool: `RightGrip` (iskelette RigidConstraint, parça elde Weld), Grip*, bırakma/ölüm temizliği, 1-9 ve Backspace (ControlModule). Kemik üzerindeki RigidConstraint Tool'suz da çalışır (`luau/src/joints.rs`).
- 3 GUI: Slice/Tile, Wraps/Flex, UIGridLayout, CanvasGroup yuvarlak kırpma, görünmeyenlerin Absolute değerleri, sürükleyerek kaydırma.
  TAMAMLANMADI: CanvasGroup metni yalnız dikdörtgen kırpar; iç içe maskede yalnız en yakını.

# Düzen turu (başlangıç 42a6bea)
- A1–A6 bitti: docs/CODE-MAP.md, AGENTS.md yerleşim kuralları, CLEANUP.md, sınıf adlı dosyalar, 500+ satır bölmeleri, data/config/{studio,engine,player}. Test 757 geçti / 8 atlandı, önce ve sonra aynı.
- audit: taban 399 → 399 (yollar taşındı). audit-data.py ve sentez-types/build.rs artık classes/ alt klasörlerini tarıyor.
- Sırada: B1 yön küpü, sonra B2–B5 (gerçek pencere, Xvfb).
- B1: yön küpü Rustudio ölçülerine alındı (view_cube.toml); Xvfb gerçek penceresinde 3 açı bakıldı. TAMAMLANMADI: yuvarlatılmış köşeli gövde; Windows'ta denenmedi.

## Tur: konsolsuz exe, sınıf dosyaları, arayüz

- Studio ve oynatıcı release'te konsolsuz; hata/panik `sentez.log` ve `panic-*.log` dosyasına, açılış hatası pencereye. Terminalden `bench` için üst konsola bağlanılıyor. Sırada: sınıf dosyaları düzeni.
  TAMAMLANMADI: Windows'ta denenmedi (`bench` çıktısı, `start /wait` ihtiyacı).
- Sınıf dosyaları: kısıt sınıfları ayrı dosyada, `common/` ve `extra.rs` kaldırıldı; Backpack, ForceField, CanvasGroup, Tool tutuşu, Lighting, ModuleScript, Decal ayrıldı. 758 test geçti. audit baseline yeni yollara taşındı (399, artmadı). Sırada: CODE-MAP/GAPS.
  TAMAMLANMADI: `Debris.AddItem` hâlâ ortak `prelude.luau` içinde (tek Luau parçası; bölmek yükleme düzenini değiştirir).
- CODE-MAP güncellendi (ad çakışmasından "kısmi" sayılan AngularVelocity, Rotate, Selection, Studio, Fire düzeltildi); GAPS/ROADMAP/CHARACTER kırık yolları düzeltildi; AGENTS.md `common/` kuralı değişti. clippy ölü kod göstermiyor; silinen davranış yok. Sırada: yön küpü ve arayüz.
- Yön küpü yuvarlatılmış gövde (`corner_radius` view_cube.toml); gerçek pencerede 3 açı: `shots/view-cube-rounded.png`. Sırada: arayüz.
  TAMAMLANMADI: Windows'ta görülmedi.
- Arayüz (gerçek pencere, Xvfb + lavapipe; `shots/ui-window-*.png`): Dosya menüsünde içe/dışa aktarma Exit'in altındaydı, referans sırasına alındı. Lighting'i yalnız seçmek projeyi kirletiyordu (kaydırıcı `GeographicLatitude`'ü yuvarlayıp yazıyordu), düzeltildi + test.
  TAMAMLANMADI: 1:1 piksel karşılaştırması bitmedi. BrickColor satırı "0" gösteriyor (palet yok). Referanstaki Plugins/Help/Terrain/Character/Toolbox yok. Xvfb yakalaması bir kare geriden gelebiliyor.
- Snippet'ler çoklu durak (`$1 $2 $0`) ve Tab (script_editor/snippet.rs) + testler. Sırada: regex, tüm betiklerde arama, undo/redo gerçek pencerede.
  TAMAMLANMADI: Gerçek pencerede Tab durakları denenmedi (yalnız birim testi).

## Tur: sınıf dosyaları, gerçek pencere, doğrulama (başlangıç 0454a39, CI yeşil)
- Bölüm 1 bitti: Attachment, Bone, Debris, GuiButton, MeshPart, NoCollisionConstraint, PlayerScripts, UIFlexItem, WedgePart sınıf dosyasında; kalan 15'i CODE-MAP'te "kendi kodu yok". Linux'ta 762 test geçti / 8 atlandı. Sırada: Script Editor gerçek pencerede.

## Tur: gerçek pencere ve doğrulama (başlangıç 042099a, CI yeşil)
- Gezgin oku "Baseplate seçiyor" hatası gerçek değil: ok yalnız açıp kapatıyor. Seçim, küçültülmüş ekran görüntüsünden alınan koordinatla viewport'a (gri zemin = Baseplate) tıklanınca oluyordu. Kod değişmedi.
- BrickColor "0": `BasePart.BrickColor` artık `Color`'a en yakın palet numarası, yazınca `Color` değişir; palet `data/config/engine/brick_colors.toml`.
- CanvasGroup: iç içe tüm maskeler uygulanıyor, metin de yuvarlak kırpılıyor. Sırada: gerçek pencere kontrolü, Script Editor.

## Tur: liste 1-11 (başlangıç 17fc6b3, CI yeşil)
- 1 bitti: BaseScript.Enabled, kayıtlı Disabled'ın tersi (değer de yanlıştı); test virtual_props. Sırada: 2.
- 2 kod bitti: $1x grubu, All Scripts aynı eşleştirici, sonuç tıklanınca arama kalıyor, alanlarda F3/Ctrl+F/H; tek undo testli. Sırada: pencere kontrolü.
- 4 bitti (test): birinci şahısta gövde kameraya dönüyor, eldeki Tool görünür, Decal parçayla gizleniyor. Eski kayıttaki CameraModule için Restore gerekir.
- 5 bitti (test): odak kaybında tek seferlik bırakma; basılı sol düğmeye End. TAMAMLANMADI: UIS.WindowFocused ateşlenmiyor.
- 6 bitti (test): sürükleme kutusu görünen poza göre; tıklama mesh'in bütün çizimlerine bakıyor. TAMAMLANMADI: kutu eklem sınırlarından hesaplanan yaklaşık AABB.
- 7 bitti (test): Studio Export assets/ klasörünü hiç kopyalamıyordu; atlanan bağlantı ve eksik project:// asset bildiriliyor. Sırada: taşınan çıktıyı gerçek çalıştırma.
- 8 bitti (test): negatif konum korunuyor, monitör dışı pencere ana pencerenin yanına; bozuk/eski dosya testli. TAMAMLANMADI: monitör denetimi yalnız Windows'ta (MonitorFromRect), orada denenmedi.
- 9 bitti (test, 50 respawn sabit): yok edilen script'in bağlantı ve beklemeleri düşüyor, Animator track'leri yok ediliyor. Sırada: 3, pencere kontrolleri.

## Tur: liste 1-6 (başlangıç fd04d90, CI yeşil)
- 1: T pozu güncel main'de Linux gerçek penceresinde üretilemedi (ilk/ikinci Play, Output boş); respawn ve havada doğma testleri eklendi (grip.rs). Eski kayıtlı projede eski Animate kopyası olabilir. Sırada: 2.
  TAMAMLANMADI: neden bulunamadı; Windows'ta denenmedi.
- 2: hata değil: maskesiz, CanvasGroup, iç içe ve ScrollingFrame içi düğme gerçek pencerede `Activated` veriyor (shots/canvasgroup.png); Studio'da GuiInset yok, koordinata 58 eklenmemeli. Sırada: 4.
  TAMAMLANMADI: GUI düğmesine basış UIS.InputBegan'ı (gameProcessed=true) ateşlemiyor.
- 4 bitti (test): WindowFocused, odak (veya viewport) geri gelince bir kez ateşleniyor. Sırada: 3, 5.
- 1. GUI basışı UIS.InputBegan olayını gameProcessed=true ile gönderir. Oyun eylemlerine geçmez.
  Basış ve bırakma sırası için regresyon testi eklendi. Windows penceresinde denenmedi.
- 2. Regex Replace All için $1, geçersiz desen ve tek geri alma testleri eklendi.
  All Scripts bağlantısı, satır konumu ve aramanın korunması egui girdisiyle sınanıyor. Gerçek pencere denenmedi.
- 3. Paketlenen test programı assets ile taşınıyor ve başka çalışma dizininden açılıyor.
  Kaynak görsel kaldırıldıktan sonra project:// görseli render katmanında okunuyor. Player penceresi denenmedi.
- 4. rustudio-org/rustudio 1c0e264, src/output_panel.rs ve crates/rustudio-engine/src/theme.rs salt okunur karşılaştırıldı.
  Output mesaj renkleri, kontrol yüksekliği ve arama genişliği TOML'da güncellendi. Gerçek pencere denenmedi.
- 5. IL-04 düzeltmesi ve kalan T pozu, kutu seçimi ve monitör sınırlamaları GAPS.md içinde güncellendi.
  wip dalları için silme önerisi eklendi. Hiçbir dal silinmedi.
- Yön küpü yerel Studio mesh ve yüzlerini arar, eksikse eski çizimi kullanır. View menüsünden gizlenebilir.
  Sentetik mesh ve yüz sınırı testleri eklendi. Gerçek pencere ve kurulu içerik denenmedi.
- Properties araması kenar boşluklarını kırpar. Assembly açık başlar, Permissions sona gelir, sınıfa göre alanlar süzülür.
  CanCollide değişimi ve undo sonrası CanQuery görünürlüğü için test eklendi. Özel Origin ve Pivot satırları açık.
- RunService.IsRunMode artık Studio Run modunu ayırt eder. IsStudio editör oturumunu bağımsız oyun oturumundan ayırır.
  Edit, Play, Run ve bağımsız Play için Luau testi eklendi. Tek süreçli istemci ve sunucu ayrımı açık.
- Explorer ve Properties arama kısayolları ayarlanabilir. Kapalı panel tekrar açılır, etkin sekme seçilir.
  Tekrarlı açma testi eklendi. Standart ribbon ölçüleri ve Explorer girintisi eşleşti, gerçek odak geçişi denenmedi.
- Menü ve Properties için kısayol etiketi okuma tek yerde toplandı. Bağlanmamış ve eksik eylem ayrımı test edildi.
  Yön küpü ayrıldıktan sonra crates içindeki 545 Rust dosyasının en uzunu 499 satırdı.
- Kısayollar yükleme ve ayar kaydında ayrıştırılıp sıralanıyor. Etiketler aynı tabloyu paylaşıyor.
  Boş atama ve değiştirici önceliği için test eklendi. Performans ölçümü yapılmadı.
- Model.GetPrimaryPartCFrame ve SetPrimaryPartCFrame ana parçanın CFrame değerini kullanıyor. PivotTo ile taşıma hesabı ortak.
  Eksik ve silinmiş ana parça, PivotOffset ve döndürülmüş kardeş parça konumu için Luau testi eklendi.
- Kurulu içerik yolları TOML'a taşındı. Mesh 5 başlığı en az 32 bayt olmalı.
  Sabit dosya biçimi ve geometri sayıları için dosya bazlı audit gerekçeleri eklendi. Baseline değişmedi.
- PARITY.md içine 299 sınıf tanımı ve panel karşılaştırma sırası eklendi. Yeni sistem gerektiren sınıflar listeye ayrıldı.
  Metot adayları statik aramadan geliyor. Pencere ve sınıf davranışı doğrulanmamış satırlar açık tutuldu.
- Dosyalar için satır sınırı kaldırıldı. Explorer sürükleme kodu ortak bileşeni doğrudan kullanıyor. Sekme ve çalıştırma seçimi chrome içinde.
  RunService kayıtları tek girişte toplandı. Render adımı yalnız bağlama, kaldırma ve çağırmadan sorumlu. Davranış değişikliği amaçlanmadı.
- Yön küpü önce proje içindeki .local/StudioContent dizinine, sonra kurulu Studio sürümlerine bakar.
  Mesh 2.00 ve 12 yüz dokusu yalnız yerelde tutulur. Pencerede denenmedi.
- 180 kullanılmayan sınıf tanımı çıkarıldı. 119 sınıf ve bunların içindeki 19 servis tekil dosyalara ayrıldı.
  Kalıtım, test, şablon ve çalışma zamanı bağımlılıkları korundu. Sınıf kaydı için regresyon testi eklendi.
- Animator ve AnimationTrack metot kayıtları uygulamaların bulunduğu dosyalara taşındı. Humanoid ortak yükleyiciyi kullanır.
  İki yükleme yolu ve AnimationTrack.Play kaydı için test eklendi.
- CODE-MAP ve PARITY aktif 119 sınıfın dosya yollarını gösteriyor. 19 servis bu toplama dahil.
  Önceki sınıflandırmada 44 çalışan ve 38 kısmi kayıt vardı. 37 bağımlılık ayrıca gösteriliyor.
- Basic.mesh ve 12 yüz dokusu data/studio/view_selector altından Studio derlemesine gömülür. Disk araması ve tekrar deneme kaldırıldı.
  Mesh ile normal ve hover görsellerinin çözümlenmesi için test eklendi. Gerçek pencere denenmedi.
- Uygulama adı ana sayfa, pencere, Hakkında, ayarlar ve paket açıklamasında Sentez Engine olarak birleştirildi.
  Ana sayfa ve pencere adı tutarlılığı için test eklendi. Crate adları değişmedi.
- Play içinde Script ve LocalScript farklı RunService tarafları bildirir. Izgara ve yön küpü menü işaretleri durumu izler.
  CanQuery ortak seçimde yalnız tüm parçalar çarpışmasızsa görünür. İki sıra için test eklendi.
- Sınıf dosyaları derlemede sıralanarak kaydedilir. Elle tutulan 119 satırlık liste kaldırıldı.
  Kaldırılmış 15 türün imzaları ExternalClass olarak ayrıldı. Düzenlenemez başvurular gizlendi ve imza bütünlüğü testi eklendi.
- Frame düzenlemesinde en yakın tutamaç, ölçeği koruyan sürükleme, Shift oran kilidi, Ctrl simetri ve ok tuşları eklendi.
  Küp giriş alanı ayrıldı, dönüş odağı Camera.Focus ile aynı uzaklığa alındı. Gerçek pencere denenmedi.
- GUI seçim tutamaçları köşeli, etkin tutamaç sarı. Grid içindeki nesneler sürüklemeye kapalı.
  Listede yerleştirme çizgisi ve bırakınca tek geri alma ile LayoutOrder düzenlemesi eklendi. Canlı sıralama henüz yok.
- Editör döngüsünde bekleyen komutlar, oturum adımı ve Escape ayrı fonksiyonlarda. Duraklatma Play oturumunda.
  Animasyon özellikleri ve kemik pozları ayrıldı. Yön küpü yedek çizimi ayrı modüle alındı, CODE-MAP güncellendi.
- Tek GUI seçimi için AnchorPoint tutamacı, Shift ile yakalamayı kapatma ve Position telafisi eklendi.
  Sabit ekran sınırları ve tek undo için test eklendi. Döndürülmüş nesneler ve UIScale ayrıca ele alınmalı.
- Frame hareketinde ve boyutlandırmada ebeveyn ve kardeşlerin kenar ve merkezlerine yakalama eklendi.
  Hedefler sürükleme başında toplanıyor. Shift yakalamayı, Ctrl simetrik boyutlandırmada kenar yakalamasını kapatıyor.
- GUI yerleşimi model, belge, sürüm ve viewport boyutu sabitken yeniden kullanılıyor. Son önizleme ayrı tutuluyor.
  Boyut değişimi, Visible ve undo için önbellek testi eklendi. Hız ölçülmedi.
- Çoklu GUI seçimi grubu taşıma ve boyutlandırma sırasında korunuyor. Önizleme modelden ayrı, bırakma tek undo.
  Liste ve grid konumunu elle taşımama, karma Scale ve Offset değerlerini koruma ve çoklu taşıma testi eklendi.
- TextBox tek, TextLabel ve TextButton çift tıklamayla yerinde düzenlenebilir. Escape iptal eder, çok satırlı TextBox Enter kabul eder.
  Düzenleme sırasında eski metnin çift çizimi engellendi. Tıklama türü, iptal ve undo testi eklendi.
- GUI seçim çubuğunda Scale ve Offset dönüştürme, ortalama, doldurma, ZIndex ileri ve geri, çoğaltma ve silme eklendi.
  Ölçüler, renkler, simgeler, sıra ve metin TOML içinde. Dönüşüm, simgeler ve undo için test eklendi.
- GUI etkileşim testleri viewport/gui_edit/tests.rs içine taşındı. CODE-MAP yeni modülleri gösteriyor.
  Grup boyutlandırmada sabit köşe, iki farklı birim ve tek undo için ek regresyon testi yazıldı.
- GUI için kalan referans farkları ve uygulanacak sıra docs/PARITY.md içine yazıldı.
  Windows kontrol listesi aynı belgede. Yerel derleme, test ve pencere denemesi yapılmadı.
- RunService taraf ayrımında yanlışlıkla kaldırılan step_id ve always_false geri getirildi.
  GetPhysicsStepId, IsTeamTest ve IsResimulating çağrılarına regresyon testi eklendi.
- GUI AnchorPoint modülünde kullanılmayan Vec2 içe aktarımı kaldırıldı.
  Clippy uyarı seviyesi korunuyor. Windows kontrolü Actions üzerinde.
- Windows CI komutlarında yalnız sentez-studio ve sentez-render için dev optimizasyonu kapatıldı.
  Yerel ve release ayarları, bağımlılık önbelleği ve kontroller aynı. Süre farkı ölçülmedi.
- Windows CI tekrar Cargo.toml optimizasyonlarını kullanıyor. --no-fail-fast diğer test paketlerindeki hataları aynı koşuda gösterir.
  Luau kapsam testi eski 600 eşiği yerine sınıf başına fonksiyon adlarını ve toplamları doğruluyor.
- Instance.new otomatik tamamlama testi Pa için kayıtlı Part sınıfını bekliyor.
  GUI sürükleme testi piksel hesabında f32 yuvarlamasını kabul ediyor. Escape, konum ve undo kontrolleri korundu.
- Explorer ekleme listesi ekrana göre sabit yükseklik kullanıyor. Arama ve Enter aynı karedeki sonucu kullanıyor.
  Recommended için yerel ekleme kuralları ve referans testlerinde belirtilen sınıflar filtreleniyor. Studio XML kapsamı birebir değil.
- ScreenGui üst boşluğu konum hesabında korunurken taşan çocuklar viewport sınırına kadar çiziliyor. Üst şeride hit testi eklendi.
  Ekran kenarı ve merkezine yakalama, sürüklemede dört cetvel ve konum etiketi eklendi. Alt araç çubuğu varsayılan olarak gizli.
- Edit metni nesnenin rengini ve iki hizalamasını kullanıyor. Varsayılan giriş çerçevesi kaldırıldı.
  Play TextBox metin girişi, ClearTextOnFocus, TextEditable, Focused, FocusLost ve GetFocusedTextBox desteği eklendi. Windows denenmedi.
- Yön küpünün ortam ve yön ışığı kanalları referanstaki sırayla normalize ediliyor. Gövde ve etiket alfa değerleri zaten 128 ve 204 idi.
  Aydınlık ve gölgeli köşe renklerine test eklendi. Görsel farkın kapandığı pencerede doğrulanmadı.

## Explorer ve Properties — referans 1c0e264
- 57da829: Recommended izinlerden ayrıldı. ServerScriptService altında Part, karma grup, taşıma ve yapıştırma testleri eklendi. Eski aile yasakları yerine kök, servis ve döngü korumaları sürüyor.
- 64134e2, 9222161, fc27a50: slider, sayı girişi, bileşen hassasiyeti, kategori sırası, GUI Size ve Position grubu, seçili hücre ve ızgara güncellendi.
- Başlangıç CI yeşildi. Ara audit ve egui hataları düzeltildi. 52092427174 koşusunda son bakışta audit ve Clippy geçti, testler sürüyordu. Yerelde yalnız cargo fmt kullanıldı.
- Sırada CI sonucu, Escape ve odak kaybı, slider undo, renk seçici, genişletme ve Windows görsel karşılaştırması var. Tam panel eşdeğerliği ve proje geneli organizasyon taraması bitmedi. AGENTS.md üzerinden ORGANIZATION.md rehberini izleyin.

## Mantık hatası taraması (ee06c66 → 6a8b447)

Bu bölüm git log'dan çıkarıldı; her satır ilgili commit'in kendi testleriyle gelir.

- TextBox: Play girdisi Studio'dan `runtime/play/text_box.rs` içine taşındı (f13d894, davranış aynı), Player da aynı alanı kullanıyor (a472e38).
  Script'in yazdığı Text odaktaki alana yansıyor (de5f5e3), boş alanda PlaceholderText çiziliyor (20a03f1).
- Girdi: WindowFocusReleased yalnız pencere odağı kaybında; yazarken tuşlar oyuna gitmiyor (98f6bf1).
- Studio: Properties sürüklemesi tek undo adımı, Escape iptal ediyor, bayat referans seçici kapanıyor (9771850).
  Yalnız seçim değişince redo korunuyor (a2595d5). Kayıttan sonra bayat autosave siliniyor, kurtarılan kopya da autosave ediliyor (94e7fbb).
  Düzenlenmekte olan GUI metni Play ve Save sırasında korunuyor (779cb12). Seçim silinirken servisler kalıyor (b62b1db).
- Luau: iptal edilen thread, yok edilen script ve bağlantısı kesilen handler çalışmıyor (d20d484). Debris süreleri çağıran script yok edilse de sürüyor (6bcc47b).
  Taşınan alt ağacın her nesnesi için soy olayları ateşleniyor (014149f). Servisler Destroy, Parent ve ClearAllChildren'a karşı kilitli (4c0288e).
  Geçersiz attribute adı ve türü reddediliyor (b1032e4). Kaydedilmiş pivotu olmayan Model içeriğinden pivot alıyor (d646b3b).
- İçe aktarma: döngülü düğüm grafiği reddediliyor (2a94200); OBJ vektör doğrulaması, tek u'lu UV, devam satırı (bfe3785).
- Çizim: LocalTransparencyModifier çizilen parçalara uygulanıyor (6a8b447).
- CI: d20d484 koşusu kırmızıydı, 779cb12 ve 6a8b447 yeşil. Aradaki push'lar iptal edildi.

## Tarama turu: girdi, Humanoid, render step, gizmo, kayıt (6a8b447 sonrası)

Her düzeltmeden önce hatayı gösteren test yazıldı ve kırmızı görüldü.

- TextBox'a basış artık `gameProcessed=true` (cbbbe6b). Üstünde `Active` nesne varsa veya `TextEditable=false` ise TextBox basışı almaz.
- GUI'nin aldığı basış bırakılınca `UserInputService.InputEnded` `gameProcessed=true` ile ateşleniyor (7791175). Önce hiç ateşlenmiyordu.
- TextBox üzerindeki `Active` olmayan etiket veya simge artık odaklanmayı engellemiyor (845dff4).
- `BindToRenderStep` aynı adı yeniden kabul ediyor, `UnbindFromRenderStep` hepsini kaldırıyor (175bbbd). Roblox'un "removed different functions" uyarısı yazılmıyor.
- Ekranın yanındaki döndürme halkası imlecin tersine dönüyordu; yön artık gözden pivota bakışla hesaplanıyor (1f23d93).
- `Humanoid:Move(v, true)` kamera eğimiyle yavaşlıyordu (tepeden bakışta sıfır); yalnız kamera yönü kullanılıyor (c2ab37a).
- Gizmo ile bütünüyle taşınan veya döndürülen modelin kayıtlı `WorldPivot`'u da taşınıyor (b4c89bc).
- Unix'te her kayıt dosyayı 0600 yapıyordu; mevcut izin korunuyor, yeni dosya umask'a uyuyor (453a256). Windows yolu değişmedi.

### Kalan, bilinen eksikler
- Oyuncuya ait olmayan `Humanoid:MoveTo` hiçbir şey yapmıyor ve hata da vermiyor (hareket denetleyicisi yalnız `players/player.rs` içinde kuruluyor). "Sessiz stub yok" kuralına aykırı; NPC denetleyicisi ayrı iş.
- `CollectionService` için 10 çağrı kayıtlı. `CreateCollection` ve `QueryDescendants` sınıf, etiket, ad, özellik eşitliği, öznitelik, doğrudan çocuk ve virgülle birleşim filtrelerini destekliyor. Zincirleme ve iç içe seçiciler hata veriyor.
- Gizmo ile model ölçeklemek kayıtlı pivotu ölçeklemiyor.

### Emin olunmayanlar (değiştirilmedi)
- TextBox odaktayken Roblox tuşlar için `InputBegan(gameProcessed=true)` verir diye biliyoruz; Sentez hiç vermiyor (98f6bf1'de bilinçli seçildi).
- `TextEditable=false` TextBox'a tıklamanın Roblox'ta `gameProcessed` değeri doğrulanmadı.
- Render step, fizik ve Heartbeat'ten sonra çalışıyor; Roblox render öncesi adımı fizikten önce çalıştırır. Bir callback'in aynı karede çözdüğü sonraki callback yine çalışıyor.
- Koddan okundu, test edilmedi: place içinde tek bir sonsuz/NaN değer (ör. `MaxHealth = math.huge`) bütün kaydı reddettirir; çok derin ağaç JSON ayrıştırıcı sınırına takılır. İkisi de bozuk dosya yazmamak için hata veriyor.
- Koddan okundu, test edilmedi: desteklenmeyen sınıfı gösteren korunmuş bir başvuru elle nil yapılırsa kayıtta eski anahtar geri yazılabilir.

### Release workflow (ee06c66, koşu 14)
Windows, Linux ve publish işleri başarılı; `build (macos-latest, macos-arm64)` 15 dakika bekleyip hiç adım çalıştırmadan iptal edildi. Annotation: "The job was not acquired by Runner of type hosted even after multiple attempts" ve macOS arm64 kapasite notu. Koşu 9, 10, 12, 13'te de macOS işi aynı şekilde adımsız iptal. Derleme hatası yok; `build-14` yalnız Windows ve Linux dosyalarıyla yayımlanmış. Sebebin yalnız GitHub kapasitesi mi yoksa hesap ayarı mı olduğu doğrulanmadı. Workflow değiştirilmedi.

### Doğrulama
- Linux'ta `cargo test --workspace`: 860 geçti, 0 başarısız, 8 atlandı. fmt, clippy `-D warnings`, `check-names.sh`, `test-audit.py` temiz; audit 399 (artmadı).
- GitHub Actions koşu 52110334058 (453a256, son kod commit'i): audit ve Windows `check` yeşil.
- Hiçbir pencere açılmadı: TextBox, gizmo ve hareket davranışı Windows'ta elle ve görsel olarak denenmedi.
