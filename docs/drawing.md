# Drawing

`pg.draw` fits texts and draws them into two NumPy arrays: one with the colored text, one with how much of each pixel it covers.

```python
text = np.zeros((height, width, 4), np.uint8)  # RGBA, or 3 channels for RGB
mask = np.zeros((height, width), np.uint8)     # 0 = no text, 255 = fully covered

canvas = pg.Canvas(text, mask, pool=pg.ThreadPool(4))
results = pg.draw(canvas, [first_area, second_area])
```

One call takes any number of texts. Their shapes are in pixels of the canvas. Where texts overlap, the later one is on top.

## Put the text on your image

Colors are stored at full strength, so blend once:

```python
share = mask[..., None] / 255
page = page * (1 - share) + text[..., :3] * share
```

## Errors

Each text gets its own result: a `Layout`, or a `DrawError` with the reason why it was not drawn. One failed text does not stop the others.

`results.check()` returns all layouts, or raises one `TextsNotDrawn` that lists every text that was not drawn.

## Threads

- Without a `pool`, all work runs on the calling thread. Polyglyph never starts threads of its own.
- Make a `ThreadPool` once and share it. Several canvases can use it at the same time.
- Other Python threads run during `fit` and `draw`. Do not touch the arrays of a canvas until `draw` returns.
