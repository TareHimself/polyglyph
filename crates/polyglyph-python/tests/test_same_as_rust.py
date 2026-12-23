import subprocess
from pathlib import Path

import numpy as np
import polyglyph as pg
import pytest
from pages import ROOT, reference_page, views


@pytest.fixture(scope="module")
def rust(tmp_path_factory: pytest.TempPathFactory) -> Path:
    folder = tmp_path_factory.mktemp("rust")
    command = ["cargo", "run", "--locked", "-p", "polyglyph-python", "--example", "reference"]
    subprocess.run([*command, "--", str(folder)], cwd=ROOT, check=True)
    return folder


def described(layouts: list[pg.Layout]) -> list[list[str]]:
    lines = []
    for layout in layouts:
        lines.append([str(np.float32(layout.size)), layout.size_hit])
        for line in layout.lines:
            lines.append(line.text.split())
            for glyph in line.glyphs:
                lines.append([str(glyph.id), str(np.float32(glyph.x)), str(np.float32(glyph.y))])
    return lines


def as_numbers(lines: list[list[str]]) -> list[list[float | str]]:
    def value(word: str) -> float | str:
        try:
            return float(word)
        except ValueError:
            return word.lower()

    return [[value(word) for word in line] for line in lines]


def test_fit_gives_the_layouts_of_rust(rust: Path) -> None:
    layouts = [pg.fit(a.region, a.text, a.font, a.options) for a in reference_page()]
    hourglass = reference_page()[-1]
    at_top = pg.FitOptions(min_size=5, max_size=60, vertical="top")
    assert layouts[-1].size < pg.fit(hourglass.region, hourglass.text, hourglass.font, at_top).size
    expected = (rust / "rgb.layouts").read_text(encoding="utf-8").splitlines()
    assert len(expected) > 60
    assert as_numbers(described(layouts)) == as_numbers([line.split() for line in expected])


def test_draw_fills_the_arrays_with_the_pixels_of_rust(rust: Path) -> None:
    for name, channels in [("rgb", 3), ("rgba", 4)]:
        text, mask = views(channels)
        layouts = pg.draw(pg.Canvas(text, mask), reference_page()).check()
        assert len(layouts) == 3
        assert text.any() and mask.any()
        assert text.tobytes() == (rust / f"{name}.text").read_bytes()
        assert mask.tobytes() == (rust / f"{name}.mask").read_bytes()
