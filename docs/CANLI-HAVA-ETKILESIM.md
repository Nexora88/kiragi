# Kırağı — canlı hava ve masaüstü etkileşim tasarımı

Bu belge özelliklerin entegrasyon sözleşmesini tanımlar. `core/src/weather.rs` içindeki saf politika ve testler tamamlanmıştır; Windows ağ istemcisi, konum seçimi ve tepsi arayüzü henüz bu politikaya bağlanmış değildir. Bu nedenle canlı hava eşitlemesi şu an yayımlanmış/çalışan özellik olarak tanıtılamaz.

## 1. Canlı hava durumu

### Kullanıcı kontrolü ve gizlilik
- Özellik varsayılan olarak kapalıdır.
- Birincil yöntem: kullanıcı özelliği açtığında Windows'un konum izni üzerinden otomatik yaklaşık konum alınır; kullanıcıdan şehir seçmesi istenmez.
- İlk kullanımda işletim sistemi izin penceresi gösterilir. İzin reddedilirse veya konum servisi kapalıysa özellik açıkça devre dışı kalır; kullanıcı isterse manuel şehir/konum yedeği seçebilir.
- Kesin GPS zorunlu değildir: mümkün olduğunda yaklaşık koordinat kullanılır. Kullanıcı istediği an izni geri çekebilir ve otomatik konumu kapatabilir.
- Koordinatlar ve hava verisi reklam/analitik amacıyla gönderilmez; mümkünse yalnızca yerel ayarlarda tutulur.
- Hava verisi sağlayıcısı, istek sıklığı ve gizlilik bağlantısı ayarlar ekranında açıkça gösterilir.
- Çevrimdışı kalındığında son veri kısa süre gösterilebilir; eski veri yeniymiş gibi uygulanmaz.

### Veri kaynağı ve eşitleme
- İlk adaptör için API anahtarı gerektirmeyen Open-Meteo değerlendirilir; üretim entegrasyonundan önce güncel kullanım koşulları ve atıf gereksinimleri doğrulanmalıdır.
- Otomatik konum yalnızca açık kullanıcı izniyle ve özellik etkinleştirildiğinde okunur; hava durumu yaklaşık 30 dakikada bir yenilenir. Konum tek seferlik başlangıçta alınır; konum değişikliği gerekiyorsa işletim sistemi konum servisi kontrollü biçimde yeniden sorgulanır.
- İstekler zaman aşımı, yeniden deneme aralığı ve hata durumunda geri çekilme ile sınırlandırılır.
- Ağ isteği çizim döngüsünde veya ana UI thread'inde çalışmaz.
- Gözlem zaman damgası ve yaş sınırı doğrulanır; gelecek zamanlı veya eski gözlem efektleri değiştiremez.

### Efekt politikası
- Kar kodları mevcut kar efektini, yağış/sağanak kodları mevcut yağmur efektini önerir.
- Yağış olmayan açık/bulutlu hava kullanıcının elle seçtiği modu değiştirmez.
- Rüzgâr hızı mevcut rüzgâr kontrolünün sınırlarına ölçeklenir; yön meteorolojik kuzey referansından mevcut pusula modeline çevrilir.
- Kullanıcı her zaman Elle / Hava durumuna göre / Kapalı seçenekleri arasında geçebilir.
- Kullanıcının elle yaptığı seçim, açıkça tekrar otomatik moda dönene kadar korunur.
- Düşük güç ve 4 GB RAM profillerinde güncelleme sıklığı azaltılır; animasyon kare hızı artırılmaz.

## 2. İlk 3 saniyelik görsel kanca

- Açılışta kısa ve sakin bir “Dışarıdaki hava masaüstünde” kartı: otomatik yaklaşık konumdan çözümlenen yer adı (varsa), sıcaklık, hava ikonu ve son güncelleme.
- Kart kalıcı bir pencere veya reklam gibi davranmaz; tepsi menüsünden açılıp kapatılır.
- Yağmur/kar değişimi sert kesme yerine birkaç saniyelik yumuşak geçiştir.
- Konum izni verilmediyse demo/sahte canlı veri gösterilmez; otomatik senkronizasyon başlamaz ve kullanıcıya izin/manuel yedek seçenekleri açıklanır.

## 3. Fareyle kar temizleme

- Mevcut imleç etkileşimi ve birikinti fiziği korunur; yeni etkileşim yalnızca kar birikintisinin bulunduğu alt kenar/başlık bölgelerinde tetiklenir.
- Hızlı sürtme, birikintiyi parçacıklara ayırır; parçacıklar mevcut yerçekimi ve birikme fiziğine katılır.
- Ekran altı birikinti miktarı sınırlandırılır; bellek büyümesi ve kalıcı performans kaybı olmaz.
- Etkileşim kapatılabilir ve klavye/erişilebilirlik kullanımını engellemez.

## 4. Türkiye'ye özel günler

- 23 Nisan: balonlar ve çiçeklerle neşeli, kısa ve isteğe bağlı efekt.
- 19 Mayıs ve 29 Ekim: kırmızı-beyaz renklerde zarif, düşük maliyetli efektler.
- Takvim Windows yerel tarihini kullanır; özel gün efektleri varsayılan olarak kapalıdır, kullanıcı açıp kapatabilir.
- Aynı anda birden fazla özel gün/normal mevsim efekti çakışmaz; özel gün bittiğinde önceki kullanıcı modu geri yüklenir.

## 5. Mola modu

- Tepsi menüsünden tek tıkla açılır; mevcut kar/yağmur atmosferini sakin yoğunlukta sürdürür.
- Efekt yoğunluğu ve hareket hızı düşürülür; kullanıcının seçili modu ve diğer ayarları kalıcı olarak ezilmez.
- Tekrar tıklanınca önceki profil geri yüklenir; çıkış/uyku durumlarında da ayar tutarlılığı korunur.

## 6. Ses tepkisi — deneysel

- İlk sürümde Spotify/YouTube hesaplarına bağlanılmaz ve içerik/şarkı bilgisi okunmaz.
- İleride yalnızca kullanıcının açık izniyle sistem loopback ses seviyesinden anonim RMS/beat zarfı hesaplanabilir; ses kaydı veya ağ aktarımı yapılmaz.
- Ses algılama kapatıldığında ilgili yakalama kaynağı tamamen serbest bırakılır.
- Erişilebilirlik, gizlilik ve düşük kaynak tüketimi testleri tamamlanmadan varsayılan özelliğe dönüşmez.

## 7. Kabul testleri

- Politika birim testleri: WMO kar/yağmur kodları, kuru hava davranışı, rüzgâr sınırları, yön normalizasyonu, eski/gelecek gözlem reddi.
- Ağ adaptörü: zaman aşımı, çevrimdışı, geçersiz JSON, HTTP hata kodu, sağlayıcı limitleri ve tekrar deneme.
- Gizlilik: izin verilmeden konum API'si çağrılmaması; izin geri çekildiğinde koordinat önbelleğinin temizlenmesi; ağ isteğine yalnızca gerekli yaklaşık koordinatların gönderilmesi.
- UI: Elle/Hava durumuna göre/Kapalı durumlarının yeniden başlatmada korunması ve manuel override'ın otomatikçe ezilmemesi.
- Görsel: kar/yağmur geçişi, fareyle kar temizleme, özel gün efektlerinin doğru tarihte açılıp kapanması, çoklu monitör ve yüksek DPI.
- Mola modu: tek tıkla açma/geri alma, önceki ayarların korunması ve düşük yoğunluk doğrulaması.
- Performans: 4 GB RAM hedef profili, boşta CPU, ağ istek sayısı, uyku/uyanma ve pil tasarrufu.
- Sosyal paylaşım: X için GIF/video çekiminde kullanıcı konumu, IP, hesap adı veya özel masaüstü içeriği görünmez.

## Uygulama sırası

1. Saf hava-politikası çekirdeği ve birim testleri. (Bu PR)
2. Windows konum izniyle otomatik yaklaşık konum adaptörü ve Open-Meteo istemcisi; izin reddi/konum servisi kapalı senaryoları için manuel yedek ve sahte veri olmadan entegrasyon testleri.
3. Tepsi menüsünde Elle / Hava durumu / Kapalı ve şehir/son güncelleme görünümü.
4. Fareyle kar temizleme etkileşimi.
5. Mola modu ve Türkiye özel gün temaları.
6. İzinli, yerel ses seviyesi tepkisi için ayrı deneysel PR.
