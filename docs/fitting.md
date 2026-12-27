# Fitting

`pg.FitOptions` says how a text has to fit. Only the two sizes are required.

```python
options = pg.FitOptions(min_size=14, max_size=42, inset=4, outline=8, hyphenate="en")
layout = pg.fit(region, "HELLO THERE", font, options)
```

| Option | Default | What it does |
|---|---|---|
| `min_size`, `max_size` | required | The font sizes to try, in pixels |
| `inset` | 0 | Free space between the text, with its outline, and the edge of the shape, in pixels |
| `outline` | 0 | Outline width on each side of a letter, in percent of the font size |
| `line_gap` | 0 | Extra space between lines, in pixels |
| `vertical` | `"center"` | `"top"`, `"center"` or `"bottom"` |
| `horizontal` | `"center"` | `"start"`, `"center"` or `"end"` |
| `hyphenate` | `None` | The language to split words in |
| `direction` | `"left_to_right"` | See [Languages and fonts](languages.md) |
| `column_align` | `None` | See [Columns](languages.md#columns) |
| `tolerance` | 2 | Each size tried is this many percent smaller than the last |
| `resolution` | 256 | How finely the shape is measured: cells along its longest side |

## Shapes

- `pg.Region.from_polygon(points)` takes the corners as x, y pairs, in order.
- `pg.Region.from_mask(array)` takes an image where 0 is outside and anything else is inside.

Sizes, gaps and positions use the units of the shape. For a mask, that is pixels.

## Alignment

`"top"` and `"bottom"` use the largest size that fits anywhere in the shape.

`"center"` uses the largest size that fits close to the middle of the shape's area, so the text can be smaller. Close means that the middle of the text is at most half the font size away. If no size fits that close, it uses the largest size that fits anywhere.

A line is never broken early to move the text further up or down.

## Hyphenation

`hyphenate` names the language that decides where words may split. It is an ISO 639-1 code: two lowercase letters such as `"de"`, not `"de-DE"` or `"deu"`.

Not every language has hyphenation rules. `supports_hyphenation` says if a code works. Polyglyph never picks another language for you:

```python
hyphenate = code if pg.supports_hyphenation(code) else "en"
```

## The result

`pg.fit` returns a `Layout`:

- `size` is the font size.
- `size_hit` says whether the size reached the end of its range: `"max"`, `"between"` or `"min"`.
- `lines` holds the text and the position of every letter.

A text that cannot fit raises a `FitError`. Its `reason` says why, and `missing_glyphs` names the letters that no font has.
