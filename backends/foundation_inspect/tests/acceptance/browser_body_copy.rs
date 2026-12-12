//! Read live body copy with the exclusions used by punctuation checks.
#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use super::protocol_drivers::{
    browser::Browser,
    browser_contract::{AuthoredBodyCopy, BodyCopyObservation, BodyCopyProtocol},
};
use ewe_specs::{Fixture, scenario, specification};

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
        assert_eq!(copy.text.matches('—').count(), 4);
        assert!(copy.text.contains("Sales — the figures follow."));
    }
}

body_copy_tests!(chromium, Browser);
