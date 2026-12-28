use std::borrow::Cow;

use foundation_ui::font::{
    inspect_font_metadata, is_emoji_presentation, is_woff, keep_font_once,
    measure_with_trailing_whitespace, names_woff, parse_font_family, split_italic_runs,
    woff_tables_size, FontError, FontLoader, StyledTextRun, WoffLimits,
};

/// Build a forged 68-byte WOFF 1.0 buffer whose single table declares `orig_length` bytes.
fn forged_woff(comp_length: u32, orig_length: u32) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(b"wOFF\0\x01\0\0");
    data.extend_from_slice(&68u32.to_be_bytes()); // length
    data.extend_from_slice(&1u16.to_be_bytes()); // numTables
    data.extend_from_slice(&[0; 2]); // reserved
    data.extend_from_slice(&orig_length.saturating_add(28).to_be_bytes()); // totalSfntSize
    data.extend_from_slice(&[0; 24]); // versions, metadata, private data
    data.extend_from_slice(b"glyf");
    data.extend_from_slice(&64u32.to_be_bytes()); // offset
    data.extend_from_slice(&comp_length.to_be_bytes()); // compLength
    data.extend_from_slice(&orig_length.to_be_bytes()); // origLength
    data.extend_from_slice(&[0; 4]); // origChecksum
    data.extend_from_slice(&[0x78, 0x9c, 0x03, 0x00]); // zlib payload
    data
}

/// Build a minimal valid TrueType (`sfnt`) font with `head`, `maxp`, `name`, `OS/2`, and `post`.
fn build_minimal_ttf(
    legacy_family: &str,
    typographic_family: Option<&str>,
    weight: u16,
    italic: bool,
    monospace: bool,
) -> Vec<u8> {
    // head table (54 bytes)
    let mut head = vec![0u8; 54];
    head[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes()); // major/minor
    head[12..16].copy_from_slice(&0x5F0F_3CF5u32.to_be_bytes()); // magicNumber
    head[18..20].copy_from_slice(&1000u16.to_be_bytes()); // unitsPerEm
    let mac_style: u16 = if italic { 0b10 } else { 0 };
    head[44..46].copy_from_slice(&mac_style.to_be_bytes());

    // maxp table v0.5 (6 bytes)
    let mut maxp = vec![0u8; 6];
    maxp[0..4].copy_from_slice(&0x0000_5000u32.to_be_bytes());
    maxp[4..6].copy_from_slice(&42u16.to_be_bytes()); // numGlyphs

    // OS/2 table v4 (96 bytes)
    let mut os2 = vec![0u8; 96];
    os2[0..2].copy_from_slice(&4u16.to_be_bytes()); // version
    os2[4..6].copy_from_slice(&weight.to_be_bytes()); // usWeightClass
    let fs_selection: u16 = if italic { 0x0001 } else { 0x0040 };
    os2[62..64].copy_from_slice(&fs_selection.to_be_bytes());

    // post table v3.0 (32 bytes)
    let mut post = vec![0u8; 32];
    post[0..4].copy_from_slice(&0x0003_0000u32.to_be_bytes());
    post[12..16].copy_from_slice(&(u32::from(monospace)).to_be_bytes()); // isFixedPitch

    // name table (UTF-16BE Windows BMP records)
    let mut entries: Vec<(u16, Vec<u8>)> = Vec::new();
    let encode_utf16be = |s: &str| -> Vec<u8> {
        let mut bytes = Vec::with_capacity(s.len() * 2);
        for unit in s.encode_utf16() {
            bytes.extend_from_slice(&unit.to_be_bytes());
        }
        bytes
    };
    entries.push((1, encode_utf16be(legacy_family))); // FAMILY_NAME
    if let Some(typo) = typographic_family {
        entries.push((16, encode_utf16be(typo))); // TYPOGRAPHIC_FAMILY_NAME
    }
    let count = u16::try_from(entries.len()).expect("small entry count");
    let string_offset = 6u16 + count * 12u16;
    let mut name = Vec::new();
    name.extend_from_slice(&0u16.to_be_bytes()); // format 0
    name.extend_from_slice(&count.to_be_bytes());
    name.extend_from_slice(&string_offset.to_be_bytes());
    let mut string_storage = Vec::new();
    for (name_id, bytes) in &entries {
        let offset = u16::try_from(string_storage.len()).expect("small offset");
        let length = u16::try_from(bytes.len()).expect("small length");
        name.extend_from_slice(&3u16.to_be_bytes()); // platformID = Windows
        name.extend_from_slice(&1u16.to_be_bytes()); // encodingID = Unicode BMP
        name.extend_from_slice(&0x0409u16.to_be_bytes()); // languageID = en-US
        name.extend_from_slice(&name_id.to_be_bytes());
        name.extend_from_slice(&length.to_be_bytes());
        name.extend_from_slice(&offset.to_be_bytes());
        string_storage.extend_from_slice(bytes);
    }
    name.extend_from_slice(&string_storage);

    // Assemble sfnt with sorted tags: OS/2, head, maxp, name, post
    let tables: [([u8; 4], &[u8]); 5] = [
        (*b"OS/2", &os2),
        (*b"head", &head),
        (*b"maxp", &maxp),
        (*b"name", &name),
        (*b"post", &post),
    ];
    let num_tables = u16::try_from(tables.len()).expect("5 tables");
    let mut sfnt = Vec::new();
    sfnt.extend_from_slice(&0x0001_0000u32.to_be_bytes()); // sfntVersion
    sfnt.extend_from_slice(&num_tables.to_be_bytes());
    sfnt.extend_from_slice(&64u16.to_be_bytes()); // searchRange
    sfnt.extend_from_slice(&2u16.to_be_bytes()); // entrySelector
    sfnt.extend_from_slice(&16u16.to_be_bytes()); // rangeShift

    let mut next_offset = 12usize + tables.len() * 16;
    for (tag, body) in &tables {
        let len = u32::try_from(body.len()).expect("table length");
        let offset = u32::try_from(next_offset).expect("table offset");
        sfnt.extend_from_slice(tag);
        sfnt.extend_from_slice(&0u32.to_be_bytes()); // checksum
        sfnt.extend_from_slice(&offset.to_be_bytes());
        sfnt.extend_from_slice(&len.to_be_bytes());
        let padded = (body.len() + 3) & !3;
        next_offset += padded;
    }
    for (_, body) in &tables {
        sfnt.extend_from_slice(body);
        while sfnt.len() % 4 != 0 {
            sfnt.push(0);
        }
    }
    sfnt
}

#[test]
fn woff_tables_size_rejects_over_limit_and_comp_greater_than_orig() {
    let forged = forged_woff(4, u32::MAX);
    assert_eq!(woff_tables_size(&forged), Ok(Some(u64::from(u32::MAX))));

    let loader = FontLoader::new();
    let err = loader
        .unwrap_font_data(&forged)
        .expect_err("forged >128 MiB WOFF must fail");
    assert!(matches!(
        err,
        FontError::WoffTableSizeLimitExceeded {
            declared,
            limit: WoffLimits::DEFAULT_MAX_TABLE_BYTES,
        } if declared == u64::from(u32::MAX)
    ));

    // Configurable lower limit rejects smaller tables too.
    let tight_loader = FontLoader::new().with_limits(WoffLimits::new().with_max_table_bytes(512));
    let tight_err = tight_loader
        .unwrap_font_data(&forged_woff(4, 1024))
        .expect_err("table above custom 512-byte limit must fail");
    assert_eq!(
        tight_err,
        FontError::WoffTableSizeLimitExceeded {
            declared: 1024,
            limit: 512,
        }
    );

    // Shared-block expansion attack: compLength > origLength.
    let shared_block = forged_woff(8, 4);
    assert_eq!(
        woff_tables_size(&shared_block),
        Err(FontError::InvalidWoffTableLength {
            table_index: 0,
            compressed: 8,
            original: 4,
        })
    );

    // Truncated directory returns Ok(None) so downstream decoder reports format error.
    assert_eq!(woff_tables_size(&forged[..56]), Ok(None));
}

#[test]
fn woff_detection_gate_and_deduplication_behave_consistently() {
    assert!(is_woff(b"wOFF...."));
    assert!(is_woff(b"wOF2...."));
    assert!(!is_woff(b"\0\x01\0\0"));

    assert!(names_woff("https://cdn.example.com/inter.woff2?v=3#font"));
    assert!(names_woff("/assets/Mono.WOFF"));
    assert!(!names_woff("/assets/Mono.ttf"));

    // Without a decoder (as under `woff-gate` before lazy loading), WOFF returns DecoderUnavailable
    // while raw TrueType bytes pass straight through as Cow::Borrowed.
    let gated = FontLoader::new().without_decoder();
    assert!(!gated.has_decoder());
    assert_eq!(
        gated.unwrap_font_data(&forged_woff(4, 128)),
        Err(FontError::DecoderUnavailable)
    );
    let ttf = build_minimal_ttf("Inter", None, 400, false, false);
    assert!(matches!(gated.unwrap_font_data(&ttf), Ok(Cow::Borrowed(_))));

    // Deduplication keeps each unique font byte buffer once.
    let mut registry = Vec::new();
    assert!(keep_font_once(&mut registry, b"font-a"));
    assert!(!keep_font_once(&mut registry, b"font-a"));
    assert!(keep_font_once(&mut registry, b"font-b"));
    assert_eq!(registry.len(), 2);
}

#[cfg(feature = "woff")]
#[test]
fn woff2_forged_4gib_table_is_rejected() {
    let mut forged = Vec::new();
    forged.extend_from_slice(b"wOF2\0\x01\0\0");
    forged.extend_from_slice(&60u32.to_be_bytes());
    forged.extend_from_slice(&1u16.to_be_bytes());
    forged.extend_from_slice(&[0; 2]);
    forged.extend_from_slice(&u32::MAX.to_be_bytes());
    forged.extend_from_slice(&4u32.to_be_bytes());
    forged.extend_from_slice(&[0; 24]);
    forged.push(0); // cmap, untransformed
    forged.extend_from_slice(&[0x8f, 0xff, 0xff, 0xff, 0x7f]); // UIntBase128 4 GiB
    forged.extend_from_slice(&[0; 6]);
    assert_eq!(forged.len(), 60);

    let loader = FontLoader::new();
    assert!(loader.unwrap_font_data(&forged).is_err());
}

#[test]
fn skrifa_metadata_prefers_typographic_family_and_reads_weight_italic_monospace() {
    let with_typo = build_minimal_ttf("Inter Bold", Some("Inter"), 700, true, true);
    let meta = inspect_font_metadata(&with_typo).expect("valid minimal TTF");
    assert_eq!(meta.family, "Inter");
    assert_eq!(meta.weight.default, 700.0);
    assert!(meta.italic);
    assert!(meta.monospace);
    assert!(!meta.is_variable);
    assert_eq!(meta.glyph_count, 42);

    let legacy_only = build_minimal_ttf("LegacyMono", None, 400, false, false);
    assert_eq!(parse_font_family(&legacy_only).as_deref(), Ok("LegacyMono"));
    let legacy_meta = inspect_font_metadata(&legacy_only).expect("valid legacy TTF");
    assert!(!legacy_meta.italic);
    assert!(!legacy_meta.monospace);
    assert_eq!(legacy_meta.weight.default, 400.0);

    assert!(matches!(
        inspect_font_metadata(b"not a font"),
        Err(FontError::InvalidFont(_))
    ));
}

#[test]
fn emoji_presentation_and_italic_run_splitting_preserve_clusters() {
    assert!(is_emoji_presentation("😀"));
    assert!(is_emoji_presentation("👩‍💻"));
    assert!(is_emoji_presentation("👍🏽"));
    assert!(is_emoji_presentation("🇨🇳"));
    assert!(is_emoji_presentation("#️⃣"));
    assert!(is_emoji_presentation("❤️"));

    assert!(!is_emoji_presentation("A"));
    assert!(!is_emoji_presentation("©"));
    assert!(!is_emoji_presentation("❤"));
    assert!(!is_emoji_presentation("☺"));
    assert!(!is_emoji_presentation("😀\u{FE0E}"));

    assert_eq!(
        split_italic_runs("斜体 abc 😀😀 end", true),
        vec![
            StyledTextRun {
                text: "斜体 abc ",
                italic: true,
            },
            StyledTextRun {
                text: "😀😀",
                italic: false,
            },
            StyledTextRun {
                text: " end",
                italic: true,
            },
        ]
    );
    assert_eq!(
        split_italic_runs("👩‍💻👍🏽🇨🇳#️⃣❤️", true),
        vec![StyledTextRun {
            text: "👩‍💻👍🏽🇨🇳#️⃣❤️",
            italic: false,
        }]
    );
    assert_eq!(
        split_italic_runs("© ❤ ☺ 😀\u{FE0E}", true),
        vec![StyledTextRun {
            text: "© ❤ ☺ 😀\u{FE0E}",
            italic: true,
        }]
    );
    assert_eq!(
        split_italic_runs("a😀b", false),
        vec![StyledTextRun {
            text: "a😀b",
            italic: false,
        }]
    );
}

#[test]
fn trailing_whitespace_measurement_preserves_trailing_spaces() {
    // Simulate a layout engine that trims trailing whitespace.
    let trimming_engine = |s: &str| {
        let count = u16::try_from(s.trim_end().chars().count()).expect("short test string");
        f32::from(count) * 8.0
    };
    assert_eq!(trimming_engine("ab  "), 16.0);
    assert_eq!(measure_with_trailing_whitespace("ab  ", trimming_engine), 32.0);
    assert_eq!(measure_with_trailing_whitespace("   ", trimming_engine), 24.0);
    assert_eq!(measure_with_trailing_whitespace("", trimming_engine), 0.0);
}
