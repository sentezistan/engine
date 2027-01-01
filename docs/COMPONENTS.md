# Luau bileşenleri

Bir davranışı birçok nesnede kullanmak için nesnelere aynı etiketi verin. Properties → Tags bölümünde etiketi yazıp Enter veya Add ile ekleyin. Çoklu seçimde Add to all eksik üyelere ekler, Remove seçimin tamamından kaldırır. Her işlem tek adımda geri alınabilir. Etiketler sahneyle kaydedilir.

## Örnek

İki Part seçip ikisine de `Indicator` etiketini ekleyin. Çalışan bir Script içine aşağıdaki kodu koyun. Play sırasında birinin rengini değiştirin. Yalnızca o parçanın sayacı artar. Etiketi kaldırınca son değer Output'a yazılır.

```luau
local function observe(part, scope)
    local changes = 0
    scope:Connect(part:GetPropertyChangedSignal("Color"), function()
        changes += 1
    end)
    local name = part.Name
    return function()
        print(name, changes)
    end
end

local indicators = Component.bind("Indicator", observe)
-- Bütün gözlemcileri durdurmak için indicators:Disconnect() çağırın.
```

## Yaşam döngüsü

- `Component.bind(tag, setup)` önce CollectionService sinyallerine bağlanır, sonra mevcut üyeleri bir kez okur. Her karede sahneyi taramaz. Aynı etikete birden fazla bağımsız davranış bağlanabilir.
- Kurulum her üyelikte bir kez çalışır. Oyun ağacı içindeki taşımalar durumu korur. Etiketin kaldırılması, ağacın dışına çıkılması veya nesnenin silinmesi üyeliği bitirir. Geri dönüş yeni bir kurulum başlatır.
- `scope:Connect(signal, callback)` bağlantıyı döndürür. Kapanışta önce bu bağlantılar kesilir, sonra `scope:OnCleanup(fn)` ile eklenen işlevler ters sırada çağrılır. Kurulumun döndürdüğü isteğe bağlı işlev son kayıt sayılır. Silinmiş nesneye erişmek yerine gereken değerleri önceden saklayın.
- Kurulum hatası ilgili üyeliğin kaynaklarını bırakır ve Output'a uyarı yazar. Temizlikteki bir hata diğer kayıtları engellemez. Kurulumu ve temizliği kısa ve beklemesiz tutun. Kendi başlattığınız görevleri ve doğrudan açtığınız bağlantıları kendiniz temizleyin.
- `binding:Disconnect()` tüm üyeleri kapatır ve tekrar çağrılabilir. Kaydı açan betik silindiğinde de kapanır. Betik sahibi olmayan komutlarda tanıtıcıyı saklayıp açıkça kapatın.
