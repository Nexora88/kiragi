# Kırağı ürün özellikleri ve geliştirme planı

Kırağı, masaüstünde çalışan mevsimsel bir atmosfer ve etkileşim uygulamasıdır. Hedefi yalnızca ekrana parçacık çizmek değil; kullanıcının masaüstünü mevsime göre yaşayan, ayarlanabilir bir ortama dönüştürmektir.

## Kaynakta zaten bulunan özellikler

- Kar, sonbahar yaprakları, yağmur ve kiraz çiçeği yaprakları.
- İki efekt türünü birlikte çalıştıran karışık mod.
- Yağmurun pencere camında damla ve akış oluşturması.
- Kar/yaprak birikmesi ve erime.
- Rüzgâr alanı, rastgele rüzgâr ve yön kontrolü.
- Duvar kâğıdının derinliğinde dolaşan kardan adam karakterleri ve kartopu savaşı. Oyuncu duvar kâğıdına Ctrl ile tıklayarak kartopu atabilir; arkadaş davetiyle çevrim içi odaya katılabilir.

Bu özellikler yeni çizgi film animasyonlarıyla taklit edilmeyecek; mevcut simülasyon ve çizim sistemleri korunarak menü, profil ve kullanım deneyimi geliştirilecektir.

## Yılbaşı geri sayımı

Yılbaşı geri sayımı kaynak kodunda zaten uygulanmıştır: yerel saat 31 Aralık gecesi 23:59:50 olduğunda son 10 saniyelik kutlama penceresi başlar. Gece yarısında kutlama ve havai fişekler devam eder. Windows çizim döngüsü mevcut geri sayım değerini simülasyona aktarır; bu değişiklikte fizik veya çizim motoru yeniden yazılmaz.

## Bu dalda eklenen Windows kontrolleri

### Yoğunluk profilleri

- Tasarruf · 4 GB RAM: %20 yoğunluk, %75 opaklık, durgun rüzgâr ve sürekli en yüksek kare hızını kapatma.
- Dengeli: %45 yoğunluk.
- Canlı: %70 yoğunluk.
- Yoğun: %100 yoğunluk.

Profiller mevcut ayar alanlarına uygulanır. Yeni bir paralel ayar deposu oluşturulmaz.

### Rüzgâr profilleri

- Durgun
- Esinti
- Poyraz

Ayrıntılı rüzgâr alanı ve rastgele rüzgâr seçeneği de kullanılmaya devam eder.

### Performans ölçümü

Windows uygulaması süreç CPU kullanımını, çalışma kümesini (working set) ve özel bellek kullanımını 60 saniyede bir ölçerek mevcut uygulama günlüğüne yazar. İlk örnek CPU karşılaştırma tabanını oluşturur. Ölçüm render karesi başına yapılmaz.

Ölçümler uygulama günlüğüne yazılır: `%LOCALAPPDATA%\\Snowhush\\snowhush.log`. Tepsi menüsündeki **Performans raporunu aç** komutu bu günlüğü Not Defteri'nde açar. Bu telemetri henüz cihazlar arası benchmark değildir; gerçek Windows 10/11 ve 4 GB RAM testleriyle ölçüm sonuçları ayrıca kaydedilmelidir.

## Ayarların saklanması

Windows ayarları mevcut kullanıcı kayıt defteri alanında saklanır. Profiller de mevcut yoğunluk, opaklık, rüzgâr ve performans ayarlarını güncelleyip aynı kayıt mekanizmasını kullanır. Böylece yeni bir profil seçimi uygulama yeniden başlatıldığında da korunur.

## Kırağı'nın ayırt edici ürün yönü

1. Mevsim geçişleri: kış, yağmur, sonbahar ve ilkbahar atmosferleri.
2. Kullanıcı profilleri: düşük donanım, dengeli ve görsel açıdan yoğun seçenekler.
3. Etkileşim: karı temizleme, birikme/erime, kardan adam ve kartopu oyunu.
4. Hafif çalışma: yoğunluğu ve görsel yükü kullanıcıya açıkça kontrol ettirme.
5. Kalıcılık: kullanıcının seçtiği mevsim, yoğunluk ve rüzgâr ayarlarını koruma.

## Dört mevsim otomasyonu — sıradaki ürün aşaması

Kaynakta kar, yağmur, yaprak ve kiraz çiçeği efekt aileleri zaten vardır. Eksik olan, bu efektleri mevsim takvimiyle bağlayan ve kullanıcıya kişiselleştirme sunan masaüstü katmanıdır. Web sayfasındaki sayaç sadece önizlemedir; masaüstü uygulamasında bu özellik henüz tamamlanmış değildir.

### Beklenen davranış

- **İlkbahara giriş:** Geçiş tarihinden önce geri sayım; kullanıcının belirlediği sabah saatinde çiçek yapraklarının yumuşakça başlaması.
- **Yaz:** Daha sade, düşük yoğunluklu ve isteğe bağlı sıcak tonlu atmosfer.
- **Sonbahara giriş:** Geri sayım; yaprakların kademeli olarak devreye girmesi ve rüzgâr profili.
- **Kışa giriş:** İlk kar geri sayımı; isteğe bağlı yağmurdan kara geçiş.
- **Yılbaşı:** Mevcut yılbaşı geri sayımı korunur; diğer mevsim sayaçlarıyla çakışmaz.

### Kişiselleştirme

- Otomatik takvim, elle mevsim seçimi veya kapalı.
- Başlangıç günü ve saatini değiştirme; bildirimleri kapatma.
- Her mevsim için efekt yoğunluğu, opaklık, hız/rüzgâr ve renk profili.
- Bilgisayar açılışında otomatik başlatma tercihiyle uyum.
- 4 GB RAM cihazları için tasarruf profili ve animasyon azaltma.

### Kabul ve test ölçütleri

- Yerel saat dilimi, yaz saati geçişi, uyku/uyanma ve yıl değişimi doğru ele alınır.
- Bir mevsim geçişi iki kez tetiklenmez; elle kapatılan efekt kendiliğinden yeniden açılmaz.
- Dört mevsim için ayrı test takvimiyle başlangıç/bitiriş sınırları doğrulanır.
- İlkbahar sabahı çiçek, sonbahar başlangıcı yaprak ve kış başlangıcı kar geçişi görsel olarak doğrulanır.
- 4 GB RAM profiliyle CPU/RAM ölçümleri kaydedilir; efekt görünürlüğü ve masaüstü tıklanabilirliği bozulmaz.
- Mevcut kar, yağmur, yaprak, çiçek, yılbaşı ve kartopu davranışları regresyona uğramaz.

## Sonraki aşamalar

- Kardan Adam Atölyesi: kullanıcının masaüstüne kendi kardan adamını yerleştirmesi, boyutlandırması, aksesuar seçmesi ve yerleşimi duvar kâğıdı bazında saklaması. Teknik kapsam ve kabul ölçütleri: [KARDAN-ADAM-ATOLYESI.md](KARDAN-ADAM-ATOLYESI.md).

- Mevsim otomasyonunu yukarıdaki kabul ölçütleriyle gerçek Windows uygulamasına bağlamak; otomatik mevsim değiştirmeyi varsayılan yapmamak.
- Kartopu/kardan adam özelliğinin Windows'taki erişilebilirliğini ve ilk kullanım açıklamasını iyileştirmek.
- Yağmur, yaprak ve çiçek modlarına ayrı yoğunluk ve davranış profilleri eklemek; ortak fizik çekirdeğini değiştirmeden.
- Düşük donanım profili ile varsayılan profilin aynı cihazlarda CPU/RAM karşılaştırmasını yapmak.
- Windows kurulum, yükseltme ve kaldırma testlerinden sonra Linux/macOS deneyimini eşitlemek.

## Değişmez sınırlar

Bu özellik dalında fizik/simülasyon motoru, parçacık hareket denklemleri, pencere yakalama/izleme ve render shader'ları değiştirilmez. Bu alanlarda gelecekte zorunlu bir değişiklik gerekirse ayrı PR, ölçüm ve regresyon testi gerekir.
