#!/usr/bin/env python3
"""Make the GitHub wiki's pages from the guides in docs/ and the README.

The docs folder and the README are the source; the wiki is a copy, rewritten
so that links between the guides lead to wiki pages and other links lead to
the repository. The Features page is the README's features part: from its
top down to the FEATURES_END line. Run by .github/workflows/wiki.yml on every
change to main:

    python3 .github/scripts/wiki_pages.py <repo root> <wiki folder> <owner/repo>

Only the pages named here are written, so pages added to the wiki by hand
are left alone.
"""

import posixpath
import re
import sys
from pathlib import Path

# docs file -> (wiki page, title in the sidebar and on Home, what it is for)
GUIDES = {
    "INSTALL-AND-SETUP.md": (
        "Install-and-Setup",
        "Installing and setting up",
        "From the download to a computer ready for its first service.",
    ),
    "VOLUNTEER-GUIDE.md": (
        "Volunteer-Guide",
        "Volunteer guide",
        "Step-by-step procedures for preparing and running a service each week.",
    ),
    "SHORTCUTS.md": (
        "Keyboard-Shortcuts",
        "Keyboard shortcuts",
        "The keys and clicker buttons that move the slides.",
    ),
}

# The Features page: the README down to this line.
FEATURES = ("Features", "Features", "What RemnantScreens does, with pictures.")
FEATURES_END = "<!-- The wiki's Features page is the README down to this line. -->"

# Other guides linked from Home and the sidebar: (title, path in the repository,
# what it is for). They link to the raw file, so one click downloads it.
FILES = [
    (
        "Volunteer quick start",
        "docs/quick-start/RemnantScreens-Volunteer-Quick-Start.pdf",
        "Four pages to print and keep beside the studio computer (PDF).",
    ),
]

LINK = re.compile(r"(!?\[[^\]]*\])\(([^)\s]+)\)")


def rewrite(text: str, source: str, repo: str) -> str:
    """Point links at wiki pages or at the repository on GitHub."""

    def fix(m: re.Match) -> str:
        label, target = m.group(1), m.group(2)
        if re.match(r"^[a-z]+:", target) or target.startswith("#"):
            return m.group(0)
        path, _, anchor = target.partition("#")
        anchor = f"#{anchor}" if anchor else ""
        resolved = posixpath.normpath(posixpath.join(posixpath.dirname(source), path))
        name = posixpath.basename(resolved)
        if resolved.startswith("docs/") and name in GUIDES:
            return f"{label}({GUIDES[name][0]}{anchor})"
        # Pictures and PDFs link to the raw file, so a PDF downloads in one click.
        kind = "raw" if label.startswith("!") or name.lower().endswith(".pdf") else "blob"
        return f"{label}(https://github.com/{repo}/{kind}/main/{resolved}{anchor})"

    return LINK.sub(fix, text)


def page(text: str, source: str, repo: str) -> str:
    lines = text.splitlines()
    # The wiki shows the page's name as its title, so the file's own first
    # heading would show twice.
    if lines and lines[0].startswith("# "):
        lines = lines[1:]
        while lines and not lines[0].strip():
            lines = lines[1:]
    note = (
        f"*This page is copied from [{source}](https://github.com/{repo}/blob/main/{source}) "
        "each time it changes. To change it, change that file.*"
    )
    return rewrite("\n".join(lines), source, repo).rstrip() + "\n\n---\n\n" + note + "\n"


def features(readme: str, repo: str) -> str:
    """The README's features part, as the wiki's Features page."""
    if FEATURES_END not in readme:
        sys.exit(f"README.md has no line {FEATURES_END!r} to end the Features page")
    return page(readme.split(FEATURES_END)[0], "README.md", repo)


def home(repo: str) -> str:
    wiki, title, what = FEATURES
    items = "\n".join(
        [f"- **[{title}]({wiki})**: {what}"]
        + [f"- **[{title}]({wiki})**: {what}" for wiki, title, what in GUIDES.values()]
        + [
            f"- **[{title}](https://github.com/{repo}/raw/main/{path})**: {what}"
            for title, path, what in FILES
        ]
    )
    return f"""Free, open-source presentation software for church services, for a Mac or a Windows PC with two screens.

**[Download the newest version](https://github.com/{repo}/releases/latest)**. No GitHub account is needed.

## Guides

{items}

## Help

- [Ask a question](https://github.com/{repo}/discussions/categories/q-a)
- [Report a problem or suggest an idea](https://github.com/{repo}/issues)
- [What changed in each version](https://github.com/{repo}/blob/main/CHANGELOG.md)
- [The code and the rest of the documentation](https://github.com/{repo})

*These pages are copied from the `docs` folder and the README of the repository each time they change.*
"""


def sidebar(repo: str) -> str:
    items = "\n".join(
        [f"- [{FEATURES[1]}]({FEATURES[0]})"]
        + [f"- [{title}]({wiki})" for wiki, title, _ in GUIDES.values()]
        + [f"- [{title}](https://github.com/{repo}/raw/main/{path})" for title, path, _ in FILES]
    )
    return f"""**[Home](Home)**

{items}

[Download](https://github.com/{repo}/releases/latest)
"""


def main() -> None:
    root, wiki, repo = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
    for name, (wiki_name, _, _) in GUIDES.items():
        source = f"docs/{name}"
        text = (root / source).read_text(encoding="utf-8")
        (wiki / f"{wiki_name}.md").write_text(page(text, source, repo), encoding="utf-8")
    readme = (root / "README.md").read_text(encoding="utf-8")
    (wiki / f"{FEATURES[0]}.md").write_text(features(readme, repo), encoding="utf-8")
    (wiki / "Home.md").write_text(home(repo), encoding="utf-8")
    (wiki / "_Sidebar.md").write_text(sidebar(repo), encoding="utf-8")


if __name__ == "__main__":
    main()
