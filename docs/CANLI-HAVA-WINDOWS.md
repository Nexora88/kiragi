# Canlı hava: Windows konum izni ve Open-Meteo

- Özellik varsayılan olarak kapalıdır. Kullanıcı tepsi menüsünden açtığında Windows Geolocator erişim isteği çalıştırılır.
- Konum izni verilmezse ayar açılmaz; elle seçilmiş mevsim ve rüzgâr değişmez.
- Windows'un varsayılan doğruluğu kullanılır ve enlem/boylam API isteğine gönderilmeden önce iki ondalığa yuvarlanır (yaklaşık kilometre ölçeği). Koordinatlar dosyaya yazılmaz ve loglanmaz.
- Open-Meteo current endpoint'i 15 dakikada bir çağrılır. Hava kodu, yağış ve rüzgâr hızı mevcut weather policy katmanına verilir.
- Ağ/konum hatasında worker Weather(None) gönderir; çizim döngüsü kullanıcının manuel efekt ve rüzgâr ayarlarına döner.
- Clear/cloudy kodlarında weather policy mode=None döndürür; manuel mod korunur.
- İstek WinHTTP üzerinden yapılır; yeni HTTP runtime bağımlılığı eklenmez.

Windows konum izni sonradan kapatılırsa veya cihaz çevrimdışıysa canlı etki uygulanmaz. Kullanıcı tepsi menüsünden özelliği kapatıp manuel kontrole dönebilir.
