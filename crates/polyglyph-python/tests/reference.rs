//! Draws the page of `pages.py` without Python. Writes the views and layouts to the given folder.

use std::error::Error;
use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

use polyglyph::{
    Canvas, Colors, Distance, FitOptions, Font, HorizontalAlign, Lang, Layout, OutlineWidth,
    Pixels, Region, Resolution, SizeRange, TextArea, Tolerance, VerticalAlign, draw,
};

const WIDTH: u32 = 300;
const HEIGHT: u32 = 200;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = env::args().nth(1).ok_or("give a folder")?;
    let folder = Path::new(&folder);
    let font = include_bytes!("../../polyglyph/tests/fonts/ComicNeue-Regular.ttf");
    let font = Font::from_bytes(font.as_slice(), 0)?;
    let (ellipse, diamond, hourglass) = (ellipse()?, diamond()?, hourglass()?);
    let areas = [
        TextArea {
            region: &ellipse,
            text: "I never thought we would meet again",
            font: &font,
            options: plain_options()?,
            colors: Colors {
                text: [10, 20, 30],
                outline: [0, 0, 0],
            },
        },
        TextArea {
            region: &diamond,
            text: "Extraordinary misunderstandings",
            font: &font,
            options: detailed_options()?,
            colors: Colors {
                text: [200, 30, 40],
                outline: [255, 240, 120],
            },
        },
        TextArea {
            region: &hourglass,
            text: "HELLO THERE",
            font: &font,
            options: plain_options()?,
            colors: Colors {
                text: [40, 90, 160],
                outline: [0, 0, 0],
            },
        },
    ];
    for (name, pixels, channels) in [("rgb", Pixels::Rgb, 3), ("rgba", Pixels::Rgba, 4)] {
        let area = WIDTH as usize * HEIGHT as usize;
        let (mut text, mut mask) = (vec![0; area * channels], vec![0; area]);
        let mut canvas = Canvas::new(WIDTH, HEIGHT, pixels, &mut text, &mut mask, None)?;
        let layouts: Vec<Layout> = draw(&mut canvas, &areas)
            .into_iter()
            .collect::<Result<_, _>>()?;
        fs::write(folder.join(format!("{name}.text")), text)?;
        fs::write(folder.join(format!("{name}.mask")), mask)?;
        fs::write(folder.join(format!("{name}.layouts")), described(&layouts)?)?;
    }
    Ok(())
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
    })
}

fn described(layouts: &[Layout]) -> Result<String, Box<dyn Error>> {
    let mut lines = String::new();
    for layout in layouts {
        writeln!(lines, "{} {:?}", layout.size, layout.size_hit)?;
        for line in &layout.lines {
            writeln!(lines, "{}", line.text)?;
            for glyph in &line.glyphs {
                writeln!(lines, "{} {} {}", glyph.id, glyph.x, glyph.y)?;
            }
        }
    }
    Ok(lines)
}
