/// Renames the tables that hold vertical forms and vertical measurements, so that nothing finds them.
pub fn without_vertical_forms(font: &[u8]) -> Vec<u8> {
    let mut bytes = font.to_vec();
    for (tag, unknown) in [(b"GSUB", b"GSUC"), (b"vhea", b"vheb"), (b"vmtx", b"vmty")] {
        let record = bytes[12..]
            .chunks_mut(16)
            .find(|record| record.starts_with(tag));
        record.unwrap()[..4].copy_from_slice(unknown);
    }
    bytes
}
