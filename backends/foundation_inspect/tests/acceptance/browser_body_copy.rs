//! Read live body copy with the exclusions used by punctuation checks.

use ewe_specs::{scenario, specification, Fixture};
use foundation_inspect::shared::Snapshot;

use super::browser::Browser;

pub(super) trait BodyCopyProtocol {
    fn capture_body(&mut self, html: &str) -> (Snapshot, bool);
}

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

    fn given_a_page_with_prose_table_marks_and_list_labels(&self) -> &'static str {
        "<!doctype html><p>Sales — the figures follow.</p>\
        <table><tr><td>Feature</td><td>—</td></tr></table>\
        <ul><li>Plan — Current features</li><li>Cost — Monthly price</li>\
        <li>Limit — Daily requests</li></ul>"
    }

    fn when_i_capture_the_live_body_copy(&mut self, page: &str) -> (Snapshot, bool) {
        self.fixture.protocol_driver().capture_body(page)
    }

    fn then_prose_and_list_mark_counts_are_reported(
        &self,
        (snapshot, unchanged): (Snapshot, bool),
    ) {
        let copy = snapshot.body_copy.expect("Read the browser body copy");
        assert!(unchanged);
        assert_eq!(copy.separator_count, 3);
        assert_eq!(copy.text.matches('—').count(), 4);
        assert!(copy.text.contains("Sales — the figures follow."));
    }
}

body_copy_tests!(chromium, Browser);
