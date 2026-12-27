# Windows kurulum ve yükseltme doğrulama planı

Bu kontrol listesi Windows bilgisayarda uygulama ve kurulum paketi doğrulaması için hazırlanmıştır. Test edilmeden tamamlandı olarak işaretlenmemelidir.

## Test ortamı

- [ ] Windows 10 sürüm/build numarası kaydedildi.
- [ ] Windows 11 sürüm/build numarası kaydedildi.
- [ ] Kullanıcı hesabı standart kullanıcı olarak denendi.
- [ ] Mevcut Snowhush sürümü ve kurulum yolu kaydedildi.
- [ ] Önceki ayarların yedeklenebilir olduğu doğrulandı.

## Temiz kurulum

- [ ] Kırağı uygulama ikilisi açılıyor.
- [ ] Pencere/masaüstü katmanı doğru görünüyor.
- [ ] Sistem tepsisi simgesi ve Kırağı adı doğru.
- [ ] Türkçe menüler, ayarlar ve bildirimler doğru.
- [ ] Başlat menüsü Kırağı kısayolu açılıyor.
- [ ] Kurulum kaldırma listesinde Kırağı adı görünüyor.
- [ ] Kaldırma işlemi beklenen dosyaları temizliyor.

## Snowhush'tan yükseltme

- [ ] Eski Snowhush kurulumunun üzerine Kırağı kuruldu.
- [ ] Eski kurulum klasörü ve teknik EXE adı korundu.
- [ ] Mevcut kullanıcı ayarları korunuyor.
- [ ] Eski Snowhush Başlat menüsü kısayolu yinelenmiyor.
- [ ] Yeni Kırağı kısayolu doğru hedefe gidiyor.
- [ ] Çalışan eski süreç güvenli kapatılıp yükseltme sonrası yeniden başlatılabiliyor.
- [ ] Kaldırma kaydı ve sürüm bilgisi tutarlı.
- [ ] `snowhush://` protokol bağlantıları çalışmaya devam ediyor.

## Paketler

- [ ] Windows EXE release derlemesi başarılı.
- [ ] Snowhush-Setup.exe derlemesi başarılı.
- [ ] MSIX paketi Windows SDK makeappx ile üretildi.
- [ ] MSIX manifest kimliği ve imza gereksinimleri kontrol edildi.
- [ ] EXE, kurulum ve MSIX simgeleri Kırağı kimliğini gösteriyor.

## Sonuç

Test tarihi, Windows build'i, commit SHA'sı, kullanılan paket ve her başarısız adımın logu PR'a eklenmelidir. Yerel Windows testi yapılmadıysa bu plan açık kalır; CI başarısı yükseltme testinin yerine geçmez.
