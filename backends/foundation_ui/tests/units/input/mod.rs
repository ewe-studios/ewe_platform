use foundation_ui::shared::input_format::InputFormat;

#[test]
fn decimal_format_preserves_signs_and_precision() {
    let format = InputFormat::Decimal { fraction_digits: 3 };
    for (typed, shown) in [
        ("", ""),
        ("+", "+"),
        ("-1.", "-1."),
        ("-2345.00", "-2,345.00"),
        ("+1234567.123", "+1,234,567.123"),
    ] {
        assert_eq!(format.display(typed).as_deref(), Some(shown));
    }
    for invalid in ["--1", "3-4", "0.1234", "0..5", "2kg"] {
        assert!(format.display(invalid).is_none(), "{invalid}");
    }
}

#[test]
fn pattern_format_preserves_partial_code_groups() {
    let code = InputFormat::Pattern("AAA-###-AAA");
    for (typed, shown) in [
        ("xy", "xy"),
        ("xyz", "xyz"),
        ("xyz1b2", "xyz-1b2"),
        ("xyz1b2abc", "xyz-1b2-abc"),
    ] {
        assert_eq!(code.display(typed).as_deref(), Some(shown));
    }
    for invalid in ["2", "xy2", "xyz12.", "xyz1b2abcx"] {
        assert!(code.display(invalid).is_none(), "{invalid}");
    }
}
