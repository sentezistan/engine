# Sahne yönetimi

ReplicatedStorage altında **Scene** oluşturun. Her birine tek bir Model veya Folder ekleyin ve sahnenin tüm nesnelerini bu kökün altına taşıyın. Şablonlar yer dosyasına kaydedilir. Aşağıdaki örnek için iki Scene adını Lobby ve Course yapın. Lobby köküne CameraRig adlı bir model ekleyin.

Geçişi yöneten Script kalıcı bir konumda, örneğin ServerScriptService altında çalışsın.

```luau
local scenes = game:GetService("SceneService")
local levels = game:GetService("ReplicatedStorage")
scenes.SceneLoaded:Connect(function(root) print(root.Name) end)
local lobby = scenes:LoadScene(levels.Lobby)
scenes:Keep(lobby.CameraRig)
local course = scenes:LoadScene(levels.Course)
assert(scenes:GetActiveScene() == course)
scenes:UnloadScene()
```

LoadScene şablonu kopyalar ve uygun betikleri derler. Hatalı şablon veya derleme hatası eski sahneyi korur. Sonra eski kök silinir, SceneUnloaded tetiklenir ve yeni kök Workspace altına eklenir. Etkin betikler normal başlatma kurallarıyla çalışır. SceneLoaded yeni kökü gönderir. Çalışma zamanı hataları geçişi geri almaz. Bir geçiş içinden ikinci geçiş başlatmak için task.defer kullanın.

Keep bir alt ağacı doğrudan Workspace altına taşır. Kalıcı nesnelerin artık geçersiz olan referanslarını oyun kodu yeniler. Kök silindiğinde betik bağlantıları, bekleyen görevler ve modül önbelleği temizlenir. Fizik ve çizim normal sahne eşitlemesini izler. Paylaşılan varlık önbellekleri korunur.

Bir oyun oturumunda tek etkin kök vardır. Edit modunda geçiş yapılamaz. Yükleme eşzamanlıdır. Bu sürüm bağımsız sahne dosyalarını, birden fazla etkin katmanı ve dünya akışını kapsamaz.
