# Mevsim takvimi, Git katkı yağmuru ve profil dosyaları

## Yerel Git katkı yağmuru
Bu özellik GitHub API'si kullanmaz. Her depoya isteğe bağlı olarak yerel bir post-commit hook kurulur. Hook yalnızca Unix zaman damgasını %LOCALAPPDATA%\Kiragi\git-contributions.log dosyasına yazar. Depo adı, commit mesajı, dosya yolu ve içerik okunmaz.

PowerShell:
powershell -ExecutionPolicy Bypass -File scripts/install-kiragi-git-hook.ps1 -RepositoryPath "C:\src\my-repo"

Kırağı tepsi menüsünde Yerel Git katkı yağmuru açık olduğunda yeni satırlar yeşil parçacık saçılımına dönüştürülür. Mevcut post-commit hook varsa kurulum güvenlik için durur; üzerine yazmaz.

## Profil dosyaları
Profili dışa aktar sürümlü profile.json dosyasını %LOCALAPPDATA%\Kiragi altına yazar ve Explorer'da seçer. Paylaşmak için bu dosyayı kopyalayın. Profili içe aktar aynı konumdaki dosyayı şema ve aralık kontrollerinden geçirir; geçersiz dosya mevcut ayarları değiştirmez.

## Mevsim takvimi
Takvim Windows'un yerel tarihini kullanır. Kış/ilkbahar/yaz/sonbahar mevcut çizim motorundaki efektlere eşlenir. Yaz için şimdilik mevcut Yağmur efekti kullanılır; özel yaz/ateş böceği çizimi bu PR'da yoktur.
