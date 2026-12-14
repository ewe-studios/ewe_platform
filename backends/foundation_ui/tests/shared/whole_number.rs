use foundation_ui::shared::whole_number::{WholeNumberError, WholeNumberFormat};

#[test]
fn accepts_grouping_and_digits_for_the_selected_format() {
    let english = WholeNumberFormat::new(&[','], '0');
    let french = WholeNumberFormat::new(&['\u{202f}', '\u{00a0}'], '0');
    let arabic = WholeNumberFormat::new(&['\u{066c}'], '٠');
    assert_eq!(english.parse(" 1,250 ", 1..=2_000), Ok(1_250));
    assert_eq!(french.parse("1\u{202f}250", 1..=2_000), Ok(1_250));
    assert_eq!(french.parse("1\u{00a0}250", 1..=2_000), Ok(1_250));
    assert_eq!(arabic.parse("١٬٢٥٠", 1..=2_000), Ok(1_250));
    assert_eq!(arabic.parse("1250", 1..=2_000), Ok(1_250));
    assert_eq!(english.parse("2,000", 1..=2_000), Ok(2_000));
    assert_eq!(english.parse("1", 1..=2_000), Ok(1));
}

#[test]
fn rejects_extra_text_malformed_groups_and_out_of_range_values() {
    let english = WholeNumberFormat::new(&[','], '0');
    for invalid in ["", " ", "4 photos", "12,34", "1,,234", "1234,567", "1,234,"] {
        assert_eq!(
            english.parse(invalid, 1..=2_000),
            Err(WholeNumberError::InvalidFormat),
            "{invalid:?}"
        );
    }
    let french = WholeNumberFormat::new(&['\u{202f}', '\u{00a0}'], '0');
    for invalid in ["1,250", "1\u{202f}", "1\u{202f}234\u{00a0}567"] {
        assert_eq!(
            french.parse(invalid, 1..=2_000),
            Err(WholeNumberError::InvalidFormat),
            "{invalid:?}"
        );
    }
    for invalid in ["0", "2,001", "18446744073709551616"] {
        assert_eq!(
            english.parse(invalid, 1..=2_000),
            Err(WholeNumberError::OutOfRange),
            "{invalid:?}"
        );
    }
}
