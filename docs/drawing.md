# Drawing

`pg.draw` fits each text and draws it into two NumPy arrays, one for the text color and one for its coverage.

```python
text = np.zeros((height, width, 4), np.uint8)  # RGBA, or 3 channels for RGB
mask = np.zeros((height, width), np.uint8)     # 0 = no text, 255 = fully covered

canvas = pg.Canvas(text, mask, pool=pg.ThreadPool(4))
results = pg.draw(canvas, [first_area, second_area])
```

Pass as many texts as you like in one call. Their shapes are in canvas pixels, and later texts are drawn on top of earlier ones.

## Blending onto an image

The colors aren't premultiplied, so blend them with the mask once:

```python
share = mask[..., None] / 255
page = page * (1 - share) + text[..., :3] * share
```

## Errors

A text that can't be drawn doesn't stop the others. `results` holds a `Layout` or a `DrawError` for each text, in the order you passed them. If you'd rather have an exception, `results.check()` returns the layouts or raises a `TextsNotDrawn` listing everything that failed.

## Threads

Polyglyph never starts threads on its own. Without a `pool`, everything runs on the calling thread. Create one `ThreadPool` and reuse it, since several canvases can share it at the same time.

`fit` and `draw` release the GIL, so other Python threads keep running. Don't touch a canvas's arrays until `draw` returns.
