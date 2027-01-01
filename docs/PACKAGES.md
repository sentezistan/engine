# Yerel Luau paketleri

File → Project Settings → Local Packages içinden **Choose package files** ile [MathKit.snpkg](../examples/packages/MathKit.snpkg) dosyasını seçin. Modül adına tıklayıp kaynak kodunu inceleyin. **Install selected** ile yükleyin ve projeyi kaydedin. Kurulum yalnızca sözdizimini denetler. Kod, oyunda require çağrıldığında çalışır.

```luau
local storage = game:GetService("ReplicatedStorage")
local mathKit = require(storage.MathKit.Main)
print(mathKit.lerp(10, 20, 0.25))
```

Paket tek bir UTF-8 TOML dosyasıdır. name ve modül adları ASCII harf, rakam, alt çizgi veya kısa çizgi içerebilir. version bir SemVer sürümüdür. dependencies bölümü isteğe bağlıdır. Örneğin aşağıdaki paket için MathKit'in uyumlu sürümünü önceden yükleyin veya iki dosyayı birlikte seçin.

```toml
name = "Motion"
version = "1.0.0"

[dependencies]
MathKit = "^1.0"

[modules]
Main = '''
local storage = game:GetService("ReplicatedStorage")
return require(storage.MathKit.Main)
'''
```

Toplam seçim sınırı varsayılan olarak 4 MiB. Ağ erişimi veya harici dosya başvurusu yoktur. Eksik bağımlılık, sürüm uyuşmazlığı, döngü, ad çakışması ve sürüm düşürme tüm işlemi iptal eder. Tek bir paketin bir sürümü kurulabilir.

Yeni sürümü aynı adla seçmek mevcut modüllerin kaynaklarını değiştirir. Düzenlenen modülleri önce kapatın ve yerel değişiklikleri korumak için yedekleyin. Aynı modülün kimliği korunur. Modül silen güncellemeler otomatik uygulanmaz.

Remove ve ardından Confirm removal paketi projeden çıkarır. Önce bu pakete bağımlı paketleri kaldırın ve nesne referanslarını temizleyin. Betik metnindeki yollar otomatik algılanmaz. Kurulum, güncelleme ve kaldırma tek adımda geri alınabilir. Paketler sahneyle saklanır ve kaynak dosyalar silinse bile çalışır.
