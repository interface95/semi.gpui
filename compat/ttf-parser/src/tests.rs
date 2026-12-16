use super::Face;
use font_test_data::{AHEM, CBDT, COLRV0V1, NOTO_HANDWRITING_SBIX, ttc::TTC};

#[test]
fn svg_fallback_checks_the_requested_character_and_face() {
    let face = Face::parse(AHEM, 0).unwrap();
    assert!(face.glyph_index('A').is_some());
    assert!(face.glyph_index('界').is_none());
    assert!(Face::parse(AHEM, 1).is_err());
    assert!(Face::parse(TTC, 1).is_ok());
    assert!(Face::parse(TTC, u32::MAX).is_err());
    assert!(Face::parse(&AHEM[..4], 0).is_err());
}

fn without_table(font: &[u8], tag: &[u8; 4]) -> Vec<u8> {
    // In the SFNT directory, rename one tag without moving any table data.
    let mut data = font.to_vec();
    let count = u16::from_be_bytes([font[4], font[5]]) as usize;
    let (entries, _) = data[12..].as_chunks_mut::<16>();
    let entry = entries[..count]
        .iter_mut()
        .find(|entry| entry.starts_with(tag))
        .unwrap();
    entry[3] = b'~';
    data
}

#[test]
fn fallback_rejects_a_font_missing_a_required_table() {
    for tag in [b"head", b"hhea", b"maxp"] {
        assert!(
            Face::parse(&without_table(AHEM, tag), 0).is_err(),
            "missing {tag:?}"
        );
    }
}

#[test]
fn wgpu_recognizes_each_color_font_format() {
    for (data, expected) in [
        (AHEM, [false, false, false]),
        (COLRV0V1, [true, false, false]),
        (CBDT, [false, true, false]),
        (NOTO_HANDWRITING_SBIX, [false, false, true]),
    ] {
        let tables = Face::parse(data, 0).unwrap().tables();
        assert_eq!(
            [
                tables.colr.is_some(),
                tables.cbdt.is_some(),
                tables.sbix.is_some()
            ],
            expected
        );
    }
}

#[test]
fn wgpu_ignores_color_tables_without_their_palette_or_locations() {
    let no_palette = without_table(COLRV0V1, b"CPAL");
    let no_locations = without_table(CBDT, b"CBLC");
    assert!(Face::parse(&no_palette, 0).unwrap().tables().colr.is_none());
    assert!(
        Face::parse(&no_locations, 0)
            .unwrap()
            .tables()
            .cbdt
            .is_none()
    );
}
