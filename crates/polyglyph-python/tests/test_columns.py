import re

import polyglyph as pg
import pytest
from pages import BLACK, COLUMNS, JAPANESE, views

TALL = pg.Region.from_polygon([(0, 0), (90, 0), (90, 190), (0, 190)])


def in_columns(align: str | None = None) -> pg.FitOptions:
    return pg.FitOptions(min_size=5, max_size=60, direction="columns", column_align=align)


def test_text_runs_down_the_page_and_from_right_to_left() -> None:
    font = pg.Font.from_bytes(JAPANESE)
    colors, mask = views()
    area = pg.TextArea(TALL, COLUMNS, font, in_columns(), BLACK)
    [layout] = pg.draw(pg.Canvas(colors, mask), [area]).check()
    assert mask[:190, :90].any() and not mask[190:].any() and not mask[:, 90:].any()
    assert len(layout.lines) > 1
    assert "".join(line.text for line in layout.lines) == COLUMNS
    for line in layout.lines:
        down = [glyph.y for glyph in line.glyphs]
        assert down == sorted(down)
    for right, left in zip(layout.lines, layout.lines[1:]):
        assert max(glyph.x for glyph in left.glyphs) < min(glyph.x for glyph in right.glyphs)
    turned = [glyph.turned for line in layout.lines for glyph in line.glyphs]
    assert turned == [letter in "OK" for letter in COLUMNS]


def test_columns_start_at_the_same_height_unless_they_are_separate() -> None:
    font = pg.Font.from_bytes(JAPANESE)
    diamond = pg.Region.from_polygon([(60, 0), (120, 95), (60, 190), (0, 95)])

    def starts(align: str | None) -> set[float]:
        layout = pg.fit(diamond, "彼は今日は天気がいいと言った", font, in_columns(align))
        assert len(layout.lines) > 2
        return {round(line.glyphs[0].y, 2) for line in layout.lines}

    assert starts(None) == starts("same_height")
    assert len(starts(None)) == 1
    assert len(starts("separate")) > 1


def test_wrong_names_are_refused() -> None:
    wrong = {
        "direction has to be": {"direction": "vertical"},
        "column_align has to be": {"direction": "columns", "column_align": "centered"},
        'column_align is only for direction="columns"': {"column_align": "separate"},
        'only for direction="columns"': {"direction": "right_to_left", "column_align": "separate"},
    }
    for message, options in wrong.items():
        with pytest.raises(ValueError, match=re.escape(message)):
            pg.FitOptions(min_size=5, max_size=60, **options)
