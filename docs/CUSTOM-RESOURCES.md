# Özel kaynaklar

Bir şema alan adlarını, tipleri ve varsayılanları belirler. Aynı şemayı kullanan kaynakların birbirinden bağımsız değerleri olabilir. Aynı kaynağı gösteren nesneler ise o değerleri paylaşır.

## Studio

1. Insert Object → Values üzerinden bir ResourceSchema ekleyin. Örneğin adını VehicleData yapın.
2. Properties içinde alan adı olarak Speed yazın, number seçin ve Add field düğmesine basın. Resource Fields içindeki @Speed değerini 15 yapın. @ işareti yalnızca editörde görünür. Böylece Name gibi bir alan nesnenin kendi özelliğiyle karışmaz.
3. Bir CustomResource ekleyip Schema alanında VehicleData seçin. @Speed artık 15 değerini kullanır. 22 yaptığınızda yalnız bu kaynak değişir. Satırı sıfırlamak güncel şema değerine döndürür.
4. İki nesnenin altına birer ObjectValue ekleyin ve ikisinin Value alanından aynı CustomResource nesnesini seçin. Bağımsız değerler gerekiyorsa ikinci bir kaynak oluşturun.

Şemada var olan bir alanın adını girince Remove field görünür. Alan tipini değiştirmek için kaldırıp tekrar ekleyin. Çoklu seçimde aynı ada ve tipe sahip alanlar birlikte düzenlenebilir. Bir seçimdeki tüm değerler doğrulandıktan sonra değişiklik tek geri alma işlemiyle kaydedilir.

## Luau

```luau
local schema = Instance.new("ResourceSchema", workspace)
schema.Name = "VehicleData"
schema:SetAttribute("Speed", 15)
schema:SetAttribute("Paint", Color3.new(0.2, 0.3, 0.6))

local shared = Instance.new("CustomResource", workspace)
shared.Schema = schema
local a = Instance.new("ObjectValue", workspace)
local b = Instance.new("ObjectValue", workspace)
a.Value = shared
b.Value = shared

a.Value:SetField("Speed", 22)
print(b.Value:GetField("Speed")) -- 22
schema:SetAttribute("Speed", 18)
shared:ResetField("Speed")
print(a.Value:GetField("Speed")) -- 18
```

- Alanlar sonlu sayılar, boolean, string, Vector2, Vector3 ve Color3 kabul eder. Bilinmeyen alan, geçersiz şema veya tip uyuşmazlığı hata üretir. Şemada `SetAttribute("Speed", nil)` alanı kaldırır.
- Kaynakta GetAttribute yalnız yerel değeri okur. GetField önce uygun yerel değere, sonra şemaya bakar. Yerel değer için kaynağın, varsayılan için şemanın GetAttributeChangedSignal bağlantısını kullanın.
- Şema değiştiğinde eşleşen ad ve tipteki yerel değerler korunur. Uyuşmayanlar okunmaz. Eski şema veya alan aynı tiple dönerse değer tekrar geçerli olur.
- Şema, kaynak ve referanslar proje ağacında kaydedilir. Bu sürümde bağımsız kaynak dosyaları veya iç içe kaynak alanları yoktur. Play sırasında oluşturulan veriler Edit sahnesine yazılmaz.
