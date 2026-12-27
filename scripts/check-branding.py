from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

def read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")

app = read("windows/src/app.rs")
install = read("windows/src/install.rs")
build = read("windows/build.rs")
manifest = read("windows/store/AppxManifest.xml")
readme = read("README.md")
linux_tray = read("linux/src/tray.rs")
linux_desktop = read("linux/packaging/snowhush.desktop")
linux_prefs = read("linux/src/prefs.rs")
mac_app = read("Sources/Snowhush/AppDelegate.swift")
en = read("locales/en.strings")
tr = read("locales/tr.strings")
import re

def keys(source):
    return re.findall(r'^\s*"([^"]+)"\s*=', source, re.MULTILINE)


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
    "Turkish locale has every English key": set(keys(en)) == set(keys(tr)),
    "Turkish welcome title is localized": '"welcome.title" = "MASAÜSTÜNÜZDE KAR YAĞIYOR."' in tr,
    "Welcome screen reads its localized title": 'title: tr("welcome.title")' in read("windows/src/welcome.rs"),
    "Linux tray title uses Kırağı": '"Kırağı".into()' in linux_tray and 'title: "Kırağı".into()' in linux_tray,
    "Linux desktop entry uses Kırağı": "Name=Kırağı" in linux_desktop,
    "Linux autostart entry uses Kırağı": "Name=Kırağı" in linux_prefs,
    "macOS status icon accessibility name uses Kırağı": 'accessibilityDescription: "Kırağı"' in mac_app,
    "README documents the fork license": 'PolyForm Noncommercial License 1.0.0' in readme,
}

failed = [name for name, passed in checks.items() if not passed]
for name, passed in checks.items():
    print(f"{'PASS' if passed else 'FAIL'}: {name}")
if failed:
    raise SystemExit(f"{len(failed)} branding/compatibility check(s) failed")
