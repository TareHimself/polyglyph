//! Shapes made of blocks on top of each other, each with room for one line.

use crate::common::options;
use polyglyph::{FitOptions, Region, Resolution};

pub const SIZE: f32 = 20.0;
/// The distance between two lines at this size, which is also the height of one block.
const PITCH: f32 = 25.0;
const CELLS: u16 = 512;

/// A thin spike makes the longest side as many units as there are cells, so a cell is one unit.
pub fn blocks(widths: &[f32]) -> Region {
    Region::from_polygon(&corners(widths)).unwrap()
}

pub fn corners(widths: &[f32]) -> Vec<(f32, f32)> {
    let mut corners = vec![(0.0, 0.0)];
    let mut top = 0.0;
    for &width in widths {
        assert!(width <= f32::from(CELLS));
        corners.extend([(width, top), (width, top + PITCH)]);
        top += PITCH;
    }
    let tip = f32::from(CELLS);
    corners.extend([(1.0, top), (1.0, tip), (0.0, tip)]);
    corners
}

pub fn block_options(size: f32) -> FitOptions {
    FitOptions {
        resolution: Resolution::new(CELLS).unwrap(),
        ..options(size / 2.0, size)
    }
}
