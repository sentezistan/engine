# Luau ile yerel dosyalar

Oyun kodu klasör yapısını, dosya biçimini ve yazma zamanını belirler. FileSystemService yerel UTF-8 metin dosyalarını yönetir. Oyuncu hesabı veya sunucu kaydı tutmaz. Yerel dosyaları kullanıcı değiştirebilir. Gizli bilgiler ve çok oyunculu oyunların yetkili verileri için kullanmayın.

```luau
local fs = game:GetService("FileSystemService")
local path = "user://settings/language.txt"
fs:CreateDirectory("user://settings")
if not fs:Exists(path) then
    fs:WriteText(path, "tr")
end
print(fs:ReadText(path))
print(table.concat(fs:ListDirectory("user://settings"), ", "))
```

| Alan | Yaşam süresi |
|---|---|
| `res://` | Projenin assets dizininde bulunan dosyalar yalnızca okunur. Paketlerde yalnızca pakete dahil edilen dosyalar bulunur. |
| `user://` | Aynı proje yolunda oturumlar arasında korunur. |
| `cache://` | Ayrı bir kalıcı alan. Yeniden oluşturulabilir veri için kullanılır. Otomatik temizleme henüz yok. |
| `temp://` | Luau çalışma ortamı kapanınca silinir. |

Kaydedilmemiş projelerde tüm yazılabilir alanlar bellekte kalır. Kaynak dosyanın tam yolu değişirse ayrı bir alan açılır. Studio Play ve Player birbirinden ayrıdır. Player ve CLI aynı proje için aynı alanı kullanır. Her kalıcı alan ilk erişimde oturum kapanana kadar kilitlenir. Eşzamanlı ikinci erişim hata verir.

Klasör oluşturma eksik üst klasörleri de oluşturur. Yazmadan önce üst klasör var olmalıdır. Listeleme sadece doğrudan çocukların adlarını sıralı döndürür. Ayraç olarak `/` kullanın. Mutlak yollar, boş yol bileşenleri, `.`, `..` ve kaynak dizini altındaki sembolik bağlantılar reddedilir. Geçersiz yol, eksik dosya, kilit veya kota hatalarını Luau'da `pcall` ile yakalayabilirsiniz.

Varsayılan sınırlar dosya başına 1 MiB, alan başına 2048 girdi ve yol öneki hariç 512 bayttır. Her yazılabilir alanın JSON olarak kodlanmış boyutu en fazla 8 MiB olabilir. Kalıcı yazma tüm alanı eşzamanlı olarak geçici dosyaya yazar ve eski dosyayı değiştirir. Küçük ve seyrek yazmalar için tasarlandı. Her karede yazmayın. Silme ve ikili dosya işlemleri henüz yok.
