# Akıllı masaüstü deneyimleri

Bu belge, Kırağı'nın mevcut efekt motorunu değiştirmeden eklenecek üretkenlik ve etkileşim katmanının kapsamını tanımlar.

## Bu PR'da eklenen platformdan bağımsız çekirdek

- Pomodoro çalışma/mola döngüsü ve kalan süre hesabı.
- Kullanıcı açtığında tam ekran, video ve toplantı etkinliği için akıllı duraklatma kararı.
- Yerel saat 20:00 sonrası veya Windows koyu teması açıkken ateş böceği temasına izin veren politika.
- Tuş içeriğini okumadan, yalnızca platform adaptörünün verdiği olay sayısıyla sınırlı klavye-rüzgâr yoğunluğu hesabı.
- 23 Nisan balonları, 19 Mayıs ve 29 Ekim kırmızı-beyaz tema günlerinin yerel tarih eşlemesi.
- Türkçe/İngilizce CLI argümanlarının güvenli ayrıştırılması: --mevsim kis --ruzgar poyraz.

Bu modül hiçbir tuş kaydı, ekran görüntüsü, ses kaydı, ağ isteği veya işletim sistemi izni yapmaz. Sadece saf karar fonksiyonları sağlar.

## Entegrasyon sırası

1. Windows tepsi menüsüne Pomodoro başlat/durdur ve süre seçenekleri.
2. Var olan tam ekran algılamasını akıllı duraklatma ayarına bağlama; video/Toplantı algılamasını izin ve gizlilik ilkeleriyle ayrı adapter olarak ekleme.
3. Klavye olaylarının yalnızca sayısal hızını ölçen, tuş içeriği tutmayan Windows adaptörü.
4. Ateş böceği ve özel gün parçacıklarını mevcut GPU çizim döngüsüne düşük maliyetli, kapatılabilir katman olarak ekleme.
5. CLI ayrıştırıcısını Windows uygulamasının başlangıç argümanlarına bağlama ve çalışan örneğe komut iletme.
6. Her özellik için ayar saklama, yeniden başlatma davranışı, erişilebilirlik ve 4 GB RAM profili testleri.

## Tasarım ilkeleri

- Özellikler varsayılan olarak kapalı veya kullanıcı tarafından açıkça etkinleştirilir.
- Mevcut kar/yağmur/yaprak/çiçek simülasyonu ve ayar dosyası şeması korunur.
- Pomodoro ve tüm zamanlayıcılar monotonic elapsed time kullanır; sistem saati değişince sayaç sıçramaz.
- Akıllı duraklatma çizim iş parçacığını uyutur; yalnızca görünürlüğü gizlemekle yetinmez.
- Klavye adaptörü hiçbir zaman tuş karakteri, pencere içeriği veya panoya erişmez.
- CLI yalnızca açıkça desteklenen seçenekleri kabul eder; bilinmeyen komutlar hata verir.
- Ses seviyesi tepkisi ayrı deneysel PR olarak kalır; Spotify/hesap bağlantısı veya ses kaydı yapılmaz.
