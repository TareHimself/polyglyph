import subprocess
from pathlib import Path

import numpy as np
import polyglyph as pg
import pytest
from pages import FROM_THE_RIGHT, MIXED, ROOT, reference_page, views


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
                position = [str(np.float32(glyph.x)), str(np.float32(glyph.y))]
                lines.append([str(glyph.font), str(glyph.id), *position, str(glyph.turned)])
    return lines


def as_numbers(lines: list[list[str]]) -> list[list[float | str]]:
    def value(word: str) -> float | str:
        try:
            return float(word)
        except ValueError:
            return word.lower()

    return [[value(word) for word in line] for line in lines]


def in_rust(folder: Path) -> list[list[float | str]]:
    lines = (folder / "rgb.layouts").read_text(encoding="utf-8").splitlines()
    return as_numbers([line.split() for line in lines])


def test_fit_gives_the_layouts_of_rust(rust: Path) -> None:
    layouts = [pg.fit(a.region, a.text, a.font, a.options) for a in reference_page()]
    hourglass = reference_page()[2]
    at_top = pg.FitOptions(min_size=5, max_size=60, vertical="top")
    assert any(glyph.turned for line in layouts[3].lines for glyph in line.glyphs)
    assert layouts[2].size < pg.fit(hourglass.region, hourglass.text, hourglass.font, at_top).size
    expected = in_rust(rust)
    assert len(expected) > 60
    assert as_numbers(described(layouts)) == expected


def test_draw_fills_the_arrays_with_the_pixels_of_rust(rust: Path) -> None:
    for name, channels in [("rgb", 3), ("rgba", 4)]:
        text, mask = views(channels)
        layouts = pg.draw(pg.Canvas(text, mask), reference_page()).check()
        assert len(layouts) == len(reference_page())
        assert text.any() and mask.any()
        assert text.tobytes() == (rust / f"{name}.text").read_bytes()
        assert mask.tobytes() == (rust / f"{name}.mask").read_bytes()


def test_one_pack_draws_many_languages_in_rust_and_python(rust: Path) -> None:
    mixed = reference_page()[-1]
    text, mask = views()
    [layout] = pg.draw(pg.Canvas(text, mask), [mixed]).check()
    assert " ".join(line.text for line in layout.lines) == MIXED
    glyphs = [glyph for line in layout.lines for glyph in line.glyphs]
    main, korean, vietnamese = 0, 1, 2
    words = [main] * 5 + [vietnamese] * 4 + [vietnamese] * 6 + [korean] * 2 + [korean]
    assert [glyph.font for glyph in glyphs] == words
    assert all(glyph.id != 0 for glyph in glyphs)
    assert mask.any()

    expected = in_rust(rust)
    drawn = as_numbers(described([layout]))
    assert expected[-len(drawn) :] == drawn


def test_right_to_left_text_is_the_same_in_rust_and_python(rust: Path) -> None:
    area = reference_page()[-2]
    text, mask = views()
    [layout] = pg.draw(pg.Canvas(text, mask), [area]).check()
    assert " ".join(line.text for line in layout.lines) == FROM_THE_RIGHT
    assert {glyph.font for line in layout.lines for glyph in line.glyphs} == {0, 1}
    for line in layout.lines:
        first_word = line.text.split()[0]
        alone = pg.fit(area.region, first_word, area.font, area.options)
        word = [glyph.id for glyph in alone.lines[0].glyphs]
        assert [glyph.id for glyph in line.glyphs][-len(word) :] == word
    assert mask.any()

    expected = in_rust(rust)
    drawn = as_numbers(described([layout]))
    start = expected.index(drawn[0])
    assert expected[start : start + len(drawn)] == drawn
