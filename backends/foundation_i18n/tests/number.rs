use foundation_i18n::{NumberError, NumberFormat};

#[test]
fn resolves_bcp47_tags_and_base_language_fallbacks() {
    let english = NumberFormat::for_locale("en");
    assert_eq!(english, NumberFormat::for_locale("en-US"));
    assert_eq!(english, NumberFormat::for_locale("EN_gb"));
    assert_eq!(english, NumberFormat::for_locale("zh"));
    assert_eq!(english, NumberFormat::for_locale("zh-Hant-TW"));
    assert_eq!(english, NumberFormat::for_locale("ja"));
    assert_eq!(english.grouping_separators(), &[',']);
    assert_eq!(english.zero_digit(), '0');
    assert_eq!(english.decimal_separator(), Some('.'));

    let french = NumberFormat::for_locale("fr");
    assert_eq!(french, NumberFormat::for_locale("fr-CA"));
    assert_eq!(french.grouping_separators(), &['\u{202f}', '\u{00a0}']);
    assert_eq!(french.zero_digit(), '0');
    assert_eq!(french.decimal_separator(), Some(','));

    for tag in ["de", "de-DE", "es", "es-MX", "it", "pt", "pt-BR"] {
        let format = NumberFormat::for_locale(tag);
        assert_eq!(format.grouping_separators(), &['.'], "{tag}");
        assert_eq!(format.zero_digit(), '0', "{tag}");
        assert_eq!(format.decimal_separator(), Some(','), "{tag}");
    }

    let arabic = NumberFormat::for_locale("ar");
    assert_eq!(arabic, NumberFormat::for_locale("ar-EG"));
    assert_eq!(arabic.grouping_separators(), &['\u{066c}']);
    assert_eq!(arabic.zero_digit(), '٠');
    assert_eq!(arabic.decimal_separator(), Some('\u{066b}'));

    let persian = NumberFormat::for_locale("fa");
    assert_eq!(persian, NumberFormat::for_locale("fa-IR"));
    assert_eq!(persian.grouping_separators(), &['\u{066c}']);
    assert_eq!(persian.zero_digit(), '۰');
    assert_eq!(persian.decimal_separator(), Some('\u{066b}'));

    let hindi = NumberFormat::for_locale("hi");
    assert_eq!(hindi, NumberFormat::for_locale("hi-IN"));
    assert_eq!(hindi.grouping_separators(), &[',']);
    assert_eq!(hindi.zero_digit(), '०');
    assert_eq!(hindi.decimal_separator(), Some('.'));

    for tag in ["", "ko", "unknown-Tag"] {
        let fallback = NumberFormat::for_locale(tag);
        assert_eq!(fallback, english, "{tag}");
    }
}

#[test]
fn parses_locale_and_ascii_digits_with_grouping_and_whitespace() {
    let english = NumberFormat::for_locale("en-US");
    assert_eq!(english.parse_u64(" 1,250 ", 1..=2_000), Ok(1_250));
    assert_eq!(english.parse_u64("2,000", 1..=2_000), Ok(2_000));
    assert_eq!(english.parse_u64("1", 1..=2_000), Ok(1));
    assert_eq!(english.parse_u64("0", 0..=2_000), Ok(0));
    assert_eq!(
        english.parse_u64("18,446,744,073,709,551,615", 0..=u64::MAX),
        Ok(u64::MAX)
    );

    let french = NumberFormat::for_locale("fr-CA");
    assert_eq!(french.parse_u64("1\u{202f}250", 1..=2_000), Ok(1_250));
    assert_eq!(french.parse_u64(" 1\u{00a0}250 ", 1..=2_000), Ok(1_250));

    let german = NumberFormat::for_locale("de");
    assert_eq!(german.parse_u64("1.250", 1..=2_000), Ok(1_250));

    let arabic = NumberFormat::for_locale("ar-EG");
    assert_eq!(arabic.parse_u64("١٬٢٥٠", 1..=2_000), Ok(1_250));
    assert_eq!(arabic.parse_u64("1250", 1..=2_000), Ok(1_250));
    assert_eq!(arabic.parse_u64("1٬250", 1..=2_000), Ok(1_250));

    let persian = NumberFormat::for_locale("fa");
    assert_eq!(persian.parse_u64("۱٬۲۵۰", 1..=2_000), Ok(1_250));
    assert_eq!(persian.parse_u64("1250", 1..=2_000), Ok(1_250));

    let hindi = NumberFormat::for_locale("hi");
    assert_eq!(hindi.parse_u64("१,२५०", 1..=2_000), Ok(1_250));
    assert_eq!(hindi.parse_u64("1,250", 1..=2_000), Ok(1_250));
}

#[test]
fn rejects_empty_invalid_and_out_of_range_inputs() {
    let english = NumberFormat::for_locale("en");
    for empty in ["", " ", "\t\n"] {
        assert_eq!(
            english.parse_u64(empty, 1..=2_000),
            Err(NumberError::Empty),
            "{empty:?}"
        );
    }
    for invalid in [
        "4 photos",
        "-5",
        "+5",
        "12.5",
        "12,34",
        "1,,234",
        "1234,567",
        "1,234,",
        ",234",
        "١٢٥٠",
    ] {
        assert_eq!(
            english.parse_u64(invalid, 1..=2_000),
            Err(NumberError::Invalid),
            "{invalid:?}"
        );
    }
    for out_of_range in ["0", "2,001", "18446744073709551616"] {
        assert_eq!(
            english.parse_u64(out_of_range, 1..=2_000),
            Err(NumberError::OutOfRange),
            "{out_of_range:?}"
        );
    }

    let french = NumberFormat::for_locale("fr");
    for invalid in ["1,250", "1\u{202f}", "\u{202f}", "1\u{202f}234\u{00a0}567"] {
        assert_eq!(
            french.parse_u64(invalid, 1..=2_000),
            Err(NumberError::Invalid),
            "{invalid:?}"
        );
    }

    let german = NumberFormat::for_locale("de");
    assert_eq!(german.parse_u64("1,250", 1..=2_000), Err(NumberError::Invalid));
    assert_eq!(german.parse_u64("1.25", 1..=2_000), Err(NumberError::Invalid));

    let arabic = NumberFormat::for_locale("ar");
    assert_eq!(arabic.parse_u64("۱٬۲۵۰", 1..=2_000), Err(NumberError::Invalid));
}

#[test]
fn formats_grouped_and_plain_whole_numbers_per_locale() {
    let english = NumberFormat::for_locale("en");
    assert_eq!(english.format_u64(0), "0");
    assert_eq!(english.format_u64(999), "999");
    assert_eq!(english.format_u64(1_250), "1,250");
    assert_eq!(english.format_u64(1_234_567), "1,234,567");
    assert_eq!(english.format_u64_plain(0), "0");
    assert_eq!(english.format_u64_plain(1_250), "1250");

    let french = NumberFormat::for_locale("fr");
    assert_eq!(french.format_u64(1_250), "1\u{202f}250");
    assert_eq!(french.format_u64_plain(1_250), "1250");

    let german = NumberFormat::for_locale("de");
    assert_eq!(german.format_u64(1_250), "1.250");
    assert_eq!(german.format_u64_plain(1_250), "1250");

    let arabic = NumberFormat::for_locale("ar-EG");
    assert_eq!(arabic.format_u64(0), "٠");
    assert_eq!(arabic.format_u64(1_250), "١٬٢٥٠");
    assert_eq!(arabic.format_u64_plain(1_250), "١٢٥٠");

    let persian = NumberFormat::for_locale("fa");
    assert_eq!(persian.format_u64(0), "۰");
    assert_eq!(persian.format_u64(1_250), "۱٬۲۵۰");
    assert_eq!(persian.format_u64_plain(1_250), "۱۲۵۰");

    let hindi = NumberFormat::for_locale("hi");
    assert_eq!(hindi.format_u64(0), "०");
    assert_eq!(hindi.format_u64(1_250), "१,२५०");
    assert_eq!(hindi.format_u64_plain(1_250), "१२५०");

    let ungrouped = NumberFormat::new(&[], '0', None);
    assert_eq!(ungrouped.format_u64(1_250), "1250");
    assert_eq!(ungrouped.format_u64_plain(1_250), "1250");
}
