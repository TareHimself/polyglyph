from pathlib import Path

ROOT = Path(__file__).parent.parent
DOCS = [
    "docs/fitting.md",
    "crates/polyglyph-python/polyglyph.pyi",
    "crates/polyglyph/src/shape/breaks.rs",
]


def test_the_docs_name_the_standard_of_the_language_codes() -> None:
    for path in DOCS:
        text = (ROOT / path).read_text(encoding="utf-8")
        assert all(part in text for part in ["ISO 639-1", '"de"', '"de-DE"', '"deu"']), path
