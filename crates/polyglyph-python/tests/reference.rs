//! Draws the page of `pages.py` without Python. Writes the views and layouts to the given folder.

use std::error::Error;
use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

use polyglyph::{
    Canvas, Colors, ColumnAlign, Direction, Distance, FitOptions, Font, FontPack, HorizontalAlign,
    Lang, Layout, OutlineWidth, Pixels, Region, Resolution, SizeRange, TextArea, Tolerance,
    VerticalAlign, draw,
};

const WIDTH: u32 = 300;
const HEIGHT: u32 = 200;
const SPEECH: &str = "I never thought we would meet again";
const WORDS: &str = "Extraordinary misunderstandings";
const COLUMNS: &str = "第12話「OK、待って！？」と彼は言った。";
const FROM_THE_RIGHT: &str = "שלום John! مرحبا (12:30)";
const MIXED: &str = "Hello được Привет 안녕 ♥";

fn main() -> Result<(), Box<dyn Error>> {
    let folder = env::args().nth(1).ok_or("give a folder")?;
    let folder = Path::new(&folder);
    let main = Font::from_bytes(
        include_bytes!("../../polyglyph/tests/fonts/ComicNeue-Regular.ttf").as_slice(),
        0,
    )?;
    let (font, pack) = (FontPack::from(main.clone()), pack(main)?);
    let (ellipse, diamond, hourglass, middle) = (ellipse()?, diamond()?, hourglass()?, middle()?);
    let (plain, detailed) = (plain_options()?, detailed_options()?);
    let (tall, japanese) = (tall()?, japanese()?);
    let (low, hebrew) = (low()?, hebrew()?);
    let areas = [
        area(&ellipse, SPEECH, &font, plain, [[10, 20, 30], [0, 0, 0]]),
        area(
            &diamond,
            WORDS,
            &font,
            detailed,
            [[200, 30, 40], [255, 240, 120]],
        ),
        area(
            &hourglass,
            "HELLO THERE",
            &font,
            plain,
            [[40, 90, 160], [0, 0, 0]],
        ),
        area(
            &tall,
            COLUMNS,
            &japanese,
            in_columns()?,
            [[20, 90, 60], [0, 0, 0]],
        ),
        area(
            &low,
            FROM_THE_RIGHT,
            &hebrew,
            from_the_right()?,
            [[150, 60, 10], [0, 0, 0]],
        ),
        area(&middle, MIXED, &pack, plain, [[90, 40, 120], [0, 0, 0]]),
    ];
    write_page(folder, &areas)
}

fn area<'a>(
    region: &'a Region,
    text: &'a str,
    font: &'a FontPack,
    options: FitOptions,
    [text_color, outline]: [[u8; 3]; 2],
) -> TextArea<'a> {
    TextArea {
        region,
        text,
        font,
        options,
        colors: Colors {
            text: text_color,
            outline,
        },
    }
}

fn write_page(folder: &Path, areas: &[TextArea]) -> Result<(), Box<dyn Error>> {
    for (name, pixels, channels) in [("rgb", Pixels::Rgb, 3), ("rgba", Pixels::Rgba, 4)] {
        let area = WIDTH as usize * HEIGHT as usize;
        let (mut text, mut mask) = (vec![0; area * channels], vec![0; area]);
        let mut canvas = Canvas::new(WIDTH, HEIGHT, pixels, &mut text, &mut mask, None)?;
        let layouts: Vec<Layout> = draw(&mut canvas, areas)
            .into_iter()
            .collect::<Result<_, _>>()?;
        fs::write(folder.join(format!("{name}.text")), text)?;
        fs::write(folder.join(format!("{name}.mask")), mask)?;
        fs::write(folder.join(format!("{name}.layouts")), described(&layouts)?)?;
    }
    Ok(())
}

fn pack(main: Font) -> Result<FontPack, Box<dyn Error>> {
    let korean = include_bytes!("../../polyglyph/tests/fonts/NotoSansKR-Cut.ttf");
    let vietnamese = include_bytes!("../../polyglyph/tests/fonts/NotoSans-Cut.ttf");
    let fallbacks = [
        Font::from_bytes(korean.as_slice(), 0)?,
        Font::from_bytes(vietnamese.as_slice(), 0)?,
    ];
    Ok(FontPack::new(main, fallbacks))
}

fn japanese() -> Result<FontPack, Box<dyn Error>> {
    let bytes = include_bytes!("../../polyglyph/tests/fonts/NotoSansJP-Cut.ttf");
    Ok(FontPack::from(Font::from_bytes(bytes.as_slice(), 0)?))
}

fn hebrew() -> Result<FontPack, Box<dyn Error>> {
    let hebrew = include_bytes!("../../polyglyph/tests/fonts/NotoSansHebrew-Cut.ttf");
    let arabic = include_bytes!("../../polyglyph/tests/fonts/NotoSansArabic-Cut.ttf");
    Ok(FontPack::new(
        Font::from_bytes(hebrew.as_slice(), 0)?,
        [Font::from_bytes(arabic.as_slice(), 0)?],
    ))
}

fn low() -> Result<Region, Box<dyn Error>> {
    let corners = [(5.0, 140.0), (125.0, 140.0), (125.0, 198.0), (5.0, 198.0)];
    Ok(Region::from_polygon(&corners)?)
}

fn tall() -> Result<Region, Box<dyn Error>> {
    let corners = [(190.0, 5.0), (290.0, 5.0), (290.0, 195.0), (190.0, 195.0)];
    Ok(Region::from_polygon(&corners)?)
}

fn middle() -> Result<Region, Box<dyn Error>> {
    let corners = [(50.0, 60.0), (250.0, 60.0), (250.0, 140.0), (50.0, 140.0)];
    Ok(Region::from_polygon(&corners)?)
}

fn ellipse() -> Result<Region, Box<dyn Error>> {
    let mut pixels = Vec::new();
    for y in 0..200_i16 {
        for x in 0..300_i16 {
            let (dx, dy) = (f32::from(x - 75) / 70.0, f32::from(y - 100) / 90.0);
            pixels.push(u8::from(dx * dx + dy * dy <= 1.0));
        }
    }
    Ok(Region::from_mask(300, 200, &pixels)?)
}

fn diamond() -> Result<Region, Box<dyn Error>> {
    let corners = [(220.0, 5.0), (295.0, 90.5), (220.0, 195.0), (130.0, 90.5)];
    Ok(Region::from_polygon(&corners)?)
}

fn hourglass() -> Result<Region, Box<dyn Error>> {
    let corners = [
        (20.0, 10.0),
        (180.0, 10.0),
        (110.0, 100.0),
        (180.0, 190.0),
        (20.0, 190.0),
        (90.0, 100.0),
    ];
    Ok(Region::from_polygon(&corners)?)
}

/// What Python uses for the options that a caller leaves out.
fn plain_options() -> Result<FitOptions, Box<dyn Error>> {
    Ok(FitOptions {
        sizes: SizeRange::new(5.0, 60.0)?,
        tolerance: Tolerance::default(),
        resolution: Resolution::default(),
        line_gap: Distance::new(0.0)?,
        inset: Distance::new(0.0)?,
        outline: OutlineWidth::default(),
        vertical: VerticalAlign::Center,
        horizontal: HorizontalAlign::Center,
        hyphenate: None,
        direction: Direction::LeftToRight,
    })
}

fn in_columns() -> Result<FitOptions, Box<dyn Error>> {
    Ok(FitOptions {
        direction: Direction::Columns(ColumnAlign::SameHeight),
        ..plain_options()?
    })
}

fn from_the_right() -> Result<FitOptions, Box<dyn Error>> {
    Ok(FitOptions {
        horizontal: HorizontalAlign::Start,
        direction: Direction::RightToLeft,
        ..plain_options()?
    })
}

fn detailed_options() -> Result<FitOptions, Box<dyn Error>> {
    Ok(FitOptions {
        sizes: SizeRange::new(6.5, 40.0)?,
        tolerance: Tolerance::percent(1.0)?,
        resolution: Resolution::new(400)?,
        line_gap: Distance::new(1.5)?,
        inset: Distance::new(3.0)?,
        outline: OutlineWidth::percent(9.0)?,
        vertical: VerticalAlign::Bottom,
        horizontal: HorizontalAlign::End,
        hyphenate: Some(Lang::English),
        direction: Direction::LeftToRight,
    })
}

fn described(layouts: &[Layout]) -> Result<String, Box<dyn Error>> {
    let mut lines = String::new();
    for layout in layouts {
        writeln!(lines, "{} {:?}", layout.size, layout.size_hit)?;
        for line in &layout.lines {
            writeln!(lines, "{}", line.text)?;
            for glyph in &line.glyphs {
                writeln!(
                    lines,
                    "{} {} {} {} {}",
                    glyph.font, glyph.id, glyph.x, glyph.y, glyph.turned
                )?;
            }
        }
    }
    Ok(lines)
}
