<p align="center"><img src="branding/kiragi-logo.svg" width="640" alt="Kırağı — Masaüstü Kış Deneyimi"></p>

<h1 align="center">Kırağı</h1>
<p align="center"><strong>Masaüstünüzde yaşayan mevsimler.</strong></p>
<p align="center">Kar, yağmur, sonbahar yaprakları ve ilkbahar çiçekleriyle masaüstünüze hafif, etkileşimli bir atmosfer katın.</p>

---

## Kırağı nedir?

Bu depo, Nexora88 tarafından sürdürülen Kırağı projesinin ana geliştirme alanıdır. README logosu, paylaşılan Kırağı kurumsal görseline göre yenilendi.

Kırağı, masaüstünüzün üzerinde çalışan yerel bir mevsim ve atmosfer uygulamasıdır. Ekranınızda süzülen kar taneleri desteklenen pencere kenarlarında birikir; imlecinizle dağıtabilir, rüzgârı değiştirebilir ve birikimin zamanla erimesini sağlayabilirsiniz. Mevsim modlarıyla yağmura, sonbahar yapraklarına veya ilkbahar kiraz çiçeklerine geçebilirsiniz.

Bu depo Kırağı'nın geliştirme merkezidir. Ürün kimliği, Türkçe deneyim, ayarlar, Windows uyumluluğu, performans çalışmaları ve dokümantasyon burada yürütülür.

## Mevsimler ve etkileşim

- **Kış:** Kar yağışı, yüzeylerde birikme, rüzgârla savrulma, imleçle dağıtma ve erime.
- **Yağmur:** Yağış, sıçrama ve desteklenen yüzeylerde cam damlaları.
- **Sonbahar:** Dönerek düşen, biriken ve etkileşimle dağılan yapraklar.
- **İlkbahar:** Işıkta parlayan kiraz çiçeği yaprakları.
- **Yılbaşı:** Özel çam ağacı, hediyeler ve havai fişekler; yerel saate göre gece yarısından önceki son 10 saniyede geri sayım.
- **Derin etkileşim:** Desteklenen platformlarda masaüstü duvar kâğıdının derinliğine uyumlu efektler ve kardan adamlar.
- **Kartopu savaşı:** Derin etkileşim açıkken kardan adamlara kartopu atma ve arkadaşlarla çevrim içi oda oluşturma.

Platformlar arasında özellik ve davranış farklılıkları olabilir. Bir özelliğin her işletim sisteminde aynı şekilde çalıştığı varsayılmamalıdır.

## Kırağı'ya özel geliştirmeler

Ürün geliştirme hedeflerimiz:

1. **Kimlik:** Kırağı adı, simgesi, tepsi menüsü ve tutarlı ürün dili.
2. **Türkçe:** Menülerin, ayarların, bildirimlerin ve yardım metinlerinin eksiksiz Türkçeleştirilmesi.
3. **Windows deneyimi:** Windows 10/11 masaüstü, tepsi, kurulum ve yükseltme uyumluluğu.
4. **Efekt profilleri:** Tasarruf, Dengeli, Canlı ve Yoğun profilleri; anlaşılır rüzgâr seçenekleri.
5. **Performans:** CPU ve bellek ölçümü; özellikle düşük donanımlı bilgisayarlar için hafif çalışma.
6. **Mevsimsel etkileşim:** Kardan adam oluşturma, kartopu ve mevsimlere özgü küçük masaüstü etkileşimleri.
7. **Kalıcı ayarlar:** Kullanıcı tercihlerinin uygulama yeniden başlatıldığında korunması.

Ayrıntılı ürün bilgileri ve mevcut özelliklerin durumu: [Kırağı ürün özellikleri](docs/KIRAGI-PRODUCT-FEATURES.md).

## Platformlar

- **Windows 10/11:** Sistem tepsisi ve masaüstü katmanı. Teknik ikili ve bazı kurulum yolları, eski Snowhush kurulumlarıyla uyumluluk için korunur.
- **macOS:** Menü çubuğu uygulaması.
- **Linux:** Wayland üzerinde KDE Plasma 6, Hyprland, Sway ve niri desteği.

Platforma özgü ayrıntılar ve bilinen sınırlamalar ilgili kaynak kodunda belgelenir.

## Geliştirme ve test

Windows derlemesi:

```powershell
cargo build --locked --release --bin Snowhush --manifest-path windows/Cargo.toml
```

Temel simülasyon testleri:

```sh
cargo test --locked --manifest-path core/Cargo.toml
```

Marka, çeviri ve uyumluluk denetimi:

```sh
python scripts/check-branding.py
```

- [Katkı kuralları](CONTRIBUTING.md)
- [Windows kurulum ve yükseltme kontrol listesi](docs/WINDOWS-UPGRADE-TEST.md)
- [Kırağı ürün özellikleri ve yol haritası](docs/KIRAGI-PRODUCT-FEATURES.md)
- [Kardan Adam Atölyesi — teknik tasarım](docs/KARDAN-ADAM-ATOLYESI.md)

## Tasarım ve mühendislik ilkeleri

- Gerçek uygulamanın mevcut mimarisini geliştir; sahte veya ayrı bir prototip üretme.
- Fizik/simülasyon motorunu ve pencere yakalama/izleme sistemini açık teknik gerekçe, ölçüm ve regresyon testi olmadan değiştirme.
- Görsel ve performans değişikliklerini küçük, ölçülebilir adımlarla yap.
- Render döngüsüne gereksiz iş ekleme.
- Her değişikliği mümkün olduğunda GitHub Actions ve gerçek Windows testiyle doğrula.
- Kullanıcıya başarısız veya henüz denenmemiş bir derlemeyi başarılı diye sunma.

## Kaynak ve lisans

Kırağı, [Mykhailo Bezruchko'nun Snowhush projesinden](https://github.com/mbezruchko/Snowhush) çatallanmıştır. Özgün motorun ve yukarı akış kodunun telif hakları ilgili hak sahibine aittir. Bu depodaki Kırağı markası, ürün arayüzü, Türkçe deneyim ve bu fork'ta yapılan geliştirmeleri tanımlar; özgün motorun yazarlığı iddiası değildir.

Lisans: [PolyForm Noncommercial License 1.0.0](LICENSE). Kullanım ve dağıtım koşulları lisans metnine tabidir. Ticari kullanım veya dağıtım için hak sahibinden ayrıca izin alınmalıdır.

**Korunması gereken zorunlu bildirim:**

> Required Notice: Copyright 2026 Mykhailo Bezruchko (https://github.com/mbezruchko/Snowhush)

Yukarı akış lisans ve telif bildirimleri silinmez veya Kırağı'ya mal edilmez.
