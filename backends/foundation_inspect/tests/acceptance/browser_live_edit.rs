//! Observe an edit in the same live document and replay recorded facts.
#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use ewe_specs::{Fixture, scenario, specification};
use foundation_inspect::shared::Status;

use super::protocol_drivers::{
    browser::Browser,
    browser_contract::{LiveOutlineProtocol, OutlineLevels, OutlineRevision},
};

struct LiveEdit<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = live_edit_tests, fixture)]
impl<'a, F> LiveEdit<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: LiveOutlineProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: Authors need checks to reflect edits in the open application.
    // WHAT: The edit clears the live finding and replay keeps the original finding.
    #[scenario]
    fn observes_a_heading_edit_and_replays_the_previous_snapshot(&mut self) {
        let page = self.given_a_live_outline_with_a_skipped_level();
        let observations = self.when_i_fix_the_level_in_the_open_page_and_replay_the_original(page);
        self.then_the_edit_clears_the_live_finding_and_replay_keeps_it(observations);
    }

    fn given_a_live_outline_with_a_skipped_level(&self) -> OutlineLevels {
        OutlineLevels {
            first: 2,
            following: 4,
        }
    }

    fn when_i_fix_the_level_in_the_open_page_and_replay_the_original(
        &mut self,
        outline: OutlineLevels,
    ) -> OutlineRevision {
        let corrected_level = outline.first + 1;
        self.fixture
            .protocol_driver()
            .correct_the_skipped_heading_level(outline, corrected_level)
    }

    fn then_the_edit_clears_the_live_finding_and_replay_keeps_it(
        &self,
        observations: OutlineRevision,
    ) {
        assert_eq!(observations.before.document, observations.after.document);
        let before = observations
            .before
            .headings
            .as_ref()
            .expect("Read the original outline");
        let after = observations
            .after
            .headings
            .as_ref()
            .expect("Read the updated outline");
        assert_eq!(before[0].identity, after[0].identity);
        assert_ne!(before[1].identity, after[1].identity);
        assert_eq!(observations.initial.status, Status::Fail);
        assert_eq!(
            observations.initial.findings[0].target_identity,
            before[1].identity
        );
        assert_eq!(observations.edited.status, Status::Pass);
        assert_eq!(observations.replay, observations.initial);
        assert_eq!(observations.reference_replay, observations.initial);
        assert_eq!(observations.evaluator_requests, 0);
    }
}

live_edit_tests!(chromium, Browser);
