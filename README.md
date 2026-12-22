# Polyglyph

Fit and draw text inside any shape. A Rust library with Python bindings.

Fitting works from Rust. Drawing and the Python bindings come next.

```rust
let region = Region::from_mask(width, height, &pixels)?; // 0 is outside, anything else is inside
let font = Font::from_bytes(std::fs::read("font.ttf")?, 0)?;
let options = FitOptions {
    sizes: SizeRange::new(5.0, 30.0)?,
    tolerance: Tolerance::default(),   // each size tried is 2% smaller than the last
    resolution: Resolution::default(), // 256 cells along the longest side
    line_gap: Distance::new(2.0)?,
    inset: Distance::new(3.0)?,
    outline: OutlineWidth::percent(8.0)?, // of the font size, room for an outline you draw later
    vertical: VerticalAlign::Center,
    horizontal: HorizontalAlign::Center,
    hyphenate: Some(Lang::English),
};
let layout = fit(&region, "HELLO THERE", &font, &options)?;
```

`layout` holds the largest font size that fits, the position of every letter, and whether the size reached the end of its range. Sizes, gaps and positions use the units of the shape, which are pixels for a mask. Text that cannot fit gives an error with the reason.

The alignment picks the place after the size is known, so it never makes the text smaller. `Center` puts the text as close as it fits to the middle of the shape's area. A line is never broken early to move the text further up or down.

| Crate | What it does |
|---|---|
| `crates/polyglyph` | Fits text in a shape |
| `crates/polyglyph-python` | Python bindings, built with maturin |

## Checks

[flow.json](flow.json) lists every check and which folder may import which. GitHub runs the same commands on each pull request.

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
