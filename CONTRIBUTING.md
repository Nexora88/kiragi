# Katkı Rehberi

Kırağı, Snowhush açık kaynak projesinin ticari olmayan bir fork'udur. Katkılar bu deponun Kırağı markası, Türkçe deneyimi ve platform uyarlamalarını geliştirir.

## Değişiklik sınırları

- Fizik simülasyonu, parçacık davranışı, pencere yakalama/izleme ve render altyapısını açıkça gerekli olmadıkça değiştirmeyin.
- Bu alanlara dokunan zorunlu bir hata düzeltmesinde önce sorunu tekrarlanabilir biçimde tanımlayın; ölçüm, regresyon testi ve ayrı PR sağlayın.
- Marka değişikliklerinde kullanıcıya görünen adları güncelleyin; dosya adlarını, paket kimliklerini, protokol şemalarını ve eski kurulum yollarını otomatik toplu değiştirmeyin.
- Özgün Snowhush telif ve lisans bildirimlerini koruyun.

## Dil ve arayüz

- Kullanıcıya görünen her yeni metni yerelleştirme anahtarından üretin.
- Yeni bir İngilizce anahtar eklendiğinde tüm desteklenen locale dosyalarına karşılığını ekleyin.
- Türkçe metinlerde doğru karakterleri (ç, ğ, ı, İ, ö, ş, ü) kullanın.
- Tepsi, kurulum, bildirim, erişilebilirlik etiketi ve otomatik başlatma metinlerini de arayüzün parçası kabul edin.

## Doğrulama

PR açmadan önce uygun olduğunda:
1. `python scripts/check-branding.py`
2. İlgili Rust paketinde `cargo fmt --check`
3. İlgili platformda `cargo test --locked` ve `cargo build --locked --release`
4. Windows değişikliklerinde uygulama ve kurulum paketini ayrı ayrı derleyin.
5. Eski sürümden yükseltme ve temiz kurulum senaryolarını kontrol edin.

CI veya gerçek platform testi yapılmadıysa PR açıklamasında bunu açıkça belirtin. Derleme başarısı varsaymayın.

## Lisans

Bu depo PolyForm Noncommercial License 1.0.0 koşullarına tabidir. Ticari kullanım ve dağıtım için hak sahibinden ayrıca izin alınmalıdır. Zorunlu bildirim:

> Required Notice: Copyright 2026 Mykhailo Bezruchko (https://github.com/mbezruchko/Snowhush)
