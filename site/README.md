# Kırağı web sayfası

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

Web sayfası indirme bağlantılarını `releases/latest/download/` üzerinden verir. Henüz ilk sürüm yayımlanmadıysa doğrudan dosya bağlantıları henüz çalışmayabilir.

## Ürün doğruluğu

Sayfa mevcut efektleri, geliştirilmekte olan mevsim otomasyonunu ve yol haritasındaki Kardan Adam Atölyesi'ni ayrı etiketlerle gösterir. Tamamlanmamış masaüstü özellikleri hazırmış gibi tanıtılmaz.

## Lisans

Uygulamanın PolyForm Noncommercial lisansı ve Snowhush zorunlu telif bildirimi ana depodaki LICENSE/README dosyalarında korunur.