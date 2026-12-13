//! Read live body copy with the exclusions used by punctuation checks.
#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use super::protocol_drivers::{
    browser::Browser,
    browser_contract::{
        AuthoredBodyCopy, BodyCopyObservation, BodyCopyProtocol, SeparatorLimitExample,
    },
};
use ewe_specs::{scenario, specification, Fixture};
use foundation_inspect::shared::{evaluate, RuleSettings, SeparatorLimit, Status};

struct BodyCopy<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = body_copy_tests, fixture)]
impl<'a, F> BodyCopy<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: BodyCopyProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: Table marks and list labels serve a different purpose from body punctuation.
    // WHAT: Read the prose, exclude the dash cell, and record three list separators.
    #[scenario]
    fn reads_prose_and_qualifies_list_separators(&mut self) {
        let page = self.given_a_page_with_prose_table_marks_and_list_labels();
        let capture = self.when_i_capture_the_live_body_copy(page);
        self.then_prose_and_list_mark_counts_are_reported(capture);
    }

    // WHY: An incomplete scan cannot classify every list mark.
    // WHAT: Keep the partial observation and return an unknown result.
    #[scenario]
    fn reports_a_capped_list_scan(&mut self) {
        let capture = self.when_i_capture_with_a_limit(SeparatorLimitExample::ListItems);
        self.then_the_separator_evidence_is_incomplete(
            capture,
            SeparatorLimit::ListItems,
            "List item scan",
            15,
            7,
        );
    }

    #[scenario]
    fn reports_a_capped_term_search(&mut self) {
        let capture = self.when_i_capture_with_a_limit(SeparatorLimitExample::TermElements);
        self.then_the_separator_evidence_is_incomplete(
            capture,
            SeparatorLimit::TermElements,
            "List term element search",
            8,
            0,
        );
    }

    #[scenario]
    fn reports_a_capped_term_depth(&mut self) {
        let capture = self.when_i_capture_with_a_limit(SeparatorLimitExample::TermDepth);
        self.then_the_separator_evidence_is_incomplete(
            capture,
            SeparatorLimit::TermDepth,
            "List term depth",
            8,
            0,
        );
    }

    fn when_i_capture_with_a_limit(&mut self, limit: SeparatorLimitExample) -> BodyCopyObservation {
        self.fixture
            .protocol_driver()
            .read_body_copy_with_limit(limit)
    }

    fn then_the_separator_evidence_is_incomplete(
        &self,
        observation: BodyCopyObservation,
        limit: SeparatorLimit,
        reason: &str,
        dashes: usize,
        separators: u32,
    ) {
        let snapshot = observation.snapshot;
        let recorded = serde_json::to_string(&snapshot).expect("Keep the original capture");
        let settings = RuleSettings::default();
        let result = evaluate("em-dash-overuse", &snapshot, &settings);
        assert_eq!(result.status, Status::Unknown, "{result:?}");
        assert!(result.findings.is_empty());
        assert!(result.notes.iter().any(|note| note.starts_with(reason)));
        assert!(observation.content_preserved);
        let copy = snapshot.body_copy.expect("Keep the partial observation");
        assert_eq!(copy.text.matches('—').count(), dashes);
        assert_eq!(copy.separator_count, separators);
        assert_eq!(copy.separator_limits, [limit]);

        let complete = observation
            .complete_snapshot
            .expect("Capture with the higher limit");
        assert_eq!(complete.document, snapshot.document);
        assert!(complete.notes.is_empty());
        assert_eq!(
            evaluate("em-dash-overuse", &complete, &settings).status,
            Status::Pass
        );

        let original = serde_json::from_str(&recorded).expect("Read the original capture");
        assert_eq!(evaluate("em-dash-overuse", &original, &settings), result);
    }

    fn given_a_page_with_prose_table_marks_and_list_labels(&self) -> AuthoredBodyCopy {
        AuthoredBodyCopy {
            prose: "Sales — the figures follow.",
            table_mark: "—",
            terms: [
                ("Plan", "Current features"),
                ("Cost", "Monthly price"),
                ("Limit", "Daily requests"),
            ],
        }
    }

    fn when_i_capture_the_live_body_copy(&mut self, page: AuthoredBodyCopy) -> BodyCopyObservation {
        self.fixture.protocol_driver().read_body_copy(page)
    }

    fn then_prose_and_list_mark_counts_are_reported(&self, observation: BodyCopyObservation) {
        let copy = observation
            .snapshot
            .body_copy
            .expect("Read the browser body copy");
        assert!(observation.content_preserved);
        assert_eq!(copy.separator_count, 3);
        assert!(copy.separator_limits.is_empty());
        assert!(observation.snapshot.notes.is_empty());
        assert_eq!(copy.text.matches('—').count(), 4);
        assert!(copy.text.contains("Sales — the figures follow."));
    }
}

body_copy_tests!(chromium, Browser);
