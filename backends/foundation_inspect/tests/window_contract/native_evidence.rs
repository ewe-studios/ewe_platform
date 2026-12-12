#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use std::collections::BTreeMap;

use foundation_inspect::{
    shared::{RuleSettings, SNAPSHOT_VERSION, Status, evaluate},
    window::{
        Capture, CaptureScope, CoordinateSpace, Fact, ReportedElement, Unavailable, WindowFacts,
        WindowReport, WindowSource,
    },
};

#[test]
fn keeps_missing_bounds_separate_from_missing_elements_and_heading_semantics() {
    let report = WindowReport {
        window: "one".into(),
        elements: BTreeMap::from([(
            "title".into(),
            ReportedElement {
                text: "Account heading".into(),
                bounds: None,
            },
        )]),
    };
    let facts = WindowFacts::from_report(
        WindowSource::Ios,
        "accounts",
        CoordinateSpace::ScreenPoints,
        report,
        &["title", "status"],
        None,
    );

    assert_eq!(facts.version, SNAPSHOT_VERSION);
    assert_eq!(
        facts.elements["title"].text,
        Fact::Measured("Account heading".into())
    );
    assert_eq!(
        facts.elements["title"].bounds,
        Fact::Unknown(Unavailable::BoundsNotReported)
    );
    assert_eq!(
        facts.elements["status"].text,
        Fact::Unknown(Unavailable::ElementNotReported)
    );
    assert_eq!(
        facts.capture,
        Fact::Unknown(Unavailable::CaptureNotRequested)
    );
    assert_eq!(
        facts.headings,
        Fact::Unknown(Unavailable::HeadingLevelsNotReported)
    );
    let snapshot = facts.rule_snapshot();
    assert_eq!(snapshot.document.as_deref(), Some("one"));
    for rule in ["skipped-heading", "em-dash-overuse"] {
        let result = evaluate(rule, &snapshot, &RuleSettings::default());
        assert_eq!(result.status, Status::Unknown);
        assert!(result.findings.is_empty());
    }
}

#[test]
fn reads_capture_dimensions_and_rejects_an_invalid_header() {
    let png_header = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x00\x20\x00\x00\x00\x10";
    assert_eq!(
        Capture::read_png_header(png_header.as_slice(), CaptureScope::FullDisplay).unwrap(),
        Capture {
            scope: CaptureScope::FullDisplay,
            width: 32,
            height: 16
        },
    );
    let mut invalid = *png_header;
    invalid[0] = 0;
    assert!(Capture::read_png_header(invalid.as_slice(), CaptureScope::FullDisplay).is_err());
}
