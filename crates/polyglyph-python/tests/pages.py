"""The page that `reference.rs` draws without Python, and arrays to draw on."""

from pathlib import Path

import numpy as np
import polyglyph as pg
from numpy.typing import NDArray

ROOT = Path(__file__).parents[3]
FONTS = ROOT / "crates/polyglyph/tests/fonts"
FONT = (FONTS / "ComicNeue-Regular.ttf").read_bytes()
KOREAN = (FONTS / "NotoSansKR-Cut.ttf").read_bytes()
JAPANESE = (FONTS / "NotoSansJP-Cut.ttf").read_bytes()
HEBREW = (FONTS / "NotoSansHebrew-Cut.ttf").read_bytes()
ARABIC = (FONTS / "NotoSansArabic-Cut.ttf").read_bytes()
VIETNAMESE = (FONTS / "NotoSans-Cut.ttf").read_bytes()
MIXED = "Hello được Привет 안녕 ♥"
COLUMNS = "第12話「OK、待って！？」と彼は言った。"
FROM_THE_RIGHT = "שלום John! مرحبا (12:30)"
WIDTH, HEIGHT = 300, 200
BLACK = pg.Colors(text=(0, 0, 0), outline=(255, 255, 255))
SPEECH = "I never thought we would meet again"


def views(channels: int = 3) -> tuple[NDArray[np.uint8], NDArray[np.uint8]]:
    text = np.zeros((HEIGHT, WIDTH, channels), np.uint8)
    return text, np.zeros((HEIGHT, WIDTH), np.uint8)


def ellipse() -> NDArray[np.bool]:
    y, x = np.mgrid[:HEIGHT, :WIDTH].astype(np.float32)
    return ((x - 75) / 70) ** 2 + ((y - 100) / 90) ** 2 <= 1


def area(text: str = SPEECH, **options: float) -> pg.TextArea:
    sizes = {"min_size": 5.0, "max_size": 60.0} | options
    region = pg.Region.from_mask(ellipse())
    return pg.TextArea(region, text, pg.Font.from_bytes(FONT), pg.FitOptions(**sizes), BLACK)


def pack() -> pg.FontPack:
    fallbacks = [pg.Font.from_bytes(data) for data in (KOREAN, VIETNAMESE)]
    return pg.FontPack(pg.Font.from_bytes(FONT), fallbacks)


def right_to_left_pack() -> pg.FontPack:
    return pg.FontPack(pg.Font.from_bytes(HEBREW), [pg.Font.from_bytes(ARABIC)])


def reference_page() -> list[pg.TextArea]:
    font = pg.Font.from_bytes(FONT)
    detailed = pg.FitOptions(
        min_size=6.5,
        max_size=40,
        tolerance=1,
        resolution=400,
        line_gap=1.5,
        inset=3,
        outline=9,
        vertical="bottom",
        horizontal="end",
        hyphenate="en",
    )
    hourglass = [(20, 10), (180, 10), (110, 100), (180, 190), (20, 190), (90, 100)]
    diamond = [(220, 5), (295, 90.5), (220, 195), (130, 90.5)]
    return [
        pg.TextArea(
            pg.Region.from_mask(ellipse()),
            SPEECH,
            font,
            pg.FitOptions(min_size=5, max_size=60),
            pg.Colors((10, 20, 30), (0, 0, 0)),
        ),
        pg.TextArea(
            pg.Region.from_polygon(diamond),
            "Extraordinary misunderstandings",
            font,
            detailed,
            pg.Colors((200, 30, 40), (255, 240, 120)),
        ),
        pg.TextArea(
            pg.Region.from_polygon(hourglass),
            "HELLO THERE",
            font,
            pg.FitOptions(min_size=5, max_size=60),
            pg.Colors((40, 90, 160), (0, 0, 0)),
        ),
        pg.TextArea(
            pg.Region.from_polygon([(190, 5), (290, 5), (290, 195), (190, 195)]),
            COLUMNS,
            pg.Font.from_bytes(JAPANESE),
            pg.FitOptions(min_size=5, max_size=60, direction="columns"),
            pg.Colors((20, 90, 60), (0, 0, 0)),
        ),
        pg.TextArea(
            pg.Region.from_polygon([(5, 140), (125, 140), (125, 198), (5, 198)]),
            FROM_THE_RIGHT,
            right_to_left_pack(),
            pg.FitOptions(min_size=5, max_size=60, horizontal="start", direction="right_to_left"),
            pg.Colors((150, 60, 10), (0, 0, 0)),
        ),
        pg.TextArea(
            pg.Region.from_polygon([(50, 60), (250, 60), (250, 140), (50, 140)]),
            MIXED,
            pack(),
            pg.FitOptions(min_size=5, max_size=60),
            pg.Colors((90, 40, 120), (0, 0, 0)),
        ),
    ]
