# Mikrofon seviyesi tepkisi

- Tepsi menüsünde varsayılanı kapalı bir anahtar bulunur. Açılırken uygulama açık Yes/No onayı ister.
- Windows Core Audio IAudioMeterInformation varsayılan giriş aygıtının anlık tepe seviyesini okur.
- Ses örnekleri yakalanmaz; kayıt, tampon, dosya, geçmiş veya ağ aktarımı yoktur. Yalnızca anlık 0-100 seviye değeri bellek içinde tutulur.
- 10 Hz örnekleme, en fazla %15 geçici rüzgâr katkısına dönüştürülür.
- Windows mikrofon gizlilik ayarı veya giriş aygıtı ölçümü engellerse özellik sessiz kalır; Windows mikrofon gizlilik ayarını ve varsayılan giriş aygıtını kontrol edin.
- Özellik kapatılınca worker durur ve rüzgâr katkısı sıfırlanır.
