# Polyglyph

A Python and Rust library that fits text inside any shape and draws it.

![Text fitted inside speech bubbles, a slice of pizza and a black cat](docs/example.png)

Polyglyph picks the largest font size that fits your shape, wraps the lines and draws the text. The shape can be a polygon or a mask, and drawing the bubble itself is up to you.

It handles Arabic, Hebrew, and vertical Japanese and Chinese, and takes fallback fonts for characters your main font is missing. Text can have an outline and hyphenation. The work is done in Rust, on multiple threads if you give it a pool.

## Install

You need Python 3.12 or newer and a [Rust toolchain](https://rustup.rs), since there are no prebuilt wheels yet.

```
pip install "polyglyph @ git+https://github.com/TareHimself/polyglyph#subdirectory=crates/polyglyph-python"
```

## Example

```python
from pathlib import Path

import numpy as np
import polyglyph as pg

page = np.full((300, 400, 3), 255, np.uint8)  # your image
text = np.zeros_like(page)                    # text color
mask = np.zeros(page.shape[:2], np.uint8)     # text coverage, 0 to 255

corners = [
    (60, 75), (150, 15), (235, 50), (375, 25), (340, 130), (390, 190),
    (290, 215), (255, 285), (130, 240), (75, 255), (15, 165),
]
region = pg.Region.from_polygon(corners)
font = pg.Font.from_bytes(Path("font.ttf").read_bytes())
options = pg.FitOptions(min_size=10, max_size=60, inset=8)
colors = pg.Colors(text=(0, 0, 0), outline=(255, 255, 255))

area = pg.TextArea(region, "I told you not to open that door!", font, options, colors)
pg.draw(pg.Canvas(text, mask), [area]).check()  # raises if the text doesn't fit

share = mask[..., None] / 255
page = (page * (1 - share) + text * share).astype(np.uint8)
```

![An irregular shape with its corners marked, and the same shape with the text inside](docs/shape.png)

This is `corners` before and after drawing, using a page that already had the bubble on it.

If you want to draw the glyphs yourself, `pg.fit` returns the font size and glyph positions.

## Languages

Set `direction="columns"` for vertical Japanese and Chinese:

![The same Japanese text in rows, in columns that start at the same height, and in separate columns](docs/columns.png)

And `direction="right_to_left"` for Arabic and Hebrew:

![Arabic and Hebrew text in speech bubbles, with English names and numbers inside](docs/right-to-left.png)

## Documentation

- [Fitting](docs/fitting.md): sizes, alignment, outlines and hyphenation
- [Languages and fonts](docs/languages.md): columns, right-to-left text and fallback fonts
- [Drawing](docs/drawing.md): canvas, colors, threads and errors
- [Using it from Rust](docs/rust.md)
- [Known limits](docs/limits.md)
- [Contributing](CONTRIBUTING.md)

## License

Use Polyglyph under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer.
