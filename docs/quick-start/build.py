#!/usr/bin/env python3
"""Make the printable volunteer quick start PDF.

    python3 -m pip install weasyprint qrcode
    python3 docs/quick-start/build.py

Reads quick-start.html beside this file and writes
RemnantScreens-Quick-Start.pdf next to it. Each {{qr:Page#anchor|label}} in
the HTML becomes a QR code for that section of the GitHub wiki, after a check
that the anchor is a heading of the guide the wiki page is copied from (the
wiki uses GitHub's heading ids). Pictures come from docs/images/volunteer-guide/.
The PDF must stay at 4 pages or fewer: it is printed and kept by the computer.
"""

import io
import re
import sys
from pathlib import Path

import qrcode
import qrcode.image.svg
from weasyprint import HTML

HERE = Path(__file__).resolve().parent
DOCS = HERE.parent
WIKI = "https://github.com/offgridvt/RemnantScreens/wiki/"

# wiki page -> the guide in docs/ it is copied from (see .github/scripts/wiki_pages.py)
PAGES = {
    "Volunteer-Guide": "VOLUNTEER-GUIDE.md",
    "Install-and-Setup": "INSTALL-AND-SETUP.md",
    "Keyboard-Shortcuts": "SHORTCUTS.md",
}
MAX_PAGES = 4


def heading_ids(md: str) -> set:
    """Heading ids the way GitHub makes them."""
    seen, ids, in_code = {}, set(), False
    for line in md.splitlines():
        if line.startswith("```"):
            in_code = not in_code
        m = None if in_code else re.match(r"^#{1,6}\s+(.*?)\s*#*\s*$", line)
        if not m:
            continue
        text = re.sub(r"[*_`]", "", m.group(1))
        slug = re.sub(r"[^\w\- ]", "", text.lower()).replace(" ", "-")
        n = seen.get(slug, 0)
        seen[slug] = n + 1
        ids.add(slug if n == 0 else f"{slug}-{n}")
    return ids


def qr_svg(url: str) -> str:
    img = qrcode.make(url, image_factory=qrcode.image.svg.SvgPathImage,
                      error_correction=qrcode.constants.ERROR_CORRECT_M, border=1)
    buf = io.BytesIO()
    img.save(buf)
    svg = buf.getvalue().decode()
    return svg[svg.index("<svg"):]


def main() -> None:
    html = (HERE / "quick-start.html").read_text(encoding="utf-8")

    def fill(m: re.Match) -> str:
        target, label = m.group(1), m.group(2)
        page, _, anchor = target.partition("#")
        if page not in PAGES:
            sys.exit(f"{page} is not a wiki page made from docs/")
        md = (DOCS / PAGES[page]).read_text(encoding="utf-8")
        if anchor and anchor not in heading_ids(md):
            sys.exit(f"No heading #{anchor} in docs/{PAGES[page]}")
        return (f'<figure class="qr">{qr_svg(WIKI + target)}'
                f"<figcaption>{label}</figcaption></figure>")

    html = re.sub(r"\{\{qr:([^|}]+)\|([^}]+)\}\}", fill, html)
    doc = HTML(string=html, base_url=str(DOCS)).render()
    if len(doc.pages) > MAX_PAGES:
        sys.exit(f"The quick start is {len(doc.pages)} pages; it must fit on {MAX_PAGES}.")
    out = HERE / "RemnantScreens-Quick-Start.pdf"
    doc.write_pdf(out)
    print(f"{len(doc.pages)} pages -> {out}")


if __name__ == "__main__":
    main()
