#!/usr/bin/env python3
"""Focused smoke checks for Kırağı's independent product landing page."""
from html.parser import HTMLParser
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"
PAGE = SITE / "index.html"
RELEASE = ROOT / ".github" / "workflows" / "release.yml"

class PageParser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = set()
        self.hrefs = []
        self.lang = None
        self.title_open = False
        self.title_text = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "html":
            self.lang = attrs.get("lang")
        if attrs.get("id"):
            self.ids.add(attrs["id"])
        if tag == "a" and attrs.get("href"):
            self.hrefs.append(attrs["href"])
        if tag == "title":
            self.title_open = True

    def handle_endtag(self, tag):
        if tag == "title":
            self.title_open = False

    def handle_data(self, data):
        if self.title_open:
            self.title_text.append(data)

def fail(message):
    print(f"FAIL: {message}", file=sys.stderr)
    raise SystemExit(1)

if not PAGE.is_file():
    fail("site/index.html is missing")
html = PAGE.read_text(encoding="utf-8")
parser = PageParser()
parser.feed(html)
parser.close()

if parser.lang != "tr":
    fail("landing page must declare lang=tr")
if "Kırağı" not in "".join(parser.title_text):
    fail("page title must contain Kırağı")
if 'name="viewport"' not in html:
    fail("responsive viewport metadata is missing")
if "prefers-reduced-motion" not in html:
    fail("reduced-motion accessibility rule is missing")
for phrase in ("KAYNAK KODU AÇIK", "BAĞIMSIZ", "Kaynak kod", "Sürümleri", "Ahmet Eymen Bakraç", "PolyForm Noncommercial License 1.0.0", "https://github.com/mbezruchko/Snowhush"):
    if phrase.casefold() not in html.casefold():
        fail(f"missing product identity or project access: {phrase}")
for section_id in ("tarayici-demo", "yaklasim", "ozellikler", "indir", "hakkinda"):
    if section_id not in parser.ids:
        fail(f"missing primary page section: {section_id}")
if 'id="kiragi-demo-canvas"' not in html or 'data-mode="snow"' not in html or 'id="demo-intensity"' not in html or 'id="demo-wind"' not in html:
    fail("interactive browser preview controls are incomplete")
if "masaüstü uygulamasının gerçek ekran görüntüsü" not in html.casefold():
    fail("browser preview must be clearly distinguished from real app screenshots")

for forbidden in ("Trakya", "Edirne", "Meriç", "Selimiye", "Indiana"):
    if forbidden.casefold() in html.casefold():
        fail(f"regional or reference-project branding must not appear: {forbidden}")
if "/privacy.html" not in html or not (SITE / "privacy.html").is_file():
    fail("privacy page link or document is missing")

for href in parser.hrefs:
    if href.startswith(("/", "./")):
        target = SITE / href.lstrip("/")
        if not target.exists():
            fail(f"broken local link: {href}")

release = RELEASE.read_text(encoding="utf-8")
for asset in (
    "Kiragi-Windows-x64-Kurulum.exe",
    "Kiragi-Windows-x64.exe",
    "Kiragi-Windows-x64-Portable.zip",
    "Kiragi-Windows-x64.msix",
):
    if asset not in html or asset not in release:
        fail(f"download asset must appear in both website and release workflow: {asset}")
if "sha256sum dist/*" not in release:
    fail("release workflow must publish SHA-256 checksums")

print("Kırağı product-site smoke checks: PASS")
