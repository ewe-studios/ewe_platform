//! Static HTML and SVG source observation tests.
#![allow(
    clippy::assert_is_empty,
    reason = "Test assertions check empty collections directly"
)]

use foundation_inspect::shared::{evaluate, RuleSettings, SeparatorLimit, Severity, Status};
use foundation_inspect::source::{
    decode_html_entities, observe_file, observe_html, observe_svg, SourceError, SourceScanLimits,
    SourceSurface,
};

#[test]
fn decodes_common_named_and_numeric_html_entities() {
    let raw = "A &mdash; B &#8212; C &#x2014; D &ndash; E &amp; &lt;tag&gt; &quot;q&quot; &#39;s&#39; &nbsp;end";
    let decoded = decode_html_entities(raw);
    assert_eq!(decoded, "A — B — C — D – E & <tag> \"q\" 's' \u{00a0}end");
}

#[test]
fn rejects_zero_scan_limits_and_empty_target() {
    let err = observe_html("", "<p>Hello</p>", SourceScanLimits::default()).unwrap_err();
    assert!(matches!(err, SourceError::EmptyTarget));

    let err = observe_html(
        "index.html",
        "<p>Hello</p>",
        SourceScanLimits::default().with_max_separator_list_items(0),
    )
    .unwrap_err();
    assert!(matches!(
        err,
        SourceError::InvalidLimit("max_separator_list_items")
    ));

    let err = observe_html(
        "index.html",
        "<p>Hello</p>",
        SourceScanLimits::default().with_max_body_text_utf16(0),
    )
    .unwrap_err();
    assert!(matches!(
        err,
        SourceError::InvalidLimit("max_body_text_utf16")
    ));
}

#[test]
fn captures_headings_with_offsets_footer_identity_and_skips_mockups() {
    let html = concat!(
        "<!DOCTYPE html>\n",
        "<html><body>\n",
        "<!-- <h1>Comment heading</h1> -->\n",
        "<script>const x = '<h3>Script heading</h3>';</script>\n",
        "<style>/* <h4>Style heading</h4> */</style>\n",
        "<h1>Main title</h1>\n",
        "<section inert><h4>Inert mockup heading</h4></section>\n",
        "<div aria-hidden=\"true\"><h5>Hidden mockup heading</h5></div>\n",
        "<h3>Skipped jump</h3>\n",
        "<h2>Downward step</h2>\n",
        "<footer id=\"site-footer\">\n",
        "  <h4>Footer entry</h4>\n",
        "  <h6>Footer second skip</h6>\n",
        "</footer>\n",
        "</body></html>\n",
    );

    let snapshot = observe_html("article.html", html, SourceScanLimits::default())
        .expect("observe static HTML");
    assert_eq!(snapshot.surface, "html");
    assert_eq!(snapshot.target, "article.html");

    let headings = snapshot.headings.as_ref().expect("HTML headings present");
    assert_eq!(headings.len(), 5);
    assert_eq!(headings[0].level, 1);
    assert_eq!(headings[0].text, "Main title");
    assert_eq!(headings[0].line, Some(6));
    assert_eq!(headings[0].source_offset, html.find("<h1>Main title</h1>"));
    assert_eq!(headings[0].footer, None);

    assert_eq!(headings[1].level, 3);
    assert_eq!(headings[1].text, "Skipped jump");
    assert_eq!(headings[1].line, Some(9));
    assert_eq!(
        headings[1].source_offset,
        html.find("<h3>Skipped jump</h3>")
    );

    assert_eq!(headings[2].level, 2);
    assert_eq!(headings[2].footer, None);

    assert_eq!(headings[3].level, 4);
    assert_eq!(headings[3].footer.as_deref(), Some("footer#site-footer"));
    assert_eq!(headings[4].level, 6);
    assert_eq!(headings[4].footer.as_deref(), Some("footer#site-footer"));

    // Evaluate skipped-heading: h1->h3 fails, h3->h2 passes, h2->h4 into footer passes, h4->h6 in same footer fails.
    let result = evaluate("skipped-heading", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::Fail);
    assert_eq!(result.severity, Severity::Warning);
    assert_eq!(result.findings.len(), 2);
    assert_eq!(result.findings[0].line, 9);
    assert_eq!(result.findings[0].values["prevLevel"], 1);
    assert_eq!(result.findings[0].values["level"], 3);
    assert_eq!(result.findings[1].line, 13);
    assert_eq!(result.findings[1].values["prevLevel"], 4);
    assert_eq!(result.findings[1].values["level"], 6);

    // Replay parity from serialized JSON snapshot.
    let serialized = serde_json::to_string(&snapshot).expect("serialize snapshot");
    let replayed: foundation_inspect::shared::Snapshot =
        serde_json::from_str(&serialized).expect("deserialize snapshot");
    let replay_result = evaluate("skipped-heading", &replayed, &RuleSettings::default());
    assert_eq!(result, replay_result);
}

#[test]
fn svg_source_marks_skipped_heading_not_applicable() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\"><text>Diagram label</text></svg>";
    let snapshot =
        observe_svg("diagram.svg", svg, SourceScanLimits::default()).expect("observe static SVG");
    assert_eq!(snapshot.surface, "svg");
    assert!(snapshot.headings.is_none());

    let result = evaluate("skipped-heading", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::NotApplicable);
    assert!(result.findings.is_empty());
    assert!(!result.notes.is_empty());
}

#[test]
fn em_dash_static_observation_decodes_entities_and_excludes_select_and_table_cells() {
    let html = concat!(
        "<html><body>",
        "<select><option>Choice &mdash; one</option><option>Choice &mdash; two</option></select>",
        "<table><tr><td>&mdash;</td><td>&#8212;</td><td>&#x2014;</td></tr></table>",
        "<p>One &mdash; two &#8212; three &#x2014; four &mdash; five &#8212; six &#x2014; seven &mdash; eight &#8212; nine.</p>",
        "<p>Horizontal rule ---- does not count.</p>",
        "</body></html>",
    );

    let snapshot =
        observe_html("essay.html", html, SourceScanLimits::default()).expect("observe static HTML");
    let result = evaluate("em-dash-overuse", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::Advisory);
    assert_eq!(result.severity, Severity::Advisory);
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].values["count"], 8);
}

#[test]
fn em_dash_static_observation_subtracts_qualifying_list_separators() {
    let html = concat!(
        "<html><body>",
        "<p>Prose one &mdash; two &mdash; three &mdash; four &mdash; five &mdash; six &mdash; seven.</p>",
        "<ul>",
        "  <li><strong>Speed</strong> &mdash; compiles quickly on local disks.</li>",
        "  <li><strong>Safety</strong> &mdash; checks bounds before reading.</li>",
        "</ul>",
        "</body></html>",
    );

    let snapshot =
        observe_html("list.html", html, SourceScanLimits::default()).expect("observe static HTML");
    let copy = snapshot.body_copy.as_ref().expect("body copy present");
    assert_eq!(copy.separator_count, 2);
    assert!(copy.separator_limits.is_empty());

    // 9 total dashes minus 2 qualifying list separators = 7 < 8 floor -> Pass.
    let result = evaluate("em-dash-overuse", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::Pass);
    assert!(result.findings.is_empty());
}

#[test]
fn em_dash_returns_unknown_when_separator_or_body_limit_stops_scan() {
    let html = concat!(
        "<html><body><ul>",
        "<li>One &mdash; first</li>",
        "<li>Two &mdash; second</li>",
        "<li>Three &mdash; third</li>",
        "</ul></body></html>",
    );

    let snapshot = observe_html(
        "capped-list.html",
        html,
        SourceScanLimits::default().with_max_separator_list_items(2),
    )
    .expect("observe static HTML");
    let copy = snapshot.body_copy.as_ref().expect("body copy present");
    assert_eq!(copy.separator_limits, vec![SeparatorLimit::ListItems]);

    let result = evaluate("em-dash-overuse", &snapshot, &RuleSettings::default());
    assert_eq!(result.status, Status::Unknown);
    assert!(result.findings.is_empty());

    let truncated = observe_html(
        "capped-body.html",
        "<p>This paragraph is longer than ten units.</p>",
        SourceScanLimits::default().with_max_body_text_utf16(10),
    )
    .expect("observe static HTML");
    let truncated_result = evaluate("em-dash-overuse", &truncated, &RuleSettings::default());
    assert_eq!(truncated_result.status, Status::Unknown);
    assert!(truncated_result
        .notes
        .iter()
        .any(|note| note.contains("max_body_text_utf16")));
}

#[test]
fn observes_static_html_and_svg_files_from_disk_without_browser() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let html_path = dir.path().join("page.html");
    let svg_path = dir.path().join("icon.svg");
    std::fs::write(&html_path, "<h1>Title</h1><p>Plain prose.</p>").expect("write html");
    std::fs::write(&svg_path, "<svg><text>Chart &mdash; note</text></svg>").expect("write svg");

    let html_snap = observe_file(SourceSurface::Html, &html_path, SourceScanLimits::default())
        .expect("observe html file");
    let svg_snap = observe_file(SourceSurface::Svg, &svg_path, SourceScanLimits::default())
        .expect("observe svg file");

    assert_eq!(html_snap.surface, "html");
    assert_eq!(svg_snap.surface, "svg");
    assert_eq!(
        svg_snap.body_copy.as_ref().map(|c| c.text.as_str()),
        Some("Chart — note")
    );
}
