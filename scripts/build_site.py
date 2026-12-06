"""Render on-site documentation from canonical repository Markdown."""
from html import escape, unescape
from pathlib import Path
import re
from urllib.parse import urljoin, urlsplit
import markdown

ROOT = Path(__file__).resolve().parent.parent
REPOSITORY = "https://github.com/ducks/humanifest/blob/main/"


def render_document(source, source_path="SPEC.md"):
    base = urljoin(REPOSITORY, source_path)
    renderer = markdown.Markdown(extensions=["fenced_code", "tables", "toc"], extension_configs={"toc": {"toc_depth": "2-3"}})
    body = renderer.convert(source)
    local_links = {urljoin(REPOSITORY, "SPEC.md"): "spec.html", urljoin(REPOSITORY, "docs/GETTING_STARTED.md"): "get-started.html"}
    # Resolve links relative to each source document, not the output website.
    def rewrite(match):
        href = unescape(match.group(1))
        if href.startswith("#") or urlsplit(href).scheme or href.startswith("//"):
            return match.group(0)
        return 'href="' + escape(local_links.get(urljoin(base, href), urljoin(base, href)), quote=True) + '"'
    return re.sub(r'href="([^"]+)"', rewrite, body), renderer.toc


def build():
    template = (ROOT / "scripts/templates/document.html").read_text()
    pages = [
        ("SPEC.md", "spec.html", "Specification", "Read the Humanifest specification: manifest fields, privacy, and interoperability."),
        ("docs/GETTING_STARTED.md", "get-started.html", "Get started", "Install Humanifest, create your first manifest, validate it, and export for your tools."),
    ]
    for source, destination, title, description in pages:
        body, toc = render_document((ROOT / source).read_text(), source)
        values = {"CONTENT": body, "TOC": toc, "TITLE": title, "DESCRIPTION": description,
                  "SOURCE": urljoin(REPOSITORY, source),
                  "SPEC_ACTIVE": 'aria-current="page"' if destination == "spec.html" else "",
                  "START_ACTIVE": 'aria-current="page"' if destination == "get-started.html" else ""}
        rendered = template
        for key, value in values.items():
            rendered = rendered.replace("{{" + key + "}}", value)
        (ROOT / "site" / destination).write_text(rendered)
        print(f"Built site/{destination} from {source}")


if __name__ == "__main__":
    build()
