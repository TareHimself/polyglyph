# Fitting

`pg.FitOptions` controls the fit. Only `min_size` and `max_size` are required.

```python
options = pg.FitOptions(min_size=14, max_size=42, inset=4, outline=8, hyphenate="en")
layout = pg.fit(region, "HELLO THERE", font, options)
```

| Option | Default | What it does |
|---|---|---|
| `min_size`, `max_size` | required | Font size range, in pixels |
| `inset` | 0 | Margin between the text (including its outline) and the edge of the shape, in pixels |
| `outline` | 0 | Outline width on each side of a letter, in percent of the font size |
| `line_gap` | 0 | Extra space between lines, in pixels |
| `vertical` | `"center"` | `"top"`, `"center"` or `"bottom"` |
| `horizontal` | `"center"` | `"start"`, `"center"` or `"end"` |
| `hyphenate` | `None` | Language used to split words, or `None` to never split |
| `direction` | `"left_to_right"` | See [Languages and fonts](languages.md) |
| `column_align` | `None` | See [Columns](languages.md#columns) |
| `tolerance` | 2 | How much smaller each size tried is than the one before, in percent |
| `resolution` | 256 | Number of grid cells along the longest side of the shape. More cells follow the edge more closely and take longer |

## Shapes

`pg.Region.from_polygon(points)` takes the corners in order, as x, y pairs. `pg.Region.from_mask(array)` takes an array where 0 is outside the shape and anything else is inside.

Sizes, gaps and positions are in the same units as the shape, which means pixels for a mask.

## Alignment

`"top"` and `"bottom"` use the largest size that fits anywhere in the shape.

`"center"` can end up smaller, because the middle of the text has to be within half the font size of the center of the shape's area. If no size gets that close, it falls back to the largest size that fits anywhere.

Lines are never broken early just to move the text up or down.

## Hyphenation

`hyphenate` takes an ISO 639-1 code, which is two lowercase letters: `"de"`, not `"de-DE"` or `"deu"`.

Some languages have no hyphenation rules, and Polyglyph won't substitute another one. Check the code first if it comes from user input:

```python
hyphenate = code if pg.supports_hyphenation(code) else "en"
```

## The result

`pg.fit` returns a `Layout` with the font `size` and the `lines`, which hold the text and glyph positions. `size_hit` is `"max"` or `"min"` if the size landed on that end of the range, and `"between"` otherwise.

If the text can't fit, `pg.fit` raises a `FitError` with a `reason`. `missing_glyphs` lists any characters that none of the fonts have.
