<p align="center"><img src="branding/kiragi-logo.svg" width="760" alt="Kırağı — Masaüstü Kış Deneyimi"></p>

<h1 align="center">Kırağı</h1>
<p align="center"><strong>Masaüstünüzde yaşayan mevsimler.</strong></p>
<p align="center"><sub>2027 · Yeni yılda da masaüstünüzde yaşayan mevsimler.</sub></p>
<p align="center">Kar, yağmur, sonbahar yaprakları ve ilkbahar çiçekleri. Sakin, etkileşimli ve sistem kaynaklarına saygılı bir masaüstü atmosferi.</p>

---

## Kırağı nedir?

Kırağı, Windows, macOS ve Linux masaüstünde çalışan yerel bir mevsim deneyimidir. Kar taneleri ekranınızda süzülür; desteklenen yüzeylerde birikir, imlecinizle dağılır ve ayarlarınıza göre erir. Yağmur damlaları, sonbahar yaprakları ve ilkbahar çiçekleriyle masaüstünüz mevsime göre değişir.

Kırağı, gerçek Snowhush kaynak kodu üzerine geliştirilen bağımsız bir topluluk fork'udur. Kırağı, Ahmet Eymen Bakraç tarafından geliştirilmektedir. Bu depo; Kırağı'nın Türkçe deneyimini, marka kimliğini, ürün geliştirmelerini ve dağıtım çalışmalarını bir araya getirir.

## Mevsim deneyimleri

- **Kış:** Kar yağışı, yüzeylerde birikme, rüzgârla savrulma, imleçle dağıtma ve erime.
- **Yağmur:** Yağış, sıçrama ve desteklenen yüzeylerde cam damlaları.
- **Sonbahar:** Dönerek düşen, biriken ve etkileşimle dağılan yapraklar.
- **İlkbahar:** Kiraz çiçeği yaprakları.
- **Kardan adamlar ve kartopu:** Desteklenen masaüstü derinlik modunda kardan adamlar ve arkadaşlarla çevrim içi kartopu odaları.
- **Yeni yıl:** Aralık boyunca yılbaşı ağacı ve havai fişekler; yılbaşı gecesi gece yarısına kalan son 10 saniyede geri sayım.

Platformlar arasında özellik ve davranış farklılıkları olabilir. Her özelliğin tüm işletim sistemlerinde aynı şekilde çalıştığı varsayılmamalıdır.

## Kırağı'nın ürün özellikleri

- **Yoğunluk profilleri:** Tasarruf, Dengeli, Canlı ve Yoğun.
- **Rüzgâr seçenekleri:** Durgun, Esinti ve Poyraz.
- **Düşük donanım odağı:** Gereksiz arka plan yükünü azaltmaya ve hafif profilde çalışmaya öncelik.
- **Performans görünürlüğü (Windows):** CPU ve bellek ölçümleri ile yerel günlük raporu.
- **Sistem sesi tepkisi (Windows):** Varsayılan hoparlör/kulaklık çıkışının anlık tepe seviyesini rüzgâra dönüştürür; ses örneği kaydetmez, saklamaz veya göndermez.
- **Klavye rüzgârı (Windows):** Yazma etkinliğine göre kısa süreli rüzgâr katkısı.
- **Canlı hava (Windows):** Kullanıcının izniyle yaklaşık konum üzerinden Open-Meteo hava verisi.
- **Odak araçları (Windows):** 25/5 Pomodoro, tek tıkla Mola modu ve tam ekran akıllı duraklatma.
- **Akıllı uygulama profilleri (Windows):** VS Code, tarayıcı ve oyun kullanımına göre efekt profilleri.
- **Kalıcı tercihler:** Kullanıcı ayarlarının yeniden başlatma sonrasında korunması.
- **Türkçe arayüz:** Menü, ayar, bildirim ve kurulum metinleri.

Ayrıntılar: [Ürün tanımı ve geliştirme ilkeleri](PRODUCT.md) · [Ürün özellikleri](docs/KIRAGI-PRODUCT-FEATURES.md).

## Gerçek uygulama demosu

![Kırağı 0.17.1 çalışan Windows masaüstünde kar yağışı](docs/media/kiragi-real-desktop.png)

- [10 saniyelik MP4 demosunu izle](docs/media/kiragi-real-demo.mp4)
- [Animasyonlu GIF demosunu görüntüle](docs/media/kiragi-real-demo.gif)

Kayıt: Windows 11, 1366×768 masaüstü, Kırağı 0.17.1. Ekran yakalama sırasında efektlerin görünmesi için uygulamanın ekran görüntülerinde gösterim ayarı geçici olarak açılmış, kayıt sonrasında önceki tercihe döndürülmüştür.

## Web sitesi ve paylaşım

Web sitesi `site/` dizinindedir. Ürün tanıtımı, mevcut özellikler ile geliştirme planının ayrımı, GitHub Releases bağlantısı ve gizlilik açıklamasını içerir. README'deki logo marka görselidir. Aşağıdaki ekran görüntüsü ve 10 saniyelik GIF/MP4, Windows üzerinde çalışan Kırağı 0.17.1 uygulamasından doğrudan masaüstü yakalama ile alınmıştır; temsili görsel değildir.

## İndirme

Windows sürümünde kurulum EXE, tek dosyalık uygulama EXE, taşınabilir ZIP ve MSIX paketleri GitHub Actions ile hazırlanır. SHA-256 doğrulama listesi sürüm varlıklarına eklenir. Resmî Kırağı derlemeleri ve sürümler yalnızca bu deponun GitHub Releases sayfasında yayımlanır:

**[Kırağı v0.18.0 sürümünü indir](https://github.com/Nexora88/kiragi/releases/tag/v0.18.0)** — 31 Aralık 2026 tarihinde yayımlanan en son Kırağı sürümü.

Windows kurulum paketi, taşınabilir ZIP ve MSIX dosyası sürüm sayfasında bulunur. İndirmeden önce sürüm varlıklarındaki `SHA256SUMS.txt` dosyasıyla dosya bütünlüğünü doğrulayın. Eski Snowhush paketlerini Kırağı'nın resmî sürümü gibi sunmuyoruz.

### Windows SmartScreen hakkında

Windows, yeni veya yaygın indirilmemiş bir geliştirici tarafından imzalanmamış uygulamada “Windows bilgisayarınızı korudu” uyarısı gösterebilir. Bu uyarı tek başına dosyanın zararlı olduğunu göstermez; ancak devam etmeden önce yalnızca bu depodaki [v0.18.0 resmî sürümünü](https://github.com/Nexora88/kiragi/releases/tag/v0.18.0) indirdiğinizi ve SHA-256 değerinin sürümde yayımlanan listeyle eşleştiğini doğrulayın. Doğrulama tamam ve kaynağa güveniyorsanız **Ek bilgi → Yine de çalıştır** seçeneğini kullanabilirsiniz. Emin değilseniz çalıştırmayın.

- [Windows kurulum EXE'si için VirusTotal hash araması](https://www.virustotal.com/gui/file/7dc159f01e78ee1bb238a4c50106037a136c0069e0ee89ba1f9aac9c1b94ddf0) (bu bağlantı bir tarama sonucu garantisi değildir).
- [SHA-256 doğrulama dosyası](https://github.com/Nexora88/kiragi/releases/latest/download/SHA256SUMS.txt).

## Platformlar

- **Windows 10/11:** Sistem tepsisi ve masaüstü katmanı.
- **macOS:** Menü çubuğu uygulaması.
- **Linux:** Wayland üzerinde KDE Plasma 6, Hyprland, Sway ve niri.

Eski kurulumlarla uyumluluk için bazı teknik dosya adları, ikili adları ve protokol tanımlayıcıları korunur; bunlar kullanıcıya görünen Kırağı markasını değiştirmez.

## Geliştirme ve test

Windows derlemesi:

```powershell
cargo build --locked --release --bin Snowhush --manifest-path windows/Cargo.toml
```

Simülasyon testleri:

```sh
cargo test --locked --manifest-path core/Cargo.toml
```

Marka ve çeviri denetimi:

```sh
python scripts/check-branding.py
```

- [Katkı rehberi](CONTRIBUTING.md)
- [Windows kurulum ve yükseltme kontrol listesi](docs/WINDOWS-UPGRADE-TEST.md)
- [Ürün özellikleri ve yol haritası](docs/KIRAGI-PRODUCT-FEATURES.md)

## Mühendislik ilkeleri

1. Gerçek uygulamanın mimarisini geliştir; ayrı ve sahte prototip üretme.
2. Fizik/simülasyon motorunu ve pencere yakalama/izleme sistemini gerekçe, ölçüm ve regresyon testi olmadan değiştirme.
3. Efekt ve performans değişikliklerini küçük, ölçülebilir adımlarla yap.
4. Düşük donanımda CPU, RAM ve pil tüketimini gözet.
5. Her değişikliği GitHub Actions ve gerçek Windows testiyle doğrula.
6. Test edilmemiş bir derlemeyi başarılı olarak tanıtma.

## Geliştirici, kaynak ve lisans

**Geliştirici:** Ahmet Eymen Bakraç.

Kırağı bağımsız olarak geliştirilen, ücretsiz ve ticari olmayan bir hobi/topluluk projesidir. Kaynak kodu açık biçimde yayımlanır, incelenebilir ve katkılara açıktır; ancak bu durum ticari kullanım izni vermez. Proje, PolyForm Noncommercial License 1.0.0 koşullarına tabidir.

## Kaynak ve lisans

Kırağı, [Mykhailo Bezruchko'nun Snowhush projesinden](https://github.com/mbezruchko/Snowhush) çatallanmıştır. Özgün Snowhush motoru ve yukarı akış kodu için telif ve kaynak atfı korunur. Özgün motorun ve yukarı akış kodunun telif hakları ilgili hak sahibine aittir. Kırağı markası ve bu fork'ta yapılan geliştirmeler özgün motorun yazarlığı iddiası değildir.

Lisans: [PolyForm Noncommercial License 1.0.0](LICENSE). Lisans ticari olmayan amaçlara izin verir; ticari kullanım bu lisans kapsamında değildir. Ticari kullanım düşünülüyorsa hak sahibinden ayrıca yazılı izin alınmalıdır.

**Korunması gereken zorunlu bildirim:**

> Required Notice: Copyright 2026 Mykhailo Bezruchko (https://github.com/mbezruchko/Snowhush)
