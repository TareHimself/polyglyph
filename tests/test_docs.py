import re
import shutil
import subprocess
from pathlib import Path

import numpy as np
import polyglyph as pg
import pytest

from conftest import ROOT

README = ROOT / "README.md"
PAGES = [README, ROOT / "CONTRIBUTING.md", *sorted((ROOT / "docs").glob("*.md"))]
FILE_ADDRESS = re.compile(
    r"^https://(github\.com/TareHimself/polyglyph/blob"
    r"|raw\.githubusercontent\.com/TareHimself/polyglyph)/main/"
)
PICTURES = ["docs/example.png", "docs/shape.png", "docs/columns.png", "docs/right-to-left.png"]
FONTS = ROOT / "crates/polyglyph/tests/fonts"
TOPICS = [
    "Alignment",
    "Hyphenation",
    "Columns",
    "Arabic and Hebrew",
    "Fallback fonts",
    "Drawing",
    "Limits",
]


def read(page: Path) -> str:
    return page.read_text(encoding="utf-8")


def python_examples(page: Path) -> list[str]:
    return re.findall(r"^```python\n(.*?)^```", read(page), re.DOTALL | re.MULTILINE)


def links(page: Path) -> list[str]:
    return re.findall(r"\]\(([^)\s]+)\)", read(page))


def local_links(page: Path) -> list[str]:
    paths = [FILE_ADDRESS.sub("", link) for link in links(page)]
    return [path for path in paths if not path.startswith("https://")]


def headings(page: Path) -> list[str]:
    without_code = re.sub(r"^```.*?^```", "", read(page), flags=re.DOTALL | re.MULTILINE)
    return re.findall(r"^#+ (.+)$", without_code, re.MULTILINE)


def anchors(page: Path) -> list[str]:
    return [heading.lower().replace(" ", "-") for heading in headings(page)]


def load_font(name: str) -> pg.Font:
    return pg.Font.from_bytes((FONTS / name).read_bytes())


def test_the_readme_example_draws_the_text(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    shutil.copyfile(FONTS / "ComicNeue-Regular.ttf", tmp_path / "font.ttf")
    monkeypatch.chdir(tmp_path)
    [example] = python_examples(README)
    names: dict[str, object] = {}
    exec(example, names)
    page = names["page"]
    assert isinstance(page, np.ndarray)
    assert page.dtype == np.uint8
    assert (page[100:200, 100:300] < 50).any()
    assert (page[:50, :100] == 255).all()


def test_the_readme_is_short_and_shows_the_pictures() -> None:
    assert len(read(README).split()) <= 450
    assert [link for link in local_links(README) if link.endswith(".png")] == PICTURES


def test_every_link_leads_to_a_file() -> None:
    for page in PAGES:
        for link in local_links(page):
            file, _, anchor = link.partition("#")
            target = page.parent / file if file else page
            assert target.is_file(), f"{page.name}: {link}"
            assert not anchor or anchor in anchors(target), f"{page.name}: {link}"


def test_the_rust_example_compiles() -> None:
    command = ["cargo", "test", "--doc", "--package", "polyglyph", "--all-features", "--locked"]
    result = subprocess.run(command, cwd=ROOT, capture_output=True, encoding="utf-8")
    assert result.returncode == 0, result.stdout + result.stderr
    assert re.search(r"rust\.md .*compile \.\.\. ok", result.stdout), result.stdout


def test_the_readme_leads_to_every_topic() -> None:
    linked = [ROOT / link for link in local_links(README) if link.endswith(".md")]
    explained = [heading for page in linked for heading in headings(page)]
    assert [topic for topic in TOPICS if topic not in explained] == []


def test_the_python_examples_in_the_docs_run() -> None:
    height, width = 200, 300
    region = pg.Region.from_polygon([(0, 0), (width, 0), (width, height), (0, height)])
    font = load_font("ComicNeue-Regular.ttf")
    colors = pg.Colors(text=(0, 0, 0), outline=(255, 255, 255))
    area = pg.TextArea(region, "HELLO", font, pg.FitOptions(min_size=10, max_size=20), colors)
    for page in sorted((ROOT / "docs").glob("*.md")):
        names: dict[str, object] = {
            "np": np,
            "pg": pg,
            "height": height,
            "width": width,
            "region": region,
            "font": font,
            "comic": font,
            "vietnamese": load_font("NotoSans-Cut.ttf"),
            "korean": load_font("NotoSansKR-Cut.ttf"),
            "first_area": area,
            "second_area": area,
            "page": np.full((height, width, 3), 255, np.uint8),
            "code": "de",
        }
        for example in python_examples(page):
            exec(example, names)
