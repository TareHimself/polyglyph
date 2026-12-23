import pickle
from collections.abc import Callable

import numpy as np
import polyglyph as pg
import pytest
from pages import BLACK, FONT, HEIGHT, WIDTH, area, ellipse, views


def test_each_failed_text_says_why_and_the_others_are_drawn() -> None:
    corner = pg.Region.from_polygon([(-60, -60), (60, -60), (60, 60), (-60, 60)])
    outside = pg.TextArea(corner, "OUT", area().font, area().options, BLACK)
    good = [area("HELLO"), area("YOU", max_size=20)]
    page = [
        good[0],
        area("word " * 900),
        area("snow ☃☂"),
        area(" "),
        area(min_size=500, max_size=500),
        outside,
        good[1],
    ]
    text, mask = views()
    results = pg.draw(pg.Canvas(text, mask), page)

    reasons = [None if isinstance(result, pg.Layout) else result.reason for result in results]
    too_long, missing, empty, small = (
        "too_long_at_min_size",
        "missing_glyphs",
        "empty_text",
        "region_too_small",
    )
    assert reasons == [None, too_long, missing, empty, small, "outside_canvas", None]
    assert len(results) == 7 and results[-1].size == 20
    assert results[2].missing_glyphs == ("☂", "☃") and results[1].missing_glyphs == ()

    good_text, good_mask = views()
    assert len(pg.draw(pg.Canvas(good_text, good_mask), good).check()) == 2
    assert np.array_equal(text, good_text) and np.array_equal(mask, good_mask)

    with pytest.raises(pg.TextsNotDrawn) as raised:
        results.check()
    assert raised.value.failed == {index: results[index] for index in range(1, 6)}
    assert "\n  3: the text has nothing to draw" in str(raised.value)

    with pytest.raises(pg.FitError) as raised:
        pg.fit(page[2].region, page[2].text, page[2].font, page[2].options)
    copied = pickle.loads(pickle.dumps(raised.value))
    for error in (raised.value, copied):
        assert (error.reason, error.missing_glyphs) == (missing, ("☂", "☃"))
        assert "☃" in str(error)


def options(**changes: object) -> Callable[[], object]:
    return lambda: pg.FitOptions(**{"min_size": 5, "max_size": 9} | changes)


TEXT, MASK = views()
READ_ONLY = TEXT.copy()
READ_ONLY.flags.writeable = False
TALL = np.zeros((HEIGHT * 2, WIDTH), np.uint8)
WRONG = [
    (lambda: pg.Canvas(TEXT[..., 0], MASK), r"\(height, width, 3\) or \(height, width, 4\)"),
    (lambda: pg.Canvas(TEXT[..., :2], MASK), r"not \(200, 300, 2\)"),
    (lambda: pg.Canvas(TEXT.astype(np.float32), MASK), "text .* uint8, not float32"),
    (lambda: pg.Canvas(TEXT, ellipse()), "mask .* uint8, not bool"),
    (lambda: pg.Canvas(TEXT, TALL), r"\(200, 300\), not \(400, 300\)"),
    (lambda: pg.Canvas(TEXT, TALL[::2]), "mask .* row by row without gaps"),
    (lambda: pg.Canvas(np.asfortranarray(TEXT), MASK), "text .* row by row without gaps"),
    (lambda: pg.Canvas(READ_ONLY, MASK), "text is read-only"),
    (lambda: pg.Canvas(TEXT, TEXT.reshape(-1)[: MASK.size].reshape(MASK.shape)), "share memory"),
    (lambda: pg.Region.from_mask(TEXT), r"\(height, width\), not \(200, 300, 3\)"),
    (lambda: pg.Region.from_mask(MASK), "nothing"),
    (lambda: pg.Region.from_mask(MASK.astype(np.int64)), "uint8, not int64"),
    (lambda: pg.Region.from_mask(ellipse()[:, 5:90]), "without gaps"),
    (lambda: pg.Region.from_polygon([(0, 0, 0)] * 4), r"\(count, 2\), .* \(4, 3\)"),
    (lambda: pg.Region.from_polygon([("a", "b")] * 4), r"numbers"),
    (lambda: pg.Region.from_polygon([(0, 0), (1, 1)]), "3|three"),
    (lambda: pg.Region.from_polygon([(0, 0), (1e300, 0), (0, 9)]), "1,000,000,000|1000000000"),
    (lambda: pg.Font.from_bytes(b"not a font"), "font"),
    (lambda: pg.Font.from_bytes(FONT, index=-1), "-1 is not .* 0 or more"),
    (options(min_size=10), "10 to 9"),
    (options(max_size=float("nan")), "NaN"),
    (options(tolerance=0), "0.1 to 50"),
    (options(resolution=63), "64 to 4096"),
    (options(resolution=100_000), "100000 .* 64 to 4096"),
    (options(resolution=10**20), "100000000000000000000 .* 64 to 4096"),
    (options(max_size=10**400), "5 to inf"),
    (options(line_gap=-(10**400)), "line_gap: -inf .* 0 or more"),
    (options(line_gap=-1), "line_gap.* 0 or more"),
    (options(inset=float("inf")), "inset.* 0 or more"),
    (options(outline=101), "0 to 100"),
    (options(vertical="middle"), '"top", "center" or "bottom"'),
    (options(horizontal="left"), '"start", "center" or "end"'),
    (options(hyphenate="english"), "two-letter"),
    (options(hyphenate="zz"), "two-letter"),
    (lambda: pg.Colors((0, 0, 256), (0, 0, 0)), "256 .* 0 to 255"),
    (lambda: pg.Colors((0, 0, 0), (-1, 0, 0)), "-1 .* 0 to 255"),
    (lambda: pg.Colors((2**63, 0, 0), (0, 0, 0)), "0 to 255"),
    (lambda: pg.Font.from_bytes(FONT, index=2**64), "0 or more"),
    (lambda: pg.ThreadPool(2**64), "1 or more"),
    (lambda: pg.ThreadPool(0), "0 is not .* 1 or more"),
    (lambda: pg.ThreadPool(-2), "-2 is not .* 1 or more"),
]


def test_a_wrong_value_is_refused_and_says_what_is_allowed() -> None:
    for call, message in WRONG:
        with pytest.raises(ValueError, match=message):
            call()

    text, mask = views()
    canvas = pg.Canvas(text, mask)
    mask.flags.writeable = False
    with pytest.raises(ValueError, match="mask is read-only"):
        pg.draw(canvas, [area()])
    with pytest.raises(TypeError):
        pg.draw(canvas, ["not a text area"])
    assert not text.any() and not mask.any() and not TEXT.any() and not MASK.any()


def test_a_font_pack_takes_only_fonts() -> None:
    font = area().font
    for wrong in ([font, b"font"], font, None):
        with pytest.raises(TypeError):
            pg.FontPack(font, wrong)
    with pytest.raises(TypeError):
        pg.FontPack(pg.FontPack(font, []), [])
    with pytest.raises(TypeError, match="font"):
        pg.TextArea(area().region, "HELLO", b"font", area().options, BLACK)

    alone = pg.FontPack(font, [])
    packed = pg.TextArea(area().region, "HELLO", alone, area().options, BLACK)
    assert packed.font is alone and area().font is not alone
    [plain, same] = (pg.fit(area().region, "HELLO", used, area().options) for used in (font, alone))
    assert plain.size == same.size
