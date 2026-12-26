from collections.abc import Iterable, Iterator, Sequence
from typing import Any, Literal, SupportsIndex, final, overload

import numpy as np
from numpy.typing import NDArray

__all__ = [
    "Canvas",
    "Colors",
    "DrawError",
    "DrawResults",
    "FitError",
    "FitOptions",
    "Font",
    "FontPack",
    "Glyph",
    "Layout",
    "Line",
    "Region",
    "TextArea",
    "TextsNotDrawn",
    "ThreadPool",
    "draw",
    "fit",
    "supports_hyphenation",
    "__version__",
]

__version__: str

_FitReason = Literal["empty_text", "region_too_small", "missing_glyphs", "too_long_at_min_size"]
_DrawReason = _FitReason | Literal["outside_canvas", "unreadable_glyph"]

@final
class Region:
    """The shape that text has to stay inside."""

    @staticmethod
    def from_mask(mask: NDArray[np.uint8] | NDArray[np.bool]) -> Region:
        """Everything that is not 0 is inside."""

    @staticmethod
    def from_polygon(
        points: NDArray[np.integer[Any]] | NDArray[np.floating[Any]] | Sequence[Sequence[float]],
    ) -> Region:
        """Takes the corners as x, y pairs, in order. The last corner joins the first."""

@final
class Font:
    """A font that text can be measured and drawn with."""

    @staticmethod
    def from_bytes(data: bytes, index: int = 0) -> Font:
        """`index` picks a font inside a collection file."""

@final
class FontPack:
    """A main font, and fallback fonts for the letters that it cannot show."""

    def __new__(cls, main: Font, fallbacks: Iterable[Font]) -> FontPack:
        """The fallbacks are tried in order. A word stays in one font when any has all its letters.

        A letter that a font has only as an empty glyph comes from the next font that shows it.
        """

@final
class FitOptions:
    """How a text has to fit. Sizes and distances are in pixels, `outline` and `tolerance` in percent."""

    def __new__(
        cls,
        *,
        min_size: float,
        max_size: float,
        tolerance: float = 2.0,
        resolution: int = 256,
        line_gap: float = 0.0,
        inset: float = 0.0,
        outline: float = 0.0,
        vertical: Literal["top", "center", "bottom"] = "center",
        horizontal: Literal["start", "center", "end"] = "center",
        hyphenate: str | None = None,
        direction: Literal["left_to_right", "right_to_left", "columns"] = "left_to_right",
        column_align: Literal["same_height", "separate"] | None = None,
    ) -> FitOptions:
        """`hyphenate` is an ISO 639-1 code: two lowercase letters such as "de", not "de-DE" or "deu".
        `supports_hyphenation` says which ones work.

        `direction="right_to_left"` is for Arabic and Hebrew. `horizontal="start"` is then the right side.

        `direction="columns"` runs from top to bottom, with the first column at the right. Columns start at
        the same height, or `column_align="separate"` places each one on its own. `horizontal="start"` is
        then the right side.
        """

@final
class Glyph:
    """Placed by its origin on the baseline, with y pointing down."""

    @property
    def font(self) -> int:
        """0 is the main font, 1 the first fallback, and so on."""

    @property
    def id(self) -> int: ...
    @property
    def x(self) -> float: ...
    @property
    def y(self) -> float: ...
    @property
    def turned(self) -> bool:
        """A quarter turn clockwise around the origin."""

@final
class Line:
    @property
    def text(self) -> str: ...
    @property
    def glyphs(self) -> tuple[Glyph, ...]:
        """Spaces between words have no glyph here."""

@final
class Layout:
    @property
    def size(self) -> float: ...
    @property
    def size_hit(self) -> Literal["max", "between", "min"]:
        """Which end of the size range was reached."""

    @property
    def lines(self) -> tuple[Line, ...]: ...

@final
class Colors:
    """Three numbers from 0 to 255 each, in the channel order of the canvas."""

    def __new__(cls, text: tuple[int, int, int], outline: tuple[int, int, int]) -> Colors: ...
    @property
    def text(self) -> tuple[int, int, int]: ...
    @property
    def outline(self) -> tuple[int, int, int]: ...

@final
class TextArea:
    """A text and the shape it has to stay inside, in pixels of the canvas."""

    def __new__(
        cls, region: Region, text: str, font: Font | FontPack, options: FitOptions, colors: Colors
    ) -> TextArea: ...
    @property
    def region(self) -> Region: ...
    @property
    def text(self) -> str: ...
    @property
    def font(self) -> Font | FontPack: ...
    @property
    def options(self) -> FitOptions: ...
    @property
    def colors(self) -> Colors: ...

@final
class ThreadPool:
    """The threads that drawing may use. Several canvases can share one pool at the same time."""

    def __new__(cls, threads: int) -> ThreadPool: ...

@final
class Canvas:
    """Two arrays of the same height and width that text is drawn into.

    To put the text on a page, blend once: `page * (1 - share) + text * share`, where
    `share` is `mask / 255`.
    """

    def __new__(
        cls, text: NDArray[np.uint8], mask: NDArray[np.uint8], *, pool: ThreadPool | None = None
    ) -> Canvas:
        """Drawing adds to what the arrays hold, so start with zeros.

        `text` has the shape (height, width, 3) or (height, width, 4), and `mask` (height, width).
        Without a `pool`, no thread is started.
        """

@final
class DrawResults:
    """One `Layout` or `DrawError` for each text, in the order of the call."""

    def __len__(self) -> int: ...
    def __iter__(self) -> Iterator[Layout | DrawError]: ...
    @overload
    def __getitem__(self, index: SupportsIndex, /) -> Layout | DrawError: ...
    @overload
    def __getitem__(self, index: slice, /) -> tuple[Layout | DrawError, ...]: ...
    def check(self) -> list[Layout]:
        """The layouts, or one `TextsNotDrawn` that lists every text that was not drawn."""

@final
class FitError(ValueError):
    """Why a text does not fit."""

    def __new__(
        cls, message: str, reason: _FitReason, missing_glyphs: tuple[str, ...], /
    ) -> FitError: ...
    @property
    def reason(self) -> _FitReason: ...
    @property
    def missing_glyphs(self) -> tuple[str, ...]: ...

@final
class DrawError(ValueError):
    """Why a text was not drawn."""

    def __new__(
        cls, message: str, reason: _DrawReason, missing_glyphs: tuple[str, ...], /
    ) -> DrawError: ...
    @property
    def reason(self) -> _DrawReason: ...
    @property
    def missing_glyphs(self) -> tuple[str, ...]: ...

@final
class TextsNotDrawn(ValueError):
    """Raised by `DrawResults.check`. All other texts are drawn."""

    def __new__(cls, failed: dict[int, DrawError], /) -> TextsNotDrawn: ...
    @property
    def failed(self) -> dict[int, DrawError]:
        """The position of the text in the call, and why it was not drawn."""

def supports_hyphenation(code: str) -> bool:
    """Whether `FitOptions(hyphenate=code)` works. The code is ISO 639-1: "de", not "de-DE" or "deu"."""

def fit(region: Region, text: str, font: Font | FontPack, options: FitOptions) -> Layout:
    """Finds the largest font size at which `text` fits in `region`, and places every letter.

    With `vertical="center"`, or `horizontal="center"` for columns, it is the largest size that fits
    close to the middle. If no size does, it is the largest that fits anywhere.
    """

def draw(canvas: Canvas, areas: Iterable[TextArea]) -> DrawResults:
    """Fits every text in its region and draws it on the canvas.

    A text that cannot be drawn gives a `DrawError` and does not stop the others. Where texts
    overlap, the later one is on top. Do not touch the arrays of the canvas until this returns.
    """
