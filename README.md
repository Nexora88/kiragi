<p align="center"><img src="branding/kiragi-logo.svg" width="640" alt="Kırağı — Masaüstü Kış Deneyimi"></p>
<h1 align="center">Kırağı</h1><p align="center"><strong>Masaüstü Kış Deneyimi</strong></p>
<p align="center">Masaüstünüzde usulca yağan kar. Pencerelerin kenarlarında biriken, imlecinizle dağılan hafif bir kış katmanı.</p>

---

## Kırağı nedir?
Kırağı, Windows, macOS ve Linux masaüstünde çalışan yerel bir masaüstü efekt uygulamasıdır. Kar taneleri ekranda süzülür; uygun pencere kenarlarında birikir, imleçle dağıtılabilir ve ayarlara göre zamanla erir. Uygulamanın kaynak kodu bu depoda geliştirilir.

Bu depo, [Mykhailo Bezruchko'nun Snowhush açık kaynak projesinden](https://github.com/mbezruchko/Snowhush) çatallanmıştır. Kırağı markası, Türkçe deneyim ve platform uyarlamaları bu depo kapsamında geliştirilmektedir. Yukarı akış projesinin lisansı ve zorunlu telif bildirimi korunur.

## Platformlar
- **Windows 10/11:** sistem tepsisi üzerinden ayarlar ve masaüstü katmanı.
- **macOS:** menü çubuğu uygulaması.
- **Linux:** Wayland üzerinde KDE Plasma 6, Hyprland, Sway ve niri desteği.

Platform özellikleri aynı değildir; ayrıntılar ilgili kaynak kodunda ve sürüm notlarında belirtilir.

## Katkı ve test

- Katkı kuralları: [CONTRIBUTING.md](CONTRIBUTING.md)
- Windows temiz kurulum ve eski Snowhush kurulumundan yükseltme kontrol listesi: [docs/WINDOWS-UPGRADE-TEST.md](docs/WINDOWS-UPGRADE-TEST.md)
- Kırağı mevsimsel ürün özellikleri ve geliştirme planı: [docs/KIRAGI-PRODUCT-FEATURES.md](docs/KIRAGI-PRODUCT-FEATURES.md)
- Marka ve eski kurulum uyumluluğu denetimi: `python scripts/check-branding.py`

## Windows'ta derleme
Windows uygulamasını derlemek için:
```powershell
cargo build --locked --release --bin Snowhush --manifest-path windows/Cargo.toml
```
Kurulum paketi CI iş akışında uygulama ikilisi oluşturulduktan sonra paketlenir. Teknik ikili adları ve mevcut kurulum konumları, eski kurulumların güncellenebilmesi için şimdilik korunur.

## Geliştirme ilkeleri
1. Önce Kırağı kimliği, Türkçe menüler, ayarlar ve bildirimler.
2. Windows 10/11 masaüstü ve sistem tepsisi uyumluluğu.
3. Efekt ayarları küçük, ölçülebilir ve ayrı değişikliklerle.
4. Düşük donanımlı bilgisayarlarda CPU/RAM ölçümü ve optimizasyon.
5. Her değişiklikte GitHub Actions derleme/testleri ve incelenebilir PR.

**Korunan hassas alanlar:** Fizik simülasyonu ve pencere yakalama/izleme sistemi, ayrıca açıkça planlanmadıkça değiştirilmez.

## Lisans ve kaynak bildirimi
Bu depo, yukarı akıştaki [Snowhush](https://github.com/mbezruchko/Snowhush) projesinin türevidir. Lisans: [PolyForm Noncommercial License 1.0.0](LICENSE). Kişisel kullanım, hobi, araştırma ve ticari olmayan geliştirme koşulları lisans metnine tabidir. Satış, ticari dağıtım veya ticari kullanım için hak sahibinden ayrıca izin alınmalıdır.

**Zorunlu bildirim (korunmalıdır):**
> Required Notice: Copyright 2026 Mykhailo Bezruchko (https://github.com/mbezruchko/Snowhush)

Yukarı akış telif ve lisans bildirimleri silinmez veya Kırağı'ya mal edilmez. Kırağı markası bu fork'un kullanıcı arayüzü ve dokümantasyon kimliğidir; özgün motorun yazarlığı iddiası değildir.
