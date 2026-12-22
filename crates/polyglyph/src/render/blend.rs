use super::canvas::Colors;

const FULL: u32 = 255;

/// Puts one pixel of a text on top of what the views hold. The letter is on top of its outline.
///
/// `letter` and `around` are coverage from 0 to 255. The products below stay within `u32`.
pub(super) fn blend(pixel: &mut [u8], covered: &mut u8, letter: u8, around: u8, colors: Colors) {
    if letter == 0 && around == 0 {
        return;
    }
    let (letter, around) = (u32::from(letter), u32::from(around));
    let text_share = letter * FULL * FULL;
    let outline_share = (FULL - letter) * around * FULL;
    let old_share = (FULL - letter) * (FULL - around) * u32::from(*covered);
    let total = text_share + outline_share + old_share;

    let (channels, alpha) = pixel.split_at_mut(colors.text.len());
    for ((channel, text), outline) in channels.iter_mut().zip(colors.text).zip(colors.outline) {
        let mixed = u32::from(text) * text_share
            + u32::from(outline) * outline_share
            + u32::from(*channel) * old_share;
        *channel = rounded_ratio(mixed, total);
    }
    *covered = rounded_ratio(total, FULL * FULL);
    alpha.fill(*covered);
}

fn rounded_ratio(value: u32, by: u32) -> u8 {
    u8::try_from((value + by / 2) / by).expect("a mix of bytes is not above 255")
}
