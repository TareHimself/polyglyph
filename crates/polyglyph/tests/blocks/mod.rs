//! Shapes made of blocks on top of each other, each with room for one line at size 20.

use crate::common::options;
use polyglyph::{FitOptions, Region, Resolution};

pub const SIZE: f32 = 20.0;
/// The distance between two lines at this size, which is also the height of one block.
const PITCH: f32 = 25.0;
const CELLS: u16 = 512;

/// A thin spike makes the longest side as many units as there are cells, so a cell is one unit.
pub fn blocks(widths: &[f32]) -> Region {
    let mut corners = vec![(0.0, 0.0)];
    let mut top = 0.0;
    for &width in widths {
        assert!(width <= f32::from(CELLS));
        corners.extend([(width, top), (width, top + PITCH)]);
        top += PITCH;
    }
    let tip = f32::from(CELLS);
    corners.extend([(1.0, top), (1.0, tip), (0.0, tip)]);
    Region::from_polygon(&corners).unwrap()
}

pub fn block_options() -> FitOptions {
    FitOptions {
        resolution: Resolution::new(CELLS).unwrap(),
        ..options(SIZE / 2.0, SIZE)
    }
}
