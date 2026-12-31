#!/usr/bin/env python3
"""Smoke checks for Kırağı's product landing page."""
from html.parser import HTMLParser
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"
PAGE = SITE / "index.html"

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
lower = html.casefold()
parser = PageParser()
parser.feed(html)
parser.close()

if parser.lang != "tr":
    fail("landing page must declare lang=tr")
if "kırağı" not in "".join(parser.title_text).casefold():
    fail("page title must contain Kırağı")
if 'name="viewport"' not in html:
    fail("responsive viewport metadata is missing")
if "prefers-reduced-motion" not in html:
    fail("reduced-motion accessibility rule is missing")
for phrase in (
    "kaynak kodu açık",
    "bağımsız",
    "sürümleri",
    "ahmet eymen bakraç",
    "polyform noncommercial 1.0.0",
    "https://github.com/mbezruchko/snowhush",
):
    if phrase not in lower:
        fail(f"missing product identity or attribution: {phrase}")
for section_id in ('deneyim', 'mevsimler', 'indir', 'proje'):
    if section_id not in parser.ids:
        fail(f'missing primary page section: {section_id}')
if 'src="/assets/kiragi-logo.svg"' not in html:
    fail('large Kırağı brand artwork must be used in the hero')
if 'alt="Kırağı' not in html:
    fail('hero brand artwork needs descriptive alternative text')
if '<canvas' in lower or 'requestanimationframe' in lower or 'tarayıcı-demo' in lower:
    fail('fake browser preview must be removed from the product site')
if 'gerçek masaüstü katmanında' not in lower:
    fail('page must clearly describe the desktop product')
if 'plan' not in lower or 'kaynakta mevcut' not in lower:
    fail('implemented features and roadmap must be distinguished')
for phrase in ('varsayılan hoparlör/kulaklık çıkışının anlık ses seviyesi', 'ses kaydı veya saklama yoktur', 'canlı hava durumu', 'odak ve mola araçları', 'akıllı uygulama profilleri'):
    if phrase not in lower:
        fail(f'missing Windows feature disclosure: {phrase}')
for misleading in ('~%6 cpu', '~65 mb', 'kiragi-windows-x64-kurulum.exe'):
    if misleading in lower:
        fail(f'unverified performance or direct-download claim found: {misleading}')
for forbidden in ("Trakya", "Edirne", "Meriç", "Selimiye", "Indiana"):
    if forbidden.casefold() in lower:
        fail(f"regional or reference-project branding must not appear: {forbidden}")
if "/privacy.html" not in html or not (SITE / "privacy.html").is_file():
    fail("privacy page link or document is missing")

for href in parser.hrefs:
    if href.startswith(("/", "./")):
        target = SITE / href.lstrip("/")
        if not target.exists():
            fail(f"broken local link: {href}")

print("Kırağı product-site smoke checks: PASS")
