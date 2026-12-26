import polyglyph as pg
from pages import BLACK, JAPANESE, views

BOX = pg.Region.from_polygon([(0, 0), (140, 0), (140, 120), (0, 120)])


def test_text_without_spaces_breaks_over_several_lines() -> None:
    font = pg.Font.from_bytes(JAPANESE)
    options = pg.FitOptions(min_size=5, max_size=60)
    for text in ["今日はいい天気", "你好，世界！今天天气真好。"]:
        colors, mask = views()
        area = pg.TextArea(BOX, text, font, options, BLACK)
        [layout] = pg.draw(pg.Canvas(colors, mask), [area]).check()
        lines = [line.text for line in layout.lines]
        assert len(lines) > 1
        assert "".join(lines) == text
        assert layout.size * len(text) > 140 * 1.5
        assert mask[:120, :140].any()
