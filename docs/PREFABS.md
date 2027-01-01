# Prefab

Edit modunda tek bir nesne seçin. Properties altındaki **Create Prefab**, şablonu ReplicatedStorage altında saklar ve sahnedeki nesneyi ona bağlar. Prefab seçiliyken **Add to Workspace** aynı konuma yeni bir bağlı örnek ekler.

**Select source** seçili parçanın kaynağını açar. Kaynakta değiştirilen özellikler ve öznitelikler, önceki değerini koruyan örneklere aktarılır. Etiket üyeliği değişikliği tüm bağlı örneklere uygulanır. BasePart dünya dönüşümü ve modelin WorldPivot değeri sahnede kalır.

- **Apply to Prefab** bağlı ağacın değerlerini kaynağa aktarır. **Revert** kaynağın değerlerini geri getirir. Bir alt parçada da bu komutlar örneğin tamamını kapsar.
- **Unpack** nesneleri yerinde tutarak bağlantıları kaldırır. Komutlar ve bunlardan doğan değişiklikler tek işlemde geri alınır.
- İç referanslar nesne kimlikleriyle eşlenir. Kaynakta eklenen veya silinen çocuklar eski örneklerle otomatik birleştirilmez. Eşleme bozulduğunda güncelleme durur. Yapıyı geri alın veya Unpack ile ayırıp yeni örnek oluşturun. Yerel ek çocuklar kaynağa taşınmaz. İç içe bağlı şablonlar desteklenmez.

Luau ile oluşturulan örnek bağımsızdır. Şablonun tek kökü olmalı ve tüm alt nesneler kopyalanabilir olmalıdır.

```luau
local source = game:GetService("ReplicatedStorage"):FindFirstChild("Tree")
local copy = source:Instantiate()
copy.Name = "Oak"
copy.Parent = workspace
```
