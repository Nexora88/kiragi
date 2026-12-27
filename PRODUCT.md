# Kırağı — Ürün Tanımı

## Marka
**Kırağı**  
Slogan: **Masaüstünüzde yaşayan mevsimler.**

## Ürün
Kırağı; Windows, macOS ve Linux masaüstünde kar, yağmur, sonbahar yaprakları ve ilkbahar çiçekleri sunan yerel bir masaüstü atmosfer uygulamasıdır. Kar taneleri ekran boyunca süzülür, desteklenen yüzeylerde birikir, imleç hareketiyle dağılır ve ayarlara göre erir.

Bu depo, Mykhailo Bezruchko tarafından geliştirilen Snowhush projesinin topluluk fork'udur. Kaynak motorun ve özgün teknik altyapının telif/lisans hakları yukarı akış sahibine aittir. Kırağı markası, Türkçe arayüz, dokümantasyon ve bu fork'ta yapılan geliştirmeleri tanımlar.

## Ürün ilkeleri
- Sakin, ölçülü ve teknik açıdan güven veren görsel kimlik.
- Buz mavisi, lacivert ve beyaz renk paleti.
- Türkçe öncelikli, anlaşılır menüler ve ayarlar.
- Düşük donanımda hafif çalışma.
- Özellikleri küçük ve ölçülebilir değişikliklerle geliştirme.

## Mevcut deneyimler
- Kar, yağmur, sonbahar yaprakları ve ilkbahar çiçekleri.
- Yoğunluk ve rüzgâr seçenekleri.
- Desteklenen masaüstü derinlik modunda kardan adamlar ve kartopu odaları.
- Yeni yıl ağacı, mevsimsel havai fişekler ve yılbaşı gecesi son 10 saniye geri sayımı.
- Kullanıcı tercihlerini saklama.

## Mevsim takvimi ve otomasyon yol haritası

Mevcut kaynakta kar, yağmur, yaprak ve kiraz çiçeği efekt aileleri bulunur. Ancak efektlerin takvimle otomatik ve yumuşak geçiş yapması, mevsim geri sayımları ve kullanıcının seçtiği saatlerde devreye girmesi henüz tamamlanmış masaüstü özellikleri değildir.

- Kış: kar yağışı, birikme ve erime.
- İlkbahar: mevsim başlangıcında sabah saatinde çiçek yapraklarının açılması; geçiş öncesi geri sayım.
- Yaz: sade, düşük yoğunluklu sıcak mevsim atmosferi.
- Sonbahar: mevsim başlangıcında yaprakların devreye girmesi; geçiş öncesi geri sayım.
- Kışa dönüş: yağmurdan kara geçiş ve ilk kar geri sayımı.

Geçişler varsayılan olarak isteğe bağlı olacak; otomatik, elle seçilen ve tamamen kapalı modlar desteklenecek. Web sayfasındaki sayaç yalnızca takvim önizlemesidir; masaüstü uygulamasının tamamlanmış bir özelliği olarak değerlendirilmemelidir.

## Geliştirme sırası
1. Marka, simge, tepsi menüsü ve ürün dili.
2. Türkçe menüler, ayarlar, bildirimler ve kurulum metinleri.
3. Windows 10/11 davranışı ve masaüstü uyumluluğu.
4. Kar yoğunluğu, rüzgâr, birikme ve erime seçenekleri.
5. Düşük RAM'li bilgisayarlarda CPU/RAM ölçümü ve optimizasyon.
6. GitHub Actions, testler ve PR incelemesi.
7. Mevsim takvimi, geçiş geri sayımları ve kişisel mevsim profilleri.
8. Kardan Adam Atölyesi ve mevsimlere özel yeni etkileşimler.

## Değişiklik sınırları
Fizik motoruna ve pencere yakalama/izleme sistemine gelişigüzel dokunulmaz. Bu bölümler ancak ayrı teknik gerekçe, ölçüm ve regresyon test planıyla ele alınır.

## Dağıtım adresi
Kırağı için özel alan adı henüz tanımlı değildir. İndirmeler ve duyurular bu deponun [GitHub Releases](https://github.com/Nexora88/kis-ruhu/releases) sayfasından yayımlanır. Proje web sayfası depo içindeki `site/` dizininde tutulur; özel alan adı tanımlanana kadar sabit bir üçüncü taraf alan adına bağlanmaz.

## Lisans
Yukarı akış lisansı [PolyForm Noncommercial 1.0.0](LICENSE) olarak korunur. Ticari kullanım/dağıtım için hak sahibinden ayrı izin gerekir. Zorunlu telif bildirimi: Required Notice: Copyright 2026 Mykhailo Bezruchko (https://github.com/mbezruchko/Snowhush).
