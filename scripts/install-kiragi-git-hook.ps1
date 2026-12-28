param(
    [Parameter(Mandatory = $true)]
    [string]$RepositoryPath
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $RepositoryPath).Path
$hooks = (& git -C $root rev-parse --path-format=absolute --git-path hooks).Trim()
if (-not $hooks -or -not (Test-Path -LiteralPath $hooks)) { throw 'Git hooks klasörü bulunamadı.' }
$hook = Join-Path $hooks 'post-commit'
if (Test-Path -LiteralPath $hook) { throw "Mevcut post-commit hook bulundu; üzerine yazılmadı: $hook" }
$body = @'
#!/bin/sh
if [ -n "$LOCALAPPDATA" ]; then
  root="$(cygpath -u "$LOCALAPPDATA")/Kiragi"
else
  root="$HOME/.local/share/kiragi"
fi
mkdir -p "$root"
date +%s >> "$root/git-contributions.log"
'@
[System.IO.File]::WriteAllText($hook, $body, [System.Text.UTF8Encoding]::new($false))
$hookForBash = $hook -replace '\\', '/'
& bash -lc "chmod +x '$hookForBash'"
Write-Host "Kırağı yerel Git katkı hook'u kuruldu: $hook"
Write-Host 'Yalnızca commit zaman damgası yazılır; depo adı, commit mesajı veya dosya içeriği okunmaz.'
