# Kırağı tanıtım kaydı — Windows

README'de kullanılacak GIF/video, uygulamanın gerçek Windows sürümünden kaydedilmelidir. Maket veya yapay ekran kaydı, çalışan ürünün kanıtı olarak kullanılmaz.

## 8 saniyelik çekim akışı

1. 0–2 sn: Kırağı masaüstünde hafif kar yağışı; pencere kenarlarında birikim görünür.
2. 2–4 sn: İmleç kar birikimini dağıtır; rüzgâr ayarı değiştirilir.
3. 4–6 sn: Kardan Adam Atölyesi açılır ve kullanıcı gövdeyi masaüstüne yerleştirir.
4. 6–8 sn: Kırağı logosu ve uygulamanın adı görünür.

## Kayıt ve dışa aktarma

- Windows ekran kaydı: Xbox Game Bar (Win + Alt + R) veya OBS.
- 1280×720 veya 1600×900, 30 FPS; fare hareketleri yavaş ve net.
- Kişisel bildirimleri, hesap adlarını ve özel bilgileri kayda alma.
- Önce MP4 kaydet; ardından FFmpeg ile 8 saniyeye kırpıp 720p, 12–15 FPS ve 2–4 MB hedefiyle GIF'e dönüştür.
- docs/media/kiragi-demo.gif yoluna ekle ve README'deki tanıtım bölümünü görsel etiketiyle değiştir.
- GIF'in güncel Windows uygulamasından kaydedildiğini PR açıklamasında belirt.

## Yayın öncesi kontrol

- [ ] Kardan Adam Atölyesi gerçek uygulamada çalışıyor.
- [ ] Pencere yakalama/masaüstü etkileşimi bozulmamış.
- [ ] Kayıtta kişisel bilgi yok.
- [ ] GIF boyutu ve hareket akıcılığı kontrol edildi.
- [ ] Lisans ve Required Notice dağıtım paketinde korunuyor.
