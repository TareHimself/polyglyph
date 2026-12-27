# Limits

## Languages

- Columns always go from right to left, so Mongolian isn't supported.
- Arabic and Hebrew words are never split, and Arabic letters aren't stretched to fill a line.
- Thai text without spaces stays on one line.
- Japanese and Chinese lines can break in the middle of a word. They won't break before marks like 。 and 」 or after 「.

## Line breaks

Lines break at spaces, and with `hyphenate` also between syllables and after hyphens. Newlines in the text are treated as spaces, so you can't force a line break.

## Drawing

- If none of the fonts have a character, that text isn't drawn and the error names the character.
- There are no color emoji, because letters are drawn from their outlines.
- `draw` returns an error for text that would go over the edge of the canvas. It won't crop it.
