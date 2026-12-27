# Polyglyph

Fit and draw text inside any shape. For Python and Rust.

![Text fitted inside speech bubbles, a slice of pizza and a black cat](docs/example.png)

Give it a shape, a text and a font. Polyglyph finds the largest size that fits, breaks the lines and draws the text. It draws only the text, not the bubbles.

- **Any shape:** a polygon or a mask, such as a speech bubble
- **Many languages:** Arabic, Hebrew, and Japanese or Chinese in rows or columns
- **Fallback fonts** for letters that your main font lacks
- **Outlines, hyphenation and alignment**
- **Fast:** written in Rust, and can draw many texts at once on several threads

## Install

Needs Python 3.12 or newer, and [Rust](https://rustup.rs) to build it.

```
pip install "polyglyph @ git+https://github.com/TareHimself/polyglyph#subdirectory=crates/polyglyph-python"
```

## Example

```python
from pathlib import Path

import numpy as np
import polyglyph as pg

page = np.full((300, 400, 3), 255, np.uint8)  # your image
text = np.zeros_like(page)                    # the colored text goes here
mask = np.zeros(page.shape[:2], np.uint8)     # how much of each pixel it covers

corners = [
    (60, 75), (150, 15), (235, 50), (375, 25), (340, 130), (390, 190),
    (290, 215), (255, 285), (130, 240), (75, 255), (15, 165),
]
region = pg.Region.from_polygon(corners)
font = pg.Font.from_bytes(Path("font.ttf").read_bytes())
options = pg.FitOptions(min_size=10, max_size=60, inset=8)
colors = pg.Colors(text=(0, 0, 0), outline=(255, 255, 255))

area = pg.TextArea(region, "I told you not to open that door!", font, options, colors)
pg.draw(pg.Canvas(text, mask), [area]).check()  # raises an error if the text does not fit

share = mask[..., None] / 255
page = (page * (1 - share) + text * share).astype(np.uint8)
```

![An irregular shape with its corners marked, and the same shape with the text inside](docs/shape.png)

Left is the shape you pass in, right is the result. Here the bubble was already on the page.

To get the size and the position of every letter without drawing, use `pg.fit`.

## Languages

Japanese and Chinese text can run in columns, with `direction="columns"`:

![The same Japanese text in rows, in columns that start at the same height, and in separate columns](docs/columns.png)

Arabic and Hebrew use `direction="right_to_left"`:

![Arabic and Hebrew text in speech bubbles, with English names and numbers inside](docs/right-to-left.png)

## Learn more

- [Fitting](docs/fitting.md): sizes, alignment, outlines and hyphenation
- [Languages and fonts](docs/languages.md): columns, right-to-left text and fallback fonts
- [Drawing](docs/drawing.md): canvas, colors, threads and errors
- [Rust](docs/rust.md): how to use it from Rust
- [Limits](docs/limits.md): what it cannot do yet
- [Contributing](CONTRIBUTING.md): how to build and test it

## License

Use Polyglyph under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer.
