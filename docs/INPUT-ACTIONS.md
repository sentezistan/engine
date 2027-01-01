# Input Actions

**File → Project Settings → Input Actions** ekranında bağlam, eylem ve düğme seçin. Örneğin `Play` bağlamında `Use` eylemine ayrı ayrı `E`, `MouseButton1` ve `ButtonA` atayın. `Menu` bağlamında aynı `E` tuşunu `Accept` için kullanabilirsiniz. İlk bağlam başlangıçta etkin olur. **Start in** seçimi bu ayarı değiştirir. Projeyi kaydettiğinizde eşlemeler sahneyle birlikte saklanır.

Bağlam adına tıklamak sonraki satırın bağlamını doldurur. Eylem adına tıklamak satırı düzenlemeye açar. Aynı bağlam ve düğme için **Replace binding** önceki eylemi değiştirir. Bir düğmeyi tamamen değiştirmek için eski satırı kaldırın ve yenisini ekleyin.

```luau
local actions = game:GetService("ContextActionService")
actions.ActionChanged:Connect(function(action, pressed, context)
    if context == "Play" and action == "Use" and pressed then
        print("Use")
    end
end)

actions:SetInputBinding("Play", "E", "Use")
actions:SetInputContext("Play")
print(actions:GetInputContext(), actions:IsActionDown("Use"))
print(table.concat(actions:GetActionInputs("Play", "Use"), ", "))
```

Luau değişiklikleri yalnızca geçerli oturumda tutulur. `RemoveInputBinding("Play", "E")` eşlemeyi kaldırır. `SetInputContext("")` eylemleri kapatır. Tanımsız bir bağlamı etkinleştirmek hata verir. Aynı anda tek bağlam etkindir. Girdi adları büyük ve küçük harfe duyarlıdır.

İlk düğme basıldığında ve son düğme bırakıldığında birer olay gelir. Bağlam değişimi ve odak kaybı basılı eylemleri bırakır. Basılı düğmenin yeni eşlemesini çalıştırmak için bırakıp tekrar basın. Öncelikli `BindAction` işleyicisinin tükettiği basış ve arayüzün yakaladığı tıklama oyun eylemi başlatmaz.

Windows Studio ve Player ilk XInput kumandasının yön tuşlarını, yüz düğmelerini, omuz düğmelerini, tetiklerini, analog çubukların basma düğmelerini, Start ve Select düğmelerini okur. Tetikler eşik üzerinden çalışır. Analog yönler, birden çok kumanda ve diğer platformlarda fiziksel kumanda okuma henüz yok. Klavye ve fare bağlamları karakter paketinden bağımsız çalışır.
