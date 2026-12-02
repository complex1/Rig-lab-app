#!/usr/bin/env python3
"""Package and validate the checked-in HTML sites for GitHub Pages."""

from html.parser import HTMLParser
from pathlib import Path
import shutil
from urllib.parse import unquote, urljoin, urlparse


ROOT = Path(__file__).resolve().parents[1]
DESTINATION = ROOT / "output/github-pages"


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.base = path.as_uri()
        self.ids = set()
        self.links = []
        self.feed(path.read_text(encoding="utf-8"))

    def handle_starttag(self, tag, attributes):
        attributes = dict(attributes)
        if tag == "base" and attributes.get("href"):
            self.base = urljoin(self.base, attributes["href"])
        if attributes.get("id"):
            self.ids.add(attributes["id"])
        if tag != "base":
            for key in ("href", "src"):
                if attributes.get(key):
                    self.links.append(attributes[key])


def main():
    for source in ("academy-website/dist", "website/dist"):
        if not (ROOT / source / "index.html").is_file():
            raise SystemExit(f"Missing {source}/index.html; build the site first.")

    if DESTINATION.exists():
        shutil.rmtree(DESTINATION)
    ignore = shutil.ignore_patterns(".DS_Store", ".git", "__pycache__")
    shutil.copytree(ROOT / "academy-website/dist", DESTINATION, ignore=ignore)
    shutil.copytree(ROOT / "website/dist", DESTINATION / "legacy", ignore=ignore)
    (DESTINATION / ".nojekyll").touch()

    pages = {path.resolve(): Page(path.resolve()) for path in DESTINATION.rglob("*.html")}
    errors = []
    references = 0
    for path, page in pages.items():
        for link in page.links:
            url = urlparse(urljoin(page.base, link))
            if url.scheme != "file":
                continue
            references += 1
            target = Path(unquote(url.path)).resolve()
            if not target.is_relative_to(DESTINATION):
                errors.append(f"{path.relative_to(DESTINATION)}: link escapes site: {link}")
                continue
            if target.is_dir():
                target /= "index.html"
            if not target.is_file():
                errors.append(f"{path.relative_to(DESTINATION)}: missing resource: {link}")
            elif url.fragment and target in pages and unquote(url.fragment) not in pages[target].ids:
                errors.append(f"{path.relative_to(DESTINATION)}: missing fragment: {link}")

    if errors:
        raise SystemExit("\n".join(errors))
    print(f"Prepared {len(pages)} HTML pages; validated {references} local references.")
    print(f"Pages artifact: {DESTINATION.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
