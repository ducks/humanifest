"""Site documentation checks: links must stay useful after rendering Markdown."""
from html.parser import HTMLParser
from pathlib import Path
import unittest
from build_site import render_document

ROOT = Path(__file__).resolve().parent.parent

class Anchors(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = []
        self.targets = []
    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if "id" in attrs:
            self.ids.append(attrs["id"])
        if tag == "a" and attrs.get("href", "").startswith("#"):
            self.targets.append(attrs["href"][1:])

class SiteTests(unittest.TestCase):
    def test_document_links_resolve_from_the_source_directory(self):
        body, _ = render_document("[Spec](../SPEC.md) [Migration](MIGRATION.md#selection-order) [External](https://example.com/?a=1&b=2)", "docs/GETTING_STARTED.md")
        self.assertIn('href="spec.html"', body)
        self.assertIn('href="https://github.com/ducks/humanifest/blob/main/docs/MIGRATION.md#selection-order"', body)
        self.assertIn('href="https://example.com/?a=1&amp;b=2"', body)
        self.assertNotIn("&amp;amp;", body)

    def test_both_documents_have_unique_working_toc_anchors(self):
        for source in ["SPEC.md", "docs/GETTING_STARTED.md"]:
            body, toc = render_document((ROOT / source).read_text(), source)
            parser = Anchors()
            parser.feed(body + toc)
            self.assertGreater(len(parser.targets), 5)
            self.assertEqual(len(parser.ids), len(set(parser.ids)))
            self.assertTrue(all(target in parser.ids for target in parser.targets))

    def test_examples_are_rendered_as_code_not_markup(self):
        body, _ = render_document('## Example\n\n```toml\nname = "<Alex>"\n```')
        self.assertIn('class="language-toml"', body)
        self.assertIn('&lt;Alex&gt;', body)
        self.assertNotIn('<Alex>', body)

if __name__ == "__main__":
    unittest.main()
