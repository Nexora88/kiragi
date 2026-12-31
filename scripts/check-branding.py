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
metrics = read("windows/src/metrics.rs")
store_pack = read("windows/store/pack.ps1")
setup = read("windows/src/bin/setup.rs")
snow = read("windows/src/snow.rs")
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
    "Windows executable embeds the Kırağı icon asset": 'const ICON: &str = "assets/icon-256.png";' in build,
    "Windows file metadata identifies Kırağı": '("ProductName", "Kırağı")' in build and '("CompanyName", "Ahmet Eymen Bakraç")' in build and '("InternalName", "Kiragi")' in build,
    "Windows executable manifest uses Kırağı identity": 'name="Nexora88.Kiragi"' in build,
    "MSIX visible name is Kırağı": '<DisplayName>Kırağı</DisplayName>' in manifest,
    "Turkish locale has every English key": set(keys(en)) == set(keys(tr)),
    "Turkish welcome title is localized": '"welcome.title" = "MASAÜSTÜNÜZDE KAR YAĞIYOR."' in tr,
    "Welcome screen reads its localized title": 'title: tr("welcome.title")' in read("windows/src/welcome.rs"),
    "Linux tray title uses Kırağı": '"Kırağı".into()' in linux_tray and 'title: "Kırağı".into()' in linux_tray,
    "Linux desktop entry uses Kırağı": "Name=Kırağı" in linux_desktop,
    "Linux autostart entry uses Kırağı": "Name=Kırağı" in linux_prefs,
    "macOS status icon accessibility name uses Kırağı": 'accessibilityDescription: "Kırağı"' in mac_app,
    "Windows offers saved effect profiles": all(key in app for key in ["profile.eco", "profile.balanced", "profile.lively", "profile.intense"]),
    "Performance report is accessible from the tray menu": "ID_PERF_LOG" in app and "performance.report" in app and "notepad.exe" in app,
    "Performance report label exists in both supported product locales": "performance.report" in en and "performance.report" in tr,
    "Windows offers named wind presets": all(key in app for key in ["wind.calm", "wind.breeze", "wind.poyraz"]),
    "Low-resource profile disables always-on max performance": "settings.max_performance = false;" in app,
    "Profile selections persist to existing settings storage": "settings.save();" in app and "write(w!(\"intensity\"), self.intensity);" in read("windows/src/prefs.rs"),
    "Process CPU and memory telemetry is sampled": "GetProcessTimes" in metrics and "GetProcessMemoryInfo" in metrics and "performance.sample()" in snow,
    "Telemetry is not sampled in the render frame loop": "performance_at = now + clock.frequency * 60;" in snow,
    "README uses the Kırağı logo asset": 'src="branding/kiragi-logo.svg"' in readme,
    "Windows welcome and installer cards share the Kırağı snowflake icon": 'include_bytes!("../assets/icon-256.png")' in read("windows/src/card.rs") and (ROOT / "windows/assets/icon-256.png").is_file(),
    "Windows executable, welcome card and MSIX use the same Kırağı artwork": (ROOT / "windows/assets/icon-256.png").is_file() and 'icon-256.png' in store_pack and "Snowhush.ico" not in store_pack,
    "README and website share the exact Kırağı vector icon": (ROOT / "branding/kiragi-icon.svg").read_bytes() == (ROOT / "site/favicon.svg").read_bytes() == (ROOT / "site/assets/kiragi-icon.svg").read_bytes(),
    "macOS application bundle has the Kırağı ICNS icon": (ROOT / "Resources/AppIcon.icns").is_file(),
    "Website uses Kırağı favicon and touch icon variants": (ROOT / "site/favicon.svg").is_file() and (ROOT / "site/assets/apple-touch-icon.png").is_file() and (ROOT / "site/assets/icon-64.png").is_file(),
    "Windows support entry opens the Kırağı repository": 'const PROJECT_PAGE: &str = "https://github.com/Nexora88/kis-ruhu";' in app,
    "Linux support entry opens the Kırağı repository": 'const PROJECT_PAGE: &str = "https://github.com/Nexora88/kis-ruhu";' in linux_tray,
    "macOS support entry opens the Kırağı repository": 'https://github.com/Nexora88/kis-ruhu' in mac_app,
    "README documents the New Year countdown": "son 10 saniyede geri sayım" in readme,
    "README documents the fork license": 'PolyForm Noncommercial License 1.0.0' in readme,
    "README describes the source as openly published": "Kaynak kodu açık" in readme,
    "Tray menu identifies the Kırağı control center": 'Entry::Header(tr("control.center").to_string())' in app and '"control.center" = "Kırağı Kontrol Merkezi"' in tr,
    "Acrylic panel groups the most-used controls first": 'Entry::Header(tr("quick.controls").to_string())' in app and 'entries.insert(3, Entry::Submenu { label: tr("mode")' in app,
    "Quick controls are translated in every supported language": "quick.controls" in keys(en) and "quick.controls" in keys(tr),
    "Tray menu credits the developer": 'Entry::Header(tr("developer").to_string())' in app and '"developer" = "Geliştiren: Ahmet Eymen Bakraç"' in tr,
    "Installed-app publisher identifies the developer": 'w!("Publisher"), "Ahmet Eymen Bakraç"' in install,
    "Installer launches Kırağı immediately after installation": "install::launch(&exe);" in setup,
}

failed = [name for name, passed in checks.items() if not passed]
for name, passed in checks.items():
    print(f"{'PASS' if passed else 'FAIL'}: {name}")
if failed:
    raise SystemExit(f"{len(failed)} branding/compatibility check(s) failed")
