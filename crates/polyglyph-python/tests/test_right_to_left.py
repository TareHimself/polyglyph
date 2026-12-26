import polyglyph as pg
from pages import ARABIC, BLACK, HEBREW, views

WIDE = pg.Region.from_polygon([(0, 0), (150, 0), (150, 120), (0, 120)])
HEBREW_SPEECH = "שלום חבר שלי! מה שלומך היום?"
ARABIC_SPEECH = "مرحبا يا صديقي! كيف حالك اليوم؟"


def from_the_right(horizontal: str = "center") -> pg.FitOptions:
    return pg.FitOptions(min_size=5, max_size=26, horizontal=horizontal, direction="right_to_left")


def drawn(text: str, data: bytes, options: pg.FitOptions) -> tuple[pg.Layout, slice]:
    """The layout and the columns of pixels from the first drawn one to the last."""
    colors, mask = views()
    area = pg.TextArea(WIDE, text, pg.Font.from_bytes(data), options, BLACK)
    [layout] = pg.draw(pg.Canvas(colors, mask), [area]).check()
    assert not mask[120:].any() and not mask[:, 150:].any()
    columns = mask.any(axis=0).nonzero()[0]
    return layout, slice(int(columns[0]), int(columns[-1]))


def test_arabic_and_hebrew_are_set_from_right_to_left() -> None:
    for text, data in [(HEBREW_SPEECH, HEBREW), (ARABIC_SPEECH, ARABIC)]:
        font = pg.Font.from_bytes(data)
        layout, _ = drawn(text, data, from_the_right())
        assert len(layout.lines) > 1
        assert " ".join(line.text for line in layout.lines) == text
        for line in layout.lines:
            first_word = line.text.split()[0]
            alone = pg.fit(WIDE, first_word, font, from_the_right())
            word = [glyph.id for glyph in alone.lines[0].glyphs]
            assert [glyph.id for glyph in line.glyphs][-len(word) :] == word


def test_start_is_the_right_side() -> None:
    _, start = drawn("שלום!", HEBREW, from_the_right("start"))
    _, end = drawn("שלום!", HEBREW, from_the_right("end"))
    assert start.stop >= 148 and start.start > 20
    assert end.start <= 1 and end.stop < 130
