use crate::fit::{FitOptions, Layout, fit};
use crate::region::Region;
use crate::render::{Canvas, CanvasSize, Colors, DrawError, Drawing};
use crate::shape::FontPack;

/// A text and the shape it has to stay inside.
#[derive(Clone, Copy)]
pub struct TextArea<'a> {
    /// In pixels of the canvas.
    pub region: &'a Region,
    pub text: &'a str,
    pub font: &'a FontPack,
    pub options: FitOptions,
    pub colors: Colors,
}

/// Fits every text in its region and draws it on the canvas.
///
/// The results are in the order of `areas`. A text that cannot be drawn leaves the canvas as it was
/// and does not stop the others. Where texts overlap, the later one is on top.
pub fn draw(canvas: &mut Canvas, areas: &[TextArea]) -> Vec<Result<Layout, DrawError>> {
    let size = canvas.size();
    let drawn = canvas.map_on_pool(areas, |area| area.fit_and_draw(size));
    areas
        .iter()
        .zip(drawn)
        .map(|(area, result)| {
            let (layout, drawing) = result?;
            canvas.put(&drawing, area.colors);
            Ok(layout)
        })
        .collect()
}

impl TextArea<'_> {
    fn fit_and_draw(&self, canvas: CanvasSize) -> Result<(Layout, Drawing), DrawError> {
        let layout = fit(self.region, self.text, self.font, &self.options)?;
        let outline = self.options.outline.share_of_size() * layout.size;
        let drawing = Drawing::new(&layout, self.font, outline, canvas)?;
        Ok((layout, drawing))
    }
}
