# Languages and fonts

## Columns

Vertical Japanese and Chinese text runs top to bottom, starting from the rightmost column.

![The same Japanese text in rows, in columns that start at the same height, and in separate columns](columns.png)

```python
options = pg.FitOptions(min_size=14, max_size=42, direction="columns", column_align="separate")
```

By default (`column_align="same_height"`) all columns start at the same height and `vertical` moves them as a block. With `"separate"`, each column is aligned on its own, which leaves room for larger text in round shapes.

`horizontal="start"` means the right side, because that's where reading starts. `horizontal="center"` follows the same rule as [vertical centering](fitting.md#alignment) does for rows.

Columns are as wide as the font size, or as wide as their widest character if that's wider. `line_gap` adds space between them.

### Letters, digits and punctuation

- English words, and numbers with three or more digits, are rotated.
- A single letter or digit stays upright.
- Two digits, or a pair like `!?`, share one cell side by side.
- Text with only English or similar letters is rotated as a whole.
- Punctuation such as 。 and 「 uses the font's vertical forms. If the font has none, Polyglyph moves or rotates the normal ones to match.

If you draw the glyphs yourself, rotate the ones with `glyph.turned` set by 90 degrees clockwise around their origin.

## Arabic and Hebrew

![Arabic and Hebrew text in speech bubbles, with English names and numbers inside](right-to-left.png)

```python
options = pg.FitOptions(min_size=14, max_size=42, direction="right_to_left")
```

`horizontal="start"` means the right side here too. English words and numbers inside the text still read left to right, even within a single word like `ל-John`.

You have to set the direction yourself, because Polyglyph doesn't guess it. A Hebrew quote inside `left_to_right` text comes out in the right order, but punctuation at the end of a line stays on the right.

Ordering follows the Unicode bidirectional rules, the same as in browsers. That includes the surprising parts: after an Arabic word, `50%` is drawn as `%50` and `555-1234` as `1234-555`. Put a left-to-right mark (U+200E) before the number to keep it as written.

`line.text` is in reading order, while `line.glyphs` goes from left to right.

In columns, Arabic and Hebrew words are rotated and read from bottom to top. Punctuation between them is placed as it is next to Japanese text.

## Fallback fonts

A `FontPack` is a main font plus a list of fallbacks, tried in order. You can use one anywhere a font is accepted.

```python
fonts = pg.FontPack(comic, [vietnamese, korean])
layout = pg.fit(region, "Hello được 안녕 ♥", fonts, options)
```

If the main font is missing a letter, the whole word is drawn in the first font that has all of its letters, so words don't end up in mixed fonts. Only when no font has the full word is it split up letter by letter. Symbols, digits and punctuation switch on their own: in `you♥`, only the heart comes from a fallback.

Some fonts include blank glyphs for characters they don't really support. Those count as missing if a later font can draw the character, and otherwise leave a gap.

All fonts are drawn at the same size, and the line height comes from the tallest font used in the text. `glyph.font` tells you which font a glyph came from, with 0 for the main font and 1 for the first fallback.
