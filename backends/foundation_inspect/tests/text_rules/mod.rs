//! Tests for Story 04 text, cadence, theater phrase, and container structure rules.
#![allow(
    clippy::assert_is_empty,
    reason = "Test assertions check empty collections directly"
)]

use foundation_inspect::shared::{
    evaluate, BodyCopy, ContainerObservation, DescendantTextSpot, RuleSettings, Severity, Snapshot,
    Status, TextContainer, SNAPSHOT_VERSION,
};
use foundation_inspect::source::{observe_html, observe_svg, SourceScanLimits};

fn body_snapshot(surface: &str, text: Option<&str>) -> Snapshot {
    Snapshot {
        version: SNAPSHOT_VERSION,
        surface: surface.into(),
        target: "index.html".into(),
        document: None,
        headings: None,
        body_copy: text.map(|value| BodyCopy {
            text: value.into(),
            separator_count: 0,
            separator_limits: Vec::new(),
            truncated_reason: None,
        }),
        containers: None,
        typography: None,
        geometry: None,
        paint: None,
        notes: Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// 1. marketing-buzzword
// ---------------------------------------------------------------------------

#[test]
fn marketing_buzzword_flags_matches_with_list_order_tie_break() {
    // "drive growth" is later in the closed list than "seamless experience".
    // Even though "drive growth" appears first in the text, "seamless experience"
    // must supply `firstSample` per list-order tie-break.
    let snapshot = body_snapshot(
        "html",
        Some("Teams drive growth daily with a Seamless Experience for every release."),
    );
    let result = evaluate("marketing-buzzword", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::Fail);
    assert_eq!(result.severity, Severity::Warning);
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].values["count"], 2);
    let sample = result.findings[0].values["firstSample"]
        .as_str()
        .expect("sample string");
    assert!(sample.contains("Seamless Experience"));
    assert!(!result.findings[0].advisory);
}

#[test]
fn marketing_buzzword_boundary_one_match_fails_and_zero_passes() {
    let one = body_snapshot(
        "server",
        Some("Secure Storage Enterprise-grade security for you."),
    );
    let one_res = evaluate("marketing-buzzword", &one, &RuleSettings::default());
    assert_eq!(one_res.status, Status::Fail);
    assert_eq!(one_res.findings[0].values["count"], 1);
    assert_eq!(
        one_res.findings[0].snippet.as_deref(),
        Some("1 buzzword phrase: \"ure Storage Enterprise-grade security fo\"")
    );

    let clear = body_snapshot(
        "browser",
        Some("Share a file with one link. The app keeps a copy on your machine."),
    );
    let clear_res = evaluate("marketing-buzzword", &clear, &RuleSettings::default());
    assert_eq!(clear_res.status, Status::Pass);
    assert!(clear_res.findings.is_empty());
}

#[test]
fn marketing_buzzword_missing_evidence_and_inapplicable_surface() {
    let missing = body_snapshot("html", None);
    let missing_res = evaluate("marketing-buzzword", &missing, &RuleSettings::default());
    assert_eq!(missing_res.status, Status::Unknown);
    assert!(missing_res.findings.is_empty());

    let mut truncated = body_snapshot("html", Some("Clean text"));
    truncated.body_copy.as_mut().expect("copy").truncated_reason =
        Some("Body text cap reached.".into());
    let trunc_res = evaluate("marketing-buzzword", &truncated, &RuleSettings::default());
    assert_eq!(trunc_res.status, Status::Unknown);

    let unsupported = body_snapshot("cli", Some("Enterprise-grade"));
    let na_res = evaluate("marketing-buzzword", &unsupported, &RuleSettings::default());
    assert_eq!(na_res.status, Status::NotApplicable);
}

// ---------------------------------------------------------------------------
// 2. aphoristic-cadence
// ---------------------------------------------------------------------------

#[test]
fn aphoristic_cadence_flags_three_constructions_with_pattern_a_sample_priority() {
    // Two Pattern B matches appear before one Pattern A match.
    // Total is 3 (fails), and Pattern A must supply `firstSample`.
    let text = concat!(
        "Ship weekly. No ceremony. ",
        "Review daily. Just the work. ",
        "Not a feature. A platform.",
    );
    let snapshot = body_snapshot("server", Some(text));
    let result = evaluate("aphoristic-cadence", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::Fail);
    assert_eq!(result.severity, Severity::Warning);
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].values["count"], 3);
    assert_eq!(result.findings[0].values["contrastCount"], 1);
    assert_eq!(result.findings[0].values["rebuttalCount"], 2);
    assert_eq!(
        result.findings[0].values["firstSample"],
        "Not a feature. A platform."
    );
}

#[test]
fn aphoristic_cadence_boundary_two_passes_and_plain_prose_passes() {
    let two = body_snapshot(
        "html",
        Some("Not a feature. A platform. Ship weekly. No ceremony."),
    );
    let two_res = evaluate("aphoristic-cadence", &two, &RuleSettings::default());
    assert_eq!(two_res.status, Status::Pass);
    assert!(two_res.findings.is_empty());

    let plain = body_snapshot(
        "svg",
        Some("The app syncs files between two machines. A change on one shows on the other."),
    );
    let plain_res = evaluate("aphoristic-cadence", &plain, &RuleSettings::default());
    assert_eq!(plain_res.status, Status::Pass);
    assert!(plain_res.findings.is_empty());
}

#[test]
fn aphoristic_cadence_missing_evidence_and_inapplicable_surface() {
    let missing = body_snapshot("browser", None);
    let missing_res = evaluate("aphoristic-cadence", &missing, &RuleSettings::default());
    assert_eq!(missing_res.status, Status::Unknown);

    let unsupported = body_snapshot("terminal", Some("Not a a. B."));
    let na_res = evaluate("aphoristic-cadence", &unsupported, &RuleSettings::default());
    assert_eq!(na_res.status, Status::NotApplicable);
}

// ---------------------------------------------------------------------------
// 3. theater-slop-phrase
// ---------------------------------------------------------------------------

#[test]
fn theater_slop_phrase_advises_on_first_closed_list_head_word() {
    let text = "The official theater opens soon. Security theater hides real controls. Compliance theater also fails.";
    let snapshot = body_snapshot("html", Some(text));
    let result = evaluate("theater-slop-phrase", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::Advisory);
    assert_eq!(result.severity, Severity::Advisory);
    assert_eq!(result.findings.len(), 1);
    assert!(result.findings[0].advisory);
    assert_eq!(result.findings[0].values["head"], "security");
    assert_eq!(result.findings[0].values["phrase"], "Security theater");
    assert_eq!(
        result.findings[0].snippet.as_deref(),
        Some("\"Security theater\"")
    );
}

#[test]
fn theater_slop_phrase_passes_literal_and_unlisted_head_words() {
    let snapshot = body_snapshot(
        "svg",
        Some("The official theater of the ballet company opens in the spring. Movie theater tickets sell out."),
    );
    let result = evaluate("theater-slop-phrase", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::Pass);
    assert!(result.findings.is_empty());
}

#[test]
fn theater_slop_phrase_missing_evidence_and_inapplicable_surface() {
    let missing = body_snapshot("html", None);
    let missing_res = evaluate("theater-slop-phrase", &missing, &RuleSettings::default());
    assert_eq!(missing_res.status, Status::Unknown);

    let unsupported = body_snapshot("cli", Some("security theater"));
    let na_res = evaluate(
        "theater-slop-phrase",
        &unsupported,
        &RuleSettings::default(),
    );
    assert_eq!(na_res.status, Status::NotApplicable);
}

// ---------------------------------------------------------------------------
// 4. repeated-container-text
// ---------------------------------------------------------------------------

#[test]
fn repeated_container_text_flags_three_distinct_spots_from_static_html() {
    let html = concat!(
        "<div class=\"card css-a1b2c3\" style=\"border: 1px solid #e2e8f0; border-radius: 12px;\">\n",
        "  <div class=\"header hash-9f0a\"><span>Learn more</span></div>\n",
        "  <div class=\"body\"><p>Learn more</p></div>\n",
        "  <div class=\"footer\"><a>Learn more</a></div>\n",
        "</div>\n",
    );
    let snapshot =
        observe_html("cards.html", html, SourceScanLimits::default()).expect("observe static HTML");
    let result = evaluate(
        "repeated-container-text",
        &snapshot,
        &RuleSettings::default(),
    );
    assert_eq!(result.status, Status::Fail);
    assert_eq!(result.severity, Severity::Warning);
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].selector.as_deref(), Some(".card"));
    assert_eq!(result.findings[0].line, 1);
    assert_eq!(result.findings[0].values["text"], "Learn more");
    assert_eq!(result.findings[0].values["occurrences"], 3);
    assert_eq!(result.findings[0].values["distinctSignatures"], 3);
}

#[test]
fn repeated_container_text_boundary_two_distinct_signatures_passes() {
    // Generated hash suffixes strip to identical signatures for two spots,
    // leaving only 2 distinct signatures -> must Pass.
    let html = concat!(
        "<div class=\"card\" style=\"border: 1px solid #e2e8f0; border-radius: 12px;\">",
        "  <div class=\"row hash-1a2b\"><span>Learn more</span></div>",
        "  <div class=\"row hash-3c4d\"><span>Learn more</span></div>",
        "  <div class=\"footer\"><a>Learn more</a></div>",
        "</div>",
    );
    let snapshot = observe_html("two-sigs.html", html, SourceScanLimits::default())
        .expect("observe static HTML");
    let result = evaluate(
        "repeated-container-text",
        &snapshot,
        &RuleSettings::default(),
    );
    assert_eq!(result.status, Status::Pass);
    assert!(result.findings.is_empty());
}

#[test]
fn repeated_container_text_ignores_hidden_slides_skip_regions_and_oversized_cards() {
    let snapshot = Snapshot {
        version: SNAPSHOT_VERSION,
        surface: "browser".into(),
        target: "carousel.html".into(),
        document: Some("doc-1".into()),
        headings: None,
        body_copy: None,
        containers: Some(ContainerObservation {
            containers: vec![
                // Hidden carousel slides leave only 1 visible spot -> Pass.
                TextContainer {
                    tag: "div".into(),
                    selector: ".carousel".into(),
                    is_card_like: true,
                    visible: true,
                    under_skip_region: false,
                    descendant_count: 6,
                    line: None,
                    spots: vec![
                        DescendantTextSpot {
                            text: "Buy now".into(),
                            signature: "div.slide-a>a".into(),
                            visible: true,
                            under_skip_region: false,
                            is_icon: false,
                        },
                        DescendantTextSpot {
                            text: "Buy now".into(),
                            signature: "div.slide-b>a".into(),
                            visible: false,
                            under_skip_region: false,
                            is_icon: false,
                        },
                        DescendantTextSpot {
                            text: "Buy now".into(),
                            signature: "div.slide-c>a".into(),
                            visible: false,
                            under_skip_region: false,
                            is_icon: false,
                        },
                    ],
                },
                // Container exceeding 250 descendants -> Skipped.
                TextContainer {
                    tag: "section".into(),
                    selector: ".huge".into(),
                    is_card_like: true,
                    visible: true,
                    under_skip_region: false,
                    descendant_count: 251,
                    line: None,
                    spots: vec![
                        DescendantTextSpot {
                            text: "Repeat".into(),
                            signature: "div.a>span".into(),
                            visible: true,
                            under_skip_region: false,
                            is_icon: false,
                        },
                        DescendantTextSpot {
                            text: "Repeat".into(),
                            signature: "div.b>p".into(),
                            visible: true,
                            under_skip_region: false,
                            is_icon: false,
                        },
                        DescendantTextSpot {
                            text: "Repeat".into(),
                            signature: "div.c>a".into(),
                            visible: true,
                            under_skip_region: false,
                            is_icon: false,
                        },
                    ],
                },
            ],
            truncated_reason: None,
        }),
        typography: None,
        geometry: None,
        paint: None,
        notes: Vec::new(),
    };
    let result = evaluate(
        "repeated-container-text",
        &snapshot,
        &RuleSettings::default(),
    );
    assert_eq!(result.status, Status::Pass);
    assert!(result.findings.is_empty());
}

#[test]
fn repeated_container_text_missing_evidence_and_inapplicable_surfaces() {
    let missing = body_snapshot("html", Some("No container observation"));
    let missing_res = evaluate(
        "repeated-container-text",
        &missing,
        &RuleSettings::default(),
    );
    assert_eq!(missing_res.status, Status::Unknown);

    let truncated = observe_html(
        "truncated.html",
        "<div><span>A</span><span>B</span><span>C</span></div>",
        SourceScanLimits::default().with_max_elements(2),
    )
    .expect("observe static HTML");
    let trunc_res = evaluate(
        "repeated-container-text",
        &truncated,
        &RuleSettings::default(),
    );
    assert_eq!(trunc_res.status, Status::Unknown);
    assert!(trunc_res
        .notes
        .iter()
        .any(|note| note.contains("max_elements")));

    let svg = observe_svg(
        "chart.svg",
        "<svg><text>Label</text></svg>",
        SourceScanLimits::default(),
    )
    .expect("observe static SVG");
    let svg_res = evaluate("repeated-container-text", &svg, &RuleSettings::default());
    assert_eq!(svg_res.status, Status::NotApplicable);

    let native = body_snapshot("ios", None);
    let native_res = evaluate("repeated-container-text", &native, &RuleSettings::default());
    assert_eq!(native_res.status, Status::NotApplicable);
}
