use polyglyph::{
    Distance, FitOptions, Font, FontPack, HorizontalAlign, Lang, OutlineWidth, Resolution,
    SizeRange, Tolerance, VerticalAlign,
};

pub const FONT: &[u8] = include_bytes!("../fonts/ComicNeue-Regular.ttf");

pub fn font() -> FontPack {
    Font::from_bytes(FONT, 0).unwrap().into()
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
