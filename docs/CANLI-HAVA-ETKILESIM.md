# Canlı hava etkileşimi

Bu çekirdek, yalnızca açık kullanıcı tercihiyle etkinleştirilecek hava politikasını tanımlar. Windows konum API'si ve Open-Meteo ağ adaptörü bu dosyanın kapsamı dışındadır.

## Gizlilik ve izin
- Özellik varsayılan olarak kapalıdır.
- Kullanıcı açınca Windows konum izni istenir; şehir seçimi zorunlu değildir.
- İzin reddedilirse veya konum hizmeti kapalıysa otomatik eşitleme başlamaz; sahte veri gösterilmez.
- İzin geri çekilince koordinat önbelleği silinir.
- Yaklaşık koordinat dışında gereksiz konum verisi gönderilmez.

## Politika
- WMO 71–77 ve 85–86 kar kodları mevcut Snow modunu önerir.
- Yağmur/çisenti/sağanak kodları mevcut Rain modunu önerir.
- Açık veya bulutlu hava elle seçilen modu değiştirmez.
- Rüzgâr 0–15 m/s aralığına sınırlandırılır; yön 0–359 dereceye normalize edilir.
- Eski ve gelecek zamanlı gözlemler uygulanmaz.
- Ağ isteği, zaman aşımı, geri çekilme ve önbellek yönetimi Windows adaptöründe uygulanacaktır.

## Henüz tamamlanmayan masaüstü entegrasyonu
Bu PR yalnızca platformdan bağımsız politika ve birim testlerini ekler. Windows konum izni, Open-Meteo istemcisi, tepsi menüsü, son eşitleme durumu ve canlı efekt geçişi sonraki aşamadır.
