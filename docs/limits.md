# Limits

- Columns go from right to left. Mongolian columns, which go from left to right, are not possible.
- Arabic and Hebrew words are never split, and Arabic letters are not stretched to fill a line.
- Lines break at spaces. With `hyphenate`, they also break between syllables and after hyphens inside words.
- Japanese and Chinese lines also break between letters, but not before marks such as 。 and 」 or after 「. A break can be in the middle of a word. Thai text without spaces stays on one line.
- Line breaks in the text count as spaces.
- If no font in the pack has a letter, the text is not drawn, and the error names the letter.
- Color emoji are not drawn in color. Letters are drawn from their outlines.
- `draw` refuses a text that goes over the edge of the canvas. It does not cut it off.
