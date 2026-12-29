<p align="center"><img src="branding/kiragi-logo.svg" width="760" alt="Kırağı — Masaüstü Kış Deneyimi"></p>

<h1 align="center">Kırağı</h1>
<p align="center"><strong>Masaüstünüzde yaşayan mevsimler.</strong></p>
<p align="center">Kar, yağmur, sonbahar yaprakları ve ilkbahar çiçekleri. Sakin, etkileşimli ve sistem kaynaklarına saygılı bir masaüstü atmosferi.</p>

---

## Kırağı nedir?

Kırağı, Windows, macOS ve Linux masaüstünde çalışan yerel bir mevsim deneyimidir. Kar taneleri ekranınızda süzülür; desteklenen yüzeylerde birikir, imlecinizle dağılır ve ayarlarınıza göre erir. Yağmur damlaları, sonbahar yaprakları ve ilkbahar çiçekleriyle masaüstünüz mevsime göre değişir.

Kırağı, gerçek Snowhush kaynak kodu üzerine geliştirilen bağımsız bir topluluk fork'udur. Bu depo; Kırağı'nın Türkçe deneyimini, marka kimliğini, ürün geliştirmelerini ve dağıtım çalışmalarını bir araya getirir.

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
- **Performans görünürlüğü:** Windows üzerinde CPU ve bellek ölçümleri ve günlük raporu.
- **Mikrofon seviyesi tepkisi (Windows):** İsteğe bağlı olarak varsayılan mikrofonun anlık tepe seviyesini rüzgâr katkısına dönüştürür. Ses kaydı yapmaz; doğrudan müzik dosyası/sistem sesi analiz etmez.
- **Klavye rüzgârı (Windows):** Yazma etkinliğine göre kısa süreli rüzgâr katkısı.
- **Canlı hava (Windows):** İzin verilen yaklaşık konumla Open-Meteo güncel hava verisi.
- **Odak araçları (Windows):** 25/5 Pomodoro, Mola modu ve tam ekran akıllı duraklatma.
- **Akıllı uygulama profilleri (Windows):** VS Code, tarayıcı ve oyun kullanımına göre profil davranışı.
- **Kalıcı tercihler:** Kullanıcı ayarlarının yeniden başlatma sonrasında korunması.
- **Türkçe arayüz:** Menü, ayar, bildirim ve kurulum metinleri.

Ayrıntılar: [Ürün tanımı ve geliştirme ilkeleri](PRODUCT.md) · [Ürün özellikleri](docs/KIRAGI-PRODUCT-FEATURES.md).

## Web sitesi ve paylaşım

Tanıtım sayfası `site/` dizinindedir. Statik sayfa Vercel üzerinde `site/` kök diziniyle yayımlanacak şekilde hazırlanmıştır. Ürün sayfası mevcut özelliklerle yol haritasını ayrı gösterir; indirme bağlantıları GitHub Releases varlıklarına yönelir. Canlı alan adı ve dağıtım durumu doğrulanmadan resmî web adresi ilan edilmez.

## İndirme

Windows sürümünde kurulum EXE, tek dosyalık uygulama EXE, taşınabilir ZIP ve MSIX paketleri GitHub Actions ile hazırlanır. SHA-256 doğrulama listesi sürüm varlıklarına eklenir. Resmî Kırağı derlemeleri ve sürümler yalnızca bu deponun GitHub Releases sayfasında yayımlanır:

**[Kırağı sürümlerini görüntüle](https://github.com/Nexora88/kis-ruhu/releases)**

En güncel Windows ve Linux paketleri sürüm sayfasındaki varlıklardan indirilir. Her sürümde SHA-256 doğrulama dosyası bulunur. macOS derlemesi CI ile doğrulanır; indirilebilir macOS paketi henüz resmî dağıtım varlığı değildir.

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

## Kaynak ve lisans

Kırağı, [Mykhailo Bezruchko'nun Snowhush projesinden](https://github.com/mbezruchko/Snowhush) çatallanmıştır. Özgün motorun ve yukarı akış kodunun telif hakları ilgili hak sahibine aittir. Kırağı markası ve bu fork'ta yapılan geliştirmeler özgün motorun yazarlığı iddiası değildir.

Lisans: [PolyForm Noncommercial License 1.0.0](LICENSE). Ticari kullanım veya dağıtım için hak sahibinden ayrıca izin alınmalıdır.

**Korunması gereken zorunlu bildirim:**

> Required Notice: Copyright 2026 Mykhailo Bezruchko (https://github.com/mbezruchko/Snowhush)
