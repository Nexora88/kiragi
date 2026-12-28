# Canlı hava: Windows konum izni ve Open-Meteo

Özellik varsayılan olarak kapalıdır. Kullanıcı tepsi menüsünden açtığında Windows Geolocator konum izni istenir. İzin reddedilirse manuel mevsim/rüzgâr ayarları korunur.

Koordinatlar iki ondalığa yuvarlanır (yaklaşık kilometre ölçeği), yalnızca bellekte tutulur ve log/dosyaya yazılmaz. Open-Meteo current endpoint'i 15 dakikada bir çağrılır. Hava kodu, yağış, sıcaklık ve m/s rüzgâr bilgisi mevcut core weather policy katmanına aktarılır.

Konum/ağ isteği başarısız olursa çizim döngüsü manuel ayarlara döner. Açık/kapalı hava kodlarında weather policy manuel modu korur.
