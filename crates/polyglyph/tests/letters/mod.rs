use polyglyph::Layout;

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

/// Reads the drawn box of every letter from the fonts themselves, not from Polyglyph.
pub fn letter_boxes(layout: &Layout, fonts: &[&'static [u8]]) -> Vec<Rect> {
    let faces: Vec<_> = fonts
        .iter()
        .map(|&bytes| harfrust::Font::new(bytes, 0).unwrap())
        .collect();
    let glyphs = layout.lines.iter().flat_map(|line| &line.glyphs);
    glyphs
        .map(|glyph| {
            let face = &faces[glyph.font];
            let scale = layout.size / f32::from(face.units_per_em());
            let ink = face
                .glyph_metrics()
                .extents(harfrust::GlyphId::new(glyph.id))
                .unwrap();
            if glyph.turned {
                let (left, top) = (
                    glyph.x + (ink.y_bearing - ink.height) * scale,
                    glyph.y + ink.x_bearing * scale,
                );
                return Rect {
                    left,
                    right: left + ink.height * scale,
                    top,
                    bottom: top + ink.width * scale,
                };
            }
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
