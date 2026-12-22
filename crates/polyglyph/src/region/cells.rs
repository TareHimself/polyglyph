/// Keeps rounding errors from counting one more cell. A share of one cell.
pub(crate) const ROUNDING: f32 = 0.001;

#[expect(
    clippy::cast_precision_loss,
    reason = "mask sides and grid areas stay within 2^24, where f32 is still exact"
)]
pub(crate) fn coordinate(index: usize) -> f32 {
    index as f32
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the cast saturates, which is what a cell index needs"
)]
pub(crate) fn cell_index(value: f32) -> usize {
    value as usize
}

/// How many whole cells fit in `length`.
pub(crate) fn cells_within(length: f32) -> usize {
    cell_index((length + ROUNDING).floor())
}

/// How many whole cells it takes to cover `length`.
pub(crate) fn cells_covering(length: f32) -> usize {
    cell_index((length - ROUNDING).ceil())
}
