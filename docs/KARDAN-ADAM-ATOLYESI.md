# Kırağı — Kardan Adam Atölyesi

**Durum: Tasarım ve teknik plan.** Bu belge özelliğin nasıl geliştirileceğini tanımlar; özellik henüz uygulamaya eklenmiş değildir.

## Amaç

Kullanıcı yalnızca mevcut karakterlerin dolaşmasını izlemekle kalmasın; masaüstündeki kar alanında kendi kardan adamını oluşturabilsin. Görsel dil Kırağı'nın kurumsal, gerçekçi masaüstü atmosferine uymalı; çizgi film arayüzüne dönüşmemelidir.

## Kullanıcı akışı

1. Tepsi menüsünden **Kardan Adam Atölyesi** açılır.
2. Kullanıcı masaüstünde uygun bir kar zemini seçer; uygun olmayan yüzeylerde yerleştirme iptal edilir.
3. Üç gövde parçası küçük/orta/büyük ölçülerde ayarlanır. Önizleme yarı saydam gösterilir.
4. Şapka, atkı ve iki sade renk seçeneği gibi sınırlı aksesuarlar eklenebilir.
5. Onaylandığında kardan adam seçilen zeminde görünür. Kullanıcı onu taşıyabilir, düzenleyebilir veya kaldırabilir.
6. Kardan adamlar ilgili duvar kâğıdıyla ilişkilendirilerek yeniden başlatmada korunur. Duvar kâğıdı değişirse eski yerleşim otomatik olarak yeni görüntüye taşınmaz; kullanıcı isterse yeniden yerleştirir.

## İlk sürüm kapsamı

- Tek oyunculu, yerel kardan adam oluşturma.
- Üç gövde topu için boyut seçimi.
- Az sayıda, performans maliyeti düşük aksesuar.
- Yerleştir, taşı, düzenle ve kaldır.
- Duvar kâğıdı başına kalıcı yerleşim.
- Derinlik haritası varsa arka plan nesnelerinin arkasında doğru görünme; yoksa desteklenen ekran zemini üzerinde görünme.
- Tasarruf profilinde aksesuar ve gölge ayrıntılarını sınırlama.

## Sonraki sürümler

- Kar yağdıkça kardan adamın üzerinde görsel kar birikmesi.
- Sıcak/yağmur mevsiminde kontrollü erime veya ıslanma görünümü.
- Arkadaşlarla paylaşılan masaüstü kardan adam galerisi (yalnızca açık kullanıcı onayıyla).
- Kardan adamların mevcut kartopu savaşı sistemine katılması.

## Teknik sınırlar

- Parçacık fiziği ve pencere yakalama/izleme kodu değiştirilmez.
- Var olan snowman geometri ve çizim parçaları, platformların mevcut renderer'ları ve Windows snowman görsel kaynakları önce incelenip yeniden kullanılır.
- Yerleşim verisi ayrı, sürümlenebilir bir modelde tutulur; mevcut Settings kayıt alanına büyük veri bloğu eklenmez.
- Yerleştirme yalnızca açık kullanıcı etkileşimiyle gerçekleşir; arka planda otomatik karakter üretimi yapılmaz.
- Her aşamada ekran ölçekleme, çoklu monitör, duvar kâğıdı değişimi ve düşük RAM testi gerekir.

## Kabul ölçütleri

- Fareyle yerleştirme ve taşıma masaüstü pencerelerine tıklamayı engellemez.
- Kardan adam yanlışlıkla görev çubuğuna veya pencere üzerine sabitlenmez.
- Uygulama yeniden başlatıldığında kayıtlı yerleşimler geri gelir.
- Duvar kâğıdı değişiminde eski koordinatlar yanlış sahneye uygulanmaz.
- Tasarruf profilinde ölçülen CPU/RAM artışı kabul edilen bütçeyi aşmaz.
- Var olan kar, yağmur, yaprak, kiraz çiçeği ve kartopu savaşı davranışları regresyona uğramaz.
