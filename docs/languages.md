# Languages and fonts

## Columns

Japanese and Chinese text can run from top to bottom, with the first column at the right.

![The same Japanese text in rows, in columns that start at the same height, and in separate columns](columns.png)

```python
options = pg.FitOptions(min_size=14, max_size=42, direction="columns", column_align="separate")
```

- `column_align="same_height"` starts all columns at the same height, and `vertical` moves them together. This is the default. `"separate"` lets `vertical` place each column on its own, so the text can be larger in a round shape.
- `horizontal="start"` is the right side, where reading starts. `horizontal="center"` works like `vertical="center"` does for rows: it uses the largest size that fits close to the middle.
- A column is as wide as the font size, or as its widest letter if that is more. `line_gap` adds space between columns.
- English words and numbers with three or more digits are turned. A single digit or letter stands upright. Two digits, or two of `!` and `?`, stand side by side in one cell.
- A text with only English or similar letters is turned as a whole.
- Marks such as 。 and 「 use the vertical form of the font. If it has none, they are moved or turned to look like one.
- `glyph.turned` says which glyphs you have to turn a quarter clockwise around their origin when you draw them yourself.

## Arabic and Hebrew

![Arabic and Hebrew text in speech bubbles, with English names and numbers inside](right-to-left.png)

```python
options = pg.FitOptions(min_size=14, max_size=42, direction="right_to_left")
```

- `horizontal="start"` is then the right side, where reading starts.
- English words and numbers inside the text are read from left to right, also inside one word, as in `ל-John`.
- Polyglyph does not guess the direction. A Hebrew quote in a text with `direction="left_to_right"` is in the right order, but marks at the end of a line stay at the right.
- The order follows the Unicode rules, as in browsers. After an Arabic word, `50%` is drawn as `%50` and `555-1234` as `1234-555`. An invisible left-to-right mark (U+200E) before the number keeps its order.
- `line.text` is in reading order. `line.glyphs` go from left to right.
- In columns, Arabic and Hebrew words are turned, so they are read from the bottom up. Marks between them stand as they do beside Japanese letters.

## Fallback fonts

A `FontPack` is a main font with fallback fonts, in the order to try them. One pack can cover many languages. Use it anywhere a font goes.

```python
fonts = pg.FontPack(comic, [vietnamese, korean])
layout = pg.fit(region, "Hello được 안녕 ♥", fonts, options)
```

- A word with a letter that the main font lacks comes from the first font that has all its letters. If no font has them all, each letter comes from the first font that has it.
- A symbol, digit or punctuation mark changes font on its own, so the ♥ in `you♥` leaves `you` as it is.
- Some fonts have an empty glyph for letters they do not draw. Such a letter comes from the next font that shows it. If none does, it leaves a gap.
- Lines are as tall as the tallest font used in the text. All fonts use the same font size.
- `glyph.font` says which font a glyph came from: 0 is the main font, 1 the first fallback.
