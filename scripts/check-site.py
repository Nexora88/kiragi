#!/usr/bin/env python3
"""Fast, dependency-free smoke checks for the public Kırağı landing page."""
from html.parser import HTMLParser
from pathlib import Path
import re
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
for season in ("Kış", "İlkbahar", "Yaz", "Sonbahar"):
    if season not in html:
        fail(f"missing season section: {season}")
for element_id in ("next-title", "next-note", "days", "hours", "mins", "secs"):
    if element_id not in parser.ids:
        fail(f"missing seasonal countdown element: {element_id}")
if "twitter.com/intent/tweet" not in html:
    fail("X share link is missing")
if 'name="viewport"' not in html:
    fail("responsive viewport metadata is missing")
if "prefers-reduced-motion" not in html:
    fail("reduced-motion accessibility rule is missing")

for phrase in ("Mikrofon girişinin anlık seviyesi", "müzik dosyalarını doğrudan analiz etmez", "Canlı hava durumu", "Odak ve mola araçları", "Akıllı uygulama profilleri", "Yol haritası"):
    if phrase not in html:
        fail(f"missing or misleading feature disclosure: {phrase}")
if "privacy.html" not in html or not (SITE / "privacy.html").is_file():
    fail("privacy page link or document is missing")
privacy = (SITE / "privacy.html").read_text(encoding="utf-8")
for phrase in ("Open-Meteo", "Ses örnekleri yakalanmaz", "müzik uygulamalarını analiz etmez"):
    if phrase not in privacy:
        fail(f"privacy disclosure is missing: {phrase}")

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

print("Kırağı site smoke checks: PASS")
