# Rust

The Rust library has the same names as the Python package. It is not on crates.io, so add it from GitHub:

```toml
[dependencies]
polyglyph = { git = "https://github.com/TareHimself/polyglyph", features = ["render"] }
```

Leave out the `render` feature if you only need `fit`, which gives the size and the position of every letter.

```rust,no_run
use polyglyph::{
    Canvas, Colors, Direction, Distance, FitOptions, Font, FontPack, HorizontalAlign, Lang,
    OutlineWidth, Pixels, Region, Resolution, SizeRange, TextArea, ThreadPool, Tolerance,
    VerticalAlign, draw,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (width, height) = (400, 300);
    let mut text = vec![0; width * height * 4]; // RGBA, or 3 bytes per pixel for RGB
    let mut mask = vec![0; width * height]; // 0 = no text, 255 = fully covered

    let corners = [
        (60.0, 75.0), (150.0, 15.0), (235.0, 50.0), (375.0, 25.0), (340.0, 130.0), (390.0, 190.0),
        (290.0, 215.0), (255.0, 285.0), (130.0, 240.0), (75.0, 255.0), (15.0, 165.0),
    ];
    let region = Region::from_polygon(&corners)?;
    let font = FontPack::from(Font::from_bytes(std::fs::read("font.ttf")?, 0)?);
    let options = FitOptions {
        sizes: SizeRange::new(10.0, 60.0)?,
        tolerance: Tolerance::default(),
        resolution: Resolution::default(),
        line_gap: Distance::new(2.0)?,
        inset: Distance::new(8.0)?,
        outline: OutlineWidth::percent(8.0)?,
        vertical: VerticalAlign::Center,
        horizontal: HorizontalAlign::Center,
        hyphenate: Some(Lang::English),
        direction: Direction::LeftToRight,
    };
    let colors = Colors { text: [0, 0, 0], outline: [255, 255, 255] };
    let area = TextArea {
        region: &region,
        text: "I told you not to open that door!",
        font: &font,
        options,
        colors,
    };

    let pool = ThreadPool::new(std::thread::available_parallelism()?)?; // or pass None below
    let mut canvas = Canvas::new(400, 300, Pixels::Rgba, &mut text, &mut mask, Some(&pool))?;
    for result in draw(&mut canvas, &[area]) {
        println!("Font size: {}", result?.size);
    }
    Ok(())
}
```

What differs from Python:

- `Region::from_mask(width, height, &pixels)` takes one byte per pixel, row by row.
- `fit` and `TextArea` always take a `FontPack`. `FontPack::from(font)` makes one from a single font.
- `FitOptions` has no defaults for its fields.
- Columns are `Direction::Columns(ColumnAlign::SameHeight)` or `Direction::Columns(ColumnAlign::Separate)`.
- `hyphenate` takes a `Lang`. `hyphenation_language("de")` gives the one for an ISO 639-1 code.
- `draw` returns one `Result` for each text. There is no `check`.
