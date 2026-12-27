from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")

app = read("windows/src/app.rs")
install = read("windows/src/install.rs")
build = read("windows/build.rs")
manifest = read("windows/store/AppxManifest.xml")
readme = read("README.md")

checks = {
    "Windows tray tooltip uses Kırağı": '"Kırağı".encode_utf16()' in app,
    "Windows notifications use Kırağı": 'format!("Kırağı — {title}")' in app,
    "Windows uninstall display name uses Kırağı": 'w!("DisplayName"), "Kırağı"' in install,
    "Legacy installation directory is preserved": '.join("Snowhush")' in install,
    "Legacy executable name is preserved": 'folder.join("Snowhush.exe")' in install,
    "Legacy registry uninstall key is preserved": r'Uninstall\\Snowhush' in install,
    "New Start menu shortcut is Kırağı": 'programs.join("Kırağı.lnk")' in install,
    "Windows executable embeds the existing icon resource path": 'assets/Snowhush.ico' in build,
    "Windows file metadata identifies Kırağı": '("ProductName", "Kırağı")' in build,
    "MSIX visible name is Kırağı": '<DisplayName>Kırağı</DisplayName>' in manifest,
    "README documents the fork license": 'PolyForm Noncommercial License 1.0.0' in readme,
}

failed = [name for name, passed in checks.items() if not passed]
for name, passed in checks.items():
    print(f"{'PASS' if passed else 'FAIL'}: {name}")
if failed:
    raise SystemExit(f"{len(failed)} branding/compatibility check(s) failed")
