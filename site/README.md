# Kırağı web sayfası

Son içerik güncellemesi: **1 Ocak 2027**.

Bu dizin Vercel üzerinde yayımlanacak statik tanıtım ve indirme sayfasıdır. Vercel projesinde Framework `Other`, Root Directory `site`, Build Command ve Output Directory boş bırakılmalıdır.

## Vercel

- Framework: Other / Static
- Root Directory: `site`
- Build Command: boş
- Output Directory: boş (root'taki statik dosyalar)
- Production branch: `main`

Her GitHub sürümünde `site/index.html` içindeki `releases/latest/download/` bağlantıları aynı kalır. İndirilebilir paketler yalnızca gerçekten yayımlanmış GitHub Release varlıkları üzerinden sunulur; macOS derlemesi CI tarafından doğrulanmadıkça indirilebilir paket gibi gösterilmez:

- `Kiragi-Windows-x64-Kurulum.exe`
- `Kiragi-Windows-x64-Portable.zip`
- `Kiragi-Windows-x64.msix`

Web sayfasındaki indirme düğmeleri doğrudan [Kırağı v0.18.0 sürüm sayfasına](https://github.com/Nexora88/kiragi/releases/tag/v0.18.0) gider. Windows paketleri, SHA-256 doğrulama dosyası ve sürüm notları bu sayfada yayımlanır. SmartScreen açıklaması ve v0.18.0 kurulum EXE'sinin SHA-256 tabanlı VirusTotal arama bağlantısı ana sayfada bulunur; hash araması, önceden tarama yapılmış olduğu anlamına gelmez.

## Ürün doğruluğu

Sayfa mevcut efektleri, geliştirilmekte olan mevsim otomasyonunu ve yol haritasındaki Kardan Adam Atölyesi'ni ayrı etiketlerle gösterir. Tamamlanmamış masaüstü özellikleri hazırmış gibi tanıtılmaz.

## Lisans

Uygulamanın PolyForm Noncommercial lisansı ve Snowhush zorunlu telif bildirimi ana depodaki LICENSE/README dosyalarında korunur.