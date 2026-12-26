# Polyglyph

Fit and draw text inside any shape. A Rust library with Python bindings.

![Speech bubbles and sound effects with fitted text](docs/example.png)

Polyglyph finds the largest font size that fits around the middle of each shape, breaks the lines and draws the text, all in one call. The bubbles and the background are not part of it.

```rust
let region = Region::from_mask(width, height, &pixels)?; // 0 is outside, anything else is inside
let font = FontPack::from(Font::from_bytes(std::fs::read("font.ttf")?, 0)?);
let options = FitOptions {
    sizes: SizeRange::new(5.0, 30.0)?,
    tolerance: Tolerance::default(),   // each size tried is 2% smaller than the last
    resolution: Resolution::default(), // 256 cells along the longest side
    line_gap: Distance::new(2.0)?,
    inset: Distance::new(3.0)?,
    outline: OutlineWidth::percent(8.0)?, // of the font size, on each side of a letter
    vertical: VerticalAlign::Center,
    horizontal: HorizontalAlign::Center,
    hyphenate: Some(Lang::English),
    direction: Direction::LeftToRight,
};
let layout = fit(&region, "HELLO THERE", &font, &options)?;
```

`layout` holds the font size, the position of every letter, and whether the size reached the end of its range. Sizes, gaps and positions use the units of the shape, which are pixels for a mask. Text that cannot fit gives an error with the reason.

`Top` and `Bottom` use the largest size that fits anywhere in the shape. `Center` uses the largest size that fits close to the middle of the shape's area, so the text can be smaller. Close means that the middle of the text is at most half the font size away. If no size fits that close, `Center` uses the largest size that fits anywhere. A line is never broken early to move the text further up or down.

## Columns

Japanese and Chinese text can run from top to bottom, with the first column at the right.

![The same Japanese text in rows, in columns that start at the same height, and in separate columns](docs/columns.png)

```rust
let options = FitOptions {
    direction: Direction::Columns(ColumnAlign::SameHeight), // or ColumnAlign::Separate
    ..options
};
```

- `SameHeight` starts all columns at the same height, and `vertical` moves them together. `Separate` lets `vertical` place each column on its own, so the text can be larger in a round shape.
- `HorizontalAlign::Start` is the right side, where reading starts. `HorizontalAlign::Center` works like `VerticalAlign::Center` does for rows: it uses the largest size that fits close to the middle.
- A column is as wide as the font size, or as its widest letter if that is more. `line_gap` adds space between columns.
- English words and numbers with three or more digits are turned. A single digit or letter stands upright. Two digits, or two of `!` and `?`, stand side by side in one cell.
- A text with only English or similar letters is turned as a whole.
- Marks such as 。 and 「 use the vertical form of the font. If it has none, they are moved or turned to look like one.
- `glyph.turned` says which glyphs you have to turn a quarter clockwise around their origin when you draw them yourself.

## Arabic and Hebrew

![Arabic and Hebrew text in speech bubbles, with English names and numbers inside](docs/right-to-left.png)

```rust
let options = FitOptions {
    direction: Direction::RightToLeft,
    ..options
};
```

- `HorizontalAlign::Start` is then the right side, where reading starts.
- English words and numbers inside the text are read from left to right, also inside one word, as in `ל-John`.
- Polyglyph does not guess the direction. A Hebrew quote in a text with `Direction::LeftToRight` is in the right order, but marks at the end of a line stay at the right.
- The order follows the Unicode rules, as in browsers. After an Arabic word, `50%` is drawn as `%50` and `555-1234` as `1234-555`. An invisible left-to-right mark (U+200E) before the number keeps its order.
- `line.text` is in reading order. `line.glyphs` go from left to right.
- In columns, Arabic and Hebrew words are turned, so they are read from the bottom up. Marks between them stand as they do beside Japanese letters.

## Several fonts

A `FontPack` is a main font with fallback fonts, in the order to try them. One pack can cover many languages.

```rust
let fonts = FontPack::new(comic, [vietnamese, korean]);
let layout = fit(&region, "Hello được 안녕 ♥", &fonts, &options)?;
```

- A word with a letter that the main font lacks comes from the first font that has all its letters. If no font has them all, each letter comes from the first font that has it.
- A symbol, digit or punctuation mark changes font on its own, so the ♥ in `you♥` leaves `you` as it is.
- Some fonts have an empty glyph for letters they do not draw. Such a letter comes from the next font that shows it. If none does, it leaves a gap.
- Lines are as tall as the tallest font used in the text. All fonts use the same font size.
- `glyph.font` says which font a glyph came from: 0 is the main font, 1 the first fallback.

## Drawing

Turn on the `render` feature to draw texts into two views of your image: one with the colored text, one with how much of each pixel it covers.

```rust
let mut text = vec![0; width * height * 4]; // RGBA, or 3 bytes per pixel for RGB
let mut mask = vec![0; width * height];     // 0 = no text, 255 = fully covered
let pool = ThreadPool::new(threads)?;       // make it once and share it

let mut canvas = Canvas::new(width as u32, height as u32, Pixels::Rgba, &mut text, &mut mask, Some(&pool))?;
let colors = Colors { text: [0, 0, 0], outline: [255, 255, 255] };
let results = draw(&mut canvas, &[TextArea { region: &region, text: "HELLO THERE", font: &font, options, colors }]);
```

One call takes any number of shapes, in pixels of the canvas. Each text gets its own result: the layout, or the reason why it was not drawn. Where texts overlap, the later one is on top.

Colors are stored at full strength, so blend once: `page * (1 - share) + text * share`, where `share` is `mask / 255`.

Pass `None` instead of a pool to do all the work on the calling thread. Polyglyph never starts threads of its own.

## Python

The package has the same names as the Rust library and draws into your NumPy arrays. It needs Python 3.12 or newer, and Rust to install it:

```
pip install ./crates/polyglyph-python
```

```python
import numpy as np
import polyglyph as pg

text = np.zeros((height, width, 4), np.uint8)  # RGBA, or 3 channels for RGB
mask = np.zeros((height, width), np.uint8)     # 0 = no text, 255 = fully covered
canvas = pg.Canvas(text, mask, pool=pg.ThreadPool(4))  # leave out the pool to start no thread

font = pg.Font.from_bytes(Path("font.ttf").read_bytes())
options = pg.FitOptions(min_size=14, max_size=42, inset=4, outline=8, hyphenate="en")
colors = pg.Colors(text=(0, 0, 0), outline=(255, 255, 255))
region = pg.Region.from_polygon(corners)  # or from_mask(array), where 0 is outside

results = pg.draw(canvas, [pg.TextArea(region, "HELLO THERE", font, options, colors)])

share = mask[..., None] / 255
page = page * (1 - share) + text[..., :3] * share
```

For columns, use `pg.FitOptions(..., direction="columns")`, with `column_align="separate"` to place each column on its own.

For Arabic and Hebrew, use `direction="right_to_left"`.

For several fonts, pass `pg.FontPack(main, [first_fallback, second_fallback])` in place of the font.

`results` holds a `Layout` or a `DrawError` for each text. Call `results.check()` to get the layouts, or one `TextsNotDrawn` that lists every text that was not drawn. `pg.fit` gives the layout without drawing.

Other Python threads run during `fit` and `draw`. Do not touch the arrays of a canvas until `draw` returns.

## Hyphenation

`hyphenate` names the language that decides where words may split. In Python it is an ISO 639-1 code: two lowercase letters such as `"de"`, not `"de-DE"` or `"deu"`. In Rust, `hyphenation_language("de")` gives the language for such a code.

Not every language has hyphenation rules. `supports_hyphenation` says if a code works, in both languages. Polyglyph never picks another language for you:

```python
hyphenate = code if pg.supports_hyphenation(code) else "en"
```

## Limits

- Columns go from right to left. Mongolian columns, which go from left to right, are not possible.
- Arabic and Hebrew words are never split, and Arabic letters are not stretched to fill a line.
- Lines break at spaces. With `hyphenate`, they also break between syllables and after hyphens inside words.
- Japanese and Chinese lines also break between letters, but not before marks such as 。 and 」 or after 「. A break can be in the middle of a word. Thai text without spaces stays on one line.
- Line breaks in the text count as spaces.
- If no font in the pack has a letter, the text is not drawn, and the error names the letter.
- Color emoji are not drawn in color. Letters are drawn from their outlines.
- `draw` refuses a text that goes over the edge of the canvas. It does not cut it off.

## Crates

| Crate | What it does |
|---|---|
| `crates/polyglyph` | Fits text in a shape and draws it |
| `crates/polyglyph-python` | Python bindings, built with maturin |

## Checks

[.charter/config.json](.charter/config.json) lists every check and which folder may import which. GitHub runs the same commands on each pull request.

```
cargo build --workspace --all-features --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
uv run --locked --project crates/polyglyph-python pytest crates/polyglyph-python/tests tests
```

Run one Rust or Python test by name:

```
uv run --locked --project crates/polyglyph-python python scripts/story.py crates/polyglyph-python/tests/test_import.py test_module_reports_its_version
```

## License

Use Polyglyph under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer. Contributions come under both.

The test fonts have their own license, the SIL Open Font License: [Comic Neue](crates/polyglyph/tests/fonts/OFL-ComicNeue.txt), [Noto Sans](crates/polyglyph/tests/fonts/OFL-NotoSans.txt), [Noto Sans KR](crates/polyglyph/tests/fonts/OFL-NotoSansKR.txt), [Noto Sans JP](crates/polyglyph/tests/fonts/OFL-NotoSansJP.txt), [Noto Sans Arabic](crates/polyglyph/tests/fonts/OFL-NotoSansArabic.txt) and [Noto Sans Hebrew](crates/polyglyph/tests/fonts/OFL-NotoSansHebrew.txt). The five Noto fonts are cut down to the letters that the tests use.
