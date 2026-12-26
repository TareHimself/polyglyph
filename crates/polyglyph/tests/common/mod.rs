use polyglyph::{
    Direction, Distance, FitOptions, Font, FontPack, HorizontalAlign, Lang, OutlineWidth,
    Resolution, SizeRange, Tolerance, VerticalAlign,
};

pub const FONT: &[u8] = include_bytes!("../fonts/ComicNeue-Regular.ttf");

pub fn font() -> FontPack {
    pack(&[FONT])
}

pub fn pack(fonts: &[&[u8]]) -> FontPack {
    let mut fonts = fonts
        .iter()
        .map(|&bytes| Font::from_bytes(bytes, 0).unwrap());
    FontPack::new(fonts.next().unwrap(), fonts)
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
        direction: Direction::LeftToRight,
    }
}
