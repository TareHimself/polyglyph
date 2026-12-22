use polyglyph::{
    Distance, FitOptions, Font, HorizontalAlign, Lang, Layout, OutlineWidth, Resolution, SizeRange,
    Tolerance, VerticalAlign,
};

pub const FONT: &[u8] = include_bytes!("../fonts/ComicNeue-Regular.ttf");

pub fn font() -> Font {
    Font::from_bytes(FONT, 0).unwrap()
}

pub fn options(smallest: f32, largest: f32) -> FitOptions {
    FitOptions {
        sizes: SizeRange::new(smallest, largest).unwrap(),
        tolerance: Tolerance::default(),
        resolution: Resolution::default(),
        line_gap: Distance::new(2.0).unwrap(),
        inset: Distance::new(0.0).unwrap(),
        outline: OutlineWidth::default(),
        vertical: VerticalAlign::Center,
        horizontal: HorizontalAlign::Center,
        hyphenate: Some(Lang::English),
    }
}

pub fn texts(layout: &Layout) -> Vec<&str> {
    layout.lines.iter().map(|line| line.text.as_str()).collect()
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// Reads the drawn box of every letter from the font itself, not from Polyglyph.
pub fn letter_boxes(layout: &Layout) -> Vec<Rect> {
    let face = harfrust::Font::new(FONT, 0).unwrap();
    let scale = layout.size / f32::from(face.units_per_em());
    let glyphs = layout.lines.iter().flat_map(|line| &line.glyphs);
    glyphs
        .map(|glyph| {
            let ink = face
                .glyph_metrics()
                .extents(harfrust::GlyphId::new(glyph.id))
                .unwrap();
            let left = glyph.x + ink.x_bearing * scale;
            let top = glyph.y - ink.y_bearing * scale;
            Rect {
                left,
                right: left + ink.width * scale,
                top,
                bottom: top + ink.height * scale,
            }
        })
        .collect()
}

pub fn around(boxes: &[Rect]) -> Rect {
    boxes
        .iter()
        .copied()
        .reduce(|a, b| Rect {
            left: a.left.min(b.left),
            right: a.right.max(b.right),
            top: a.top.min(b.top),
            bottom: a.bottom.max(b.bottom),
        })
        .unwrap()
}
