# Sürüm yayımlama

Kırağı sürümleri bu deponun GitHub Releases sayfasında yayımlanır:

https://github.com/Nexora88/kis-ruhu/releases

## Paketler
- Windows: kullanıcı başına kurulum paketi ve MSIX.
- macOS: imzalama/noterleştirme gerektiren DMG ve Sparkle güncelleme akışı.
- Linux: AppImage, DEB, RPM ve arşiv paketi.

Paketler yalnızca ilgili platformun derleme ve imzalama koşulları doğrulandıktan sonra yayımlanır. İmzalanmamış Windows kurulumunda SmartScreen uyarısı görülebilir.

## Windows
Windows uygulaması `windows/` dizinindedir. Derleme ve paketleme komutları README ve Windows kontrol listesinde tutulur. Eski Snowhush teknik ikili adı ve kurulum yolu, mevcut kullanıcıların yükseltme akışını korumak için değiştirilmez.

## macOS
macOS uygulaması `Sources/Snowhush/` içindedir. Bundle identifier ve URL şeması, mevcut kurulum ve davet bağlantılarını bozmayacak şekilde korunur. Sparkle güncelleme beslemesi Kırağı'nın GitHub Releases deposunu kullanır.

## Linux
Linux uygulaması `linux/` dizinindedir ve Wayland tabanlı masaüstlerini hedefler. Dağıtım paketleri sürüm iş akışında üretilir.

## Web sayfası ve yapılandırma
Tanıtım sayfası `site/` dizinindedir. Özel alan adı henüz tanımlı değildir. Çevrim içi kartopu özelliğinin röle ayarları bu depodaki `site/relay.json` dosyasından, GitHub'ın ham içerik adresi üzerinden okunur; eski Snowhush alan adına bağımlılık kaldırılmıştır.

## Kontroller
Her PR ve `main` dalına gönderim GitHub Actions ile biçimlendirme, test ve platform derleme kontrollerinden geçmelidir. Gerçek Windows yükseltme testi ayrıca Windows 10/11 üzerinde yapılmalıdır.
