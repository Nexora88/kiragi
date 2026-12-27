<p align="center"><img src="branding/kiragi-logo.svg" width="640" alt="Kırağı — Masaüstü Kış Deneyimi"></p>

<h1 align="center">Kırağı</h1>
<p align="center"><strong>Masaüstünüzde yaşayan mevsimler.</strong></p>
<p align="center">Kar, yağmur, sonbahar yaprakları ve ilkbahar çiçekleriyle masaüstünüze hafif, etkileşimli bir atmosfer katın.</p>

<p align="center">
  <a href="https://github.com/Nexora88/kis-ruhu/releases/latest">Sürümleri ve Windows indirmelerini gör</a>
  ·
  <a href="https://github.com/Nexora88/kis-ruhu">Kaynak kodu</a>
</p>

---

## Kırağı nedir?

Bu depo, Nexora88 tarafından sürdürülen Kırağı çatallanmasının geliştirme merkezidir. Kırağı'nın ürün kimliği, Türkçe deneyimi ve bu depoda yapılan geliştirmeler burada yürütülür.

Kırağı, masaüstünüzün üzerinde çalışan yerel bir mevsim ve atmosfer uygulamasıdır. Ekranınızda süzülen kar taneleri desteklenen pencere kenarlarında birikir; imlecinizle dağıtabilir, rüzgârı değiştirebilir ve birikimin zamanla erimesini sağlayabilirsiniz. Mevsim modlarıyla yağmura, sonbahar yapraklarına veya ilkbahar kiraz çiçeklerine geçebilirsiniz.

## Mevsimler ve etkileşim

- **Kış:** Kar yağışı, yüzeylerde birikme, rüzgârla savrulma, imleçle dağıtma ve erime.
- **Yağmur:** Yağış, sıçrama ve desteklenen yüzeylerde cam damlaları.
- **Sonbahar:** Dönerek düşen, biriken ve etkileşimle dağılan yapraklar.
- **İlkbahar:** Işıkta parlayan kiraz çiçeği yaprakları.
- **Yılbaşı:** Özel çam ağacı, hediyeler ve havai fişekler; yerel saate göre gece yarısından önceki son 10 saniyede geri sayım.
- **Derin etkileşim:** Desteklenen platformlarda masaüstü duvar kâğıdının derinliğine uyumlu efektler ve kardan adamlar.
- **Kartopu savaşı:** Derin etkileşim açıkken kardan adamlara kartopu atma ve arkadaşlarla çevrim içi oda oluşturma.

Platformlar arasında özellik ve davranış farklılıkları olabilir. Bir özelliğin her işletim sisteminde aynı şekilde çalıştığı varsayılmamalıdır.

## İndirme ve kurulum

Hazır paketler [GitHub Releases](https://github.com/Nexora88/kis-ruhu/releases) sayfasında yayımlanır. Windows yayın hattı şu dosyaları üretir:

- **Kurulum:** Kiragi-Windows-x64-Kurulum.exe
- **Taşınabilir paket:** Kiragi-Windows-x64-Portable.zip
- **MSIX:** Kiragi-Windows-x64.msix (imzalama/yükleme koşulları Windows'a göre değişebilir).

Henüz bir sürüm yayımlanmamışsa Releases sayfasında indirme paketi bulunmayabilir. Kaynak kodundan derleme adımları aşağıdadır.

## Kırağı'ya özel geliştirmeler

1. **Kimlik:** Kırağı adı, simgesi, tepsi menüsü ve tutarlı ürün dili.
2. **Türkçe:** Menülerin, ayarların, bildirimlerin ve yardım metinlerinin eksiksiz Türkçeleştirilmesi.
3. **Windows deneyimi:** Windows 10/11 masaüstü, tepsi, kurulum ve yükseltme uyumluluğu.
4. **Efekt profilleri:** Tasarruf, Dengeli, Canlı ve Yoğun profilleri; anlaşılır rüzgâr seçenekleri.
5. **Performans:** CPU ve bellek ölçümü; özellikle düşük donanımlı bilgisayarlar için hafif çalışma.
6. **Mevsimsel etkileşim:** Kardan adam oluşturma, kartopu ve mevsimlere özgü masaüstü etkileşimleri.
7. **Kalıcı ayarlar:** Kullanıcı tercihlerinin uygulama yeniden başlatıldığında korunması.

## Platformlar

- **Windows 10/11:** Sistem tepsisi ve masaüstü katmanı. Teknik ikili ve bazı kurulum yolları, eski Snowhush kurulumlarıyla uyumluluk için korunur.
- **macOS:** Menü çubuğu uygulaması.
- **Linux:** Wayland üzerinde KDE Plasma 6, Hyprland, Sway ve niri desteği.

## Geliştirme ve test

Windows derlemesi:

    cargo build --locked --release --bin Snowhush --manifest-path windows/Cargo.toml

Temel simülasyon testleri:

    cargo test --locked --manifest-path core/Cargo.toml
    python scripts/check-branding.py

- [Katkı kuralları](CONTRIBUTING.md)
- [Windows kurulum ve yükseltme kontrol listesi](docs/WINDOWS-UPGRADE-TEST.md)
- [Kırağı ürün özellikleri](docs/KIRAGI-PRODUCT-FEATURES.md)

## Tanıtım videosu

README'ye eklenecek 5–10 saniyelik GIF/video, uygulamanın gerçek Windows sürümünden kaydedilecektir. Kar birikimi ve Kardan Adam Atölyesi'nin gerçek arayüz kaydı tamamlanmadan temsili bir animasyon ürün demosu olarak sunulmaz.

## Kaynak ve lisans

Kırağı, [Mykhailo Bezruchko'nun Snowhush projesinden](https://github.com/mbezruchko/Snowhush) çatallanmıştır. Özgün motorun ve yukarı akış kodunun telif hakları ilgili hak sahibine aittir. Kırağı adı, görsel kimliği, Türkçe deneyimi ve bu çatallanmadaki geliştirmeler Nexora88 tarafından sürdürülür; özgün motorun yazarlığı iddiası değildir.

**Ücretsiz kullanım:** Bu yazılım PolyForm Noncommercial License 1.0.0 kapsamında kişisel, hobi, araştırma ve diğer izin verilen ticari olmayan amaçlarla ücretsiz kullanılabilir. Bu lisans ticari kullanım veya ticari dağıtım hakkı vermez. Ticari kullanım için özgün hak sahibinden ayrıca izin alınmalıdır. Dağıtım yaparken lisans dosyasını ve zorunlu telif bildirimini koruyun.

Lisans: [PolyForm Noncommercial License 1.0.0](LICENSE).

**Zorunlu bildirim:**

> Required Notice: Copyright 2026 Mykhailo Bezruchko (https://github.com/mbezruchko/Snowhush)
