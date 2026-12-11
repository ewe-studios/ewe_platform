//! Report a missing evaluator and retain the facts for another caller.

use ewe_specs::{scenario, specification, Fixture};
use foundation_inspect::shared::{CheckResult, Snapshot, Status};

use super::browser::Browser;

pub(super) trait FallbackProtocol {
    fn run_without_an_evaluator(&mut self, html: &str) -> (Snapshot, CheckResult);
}

struct EvaluatorFallback<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = evaluator_fallback_tests, fixture)]
impl<'a, F> EvaluatorFallback<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: FallbackProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: An unsupported evaluator cannot prove a check passes.
    // WHAT: The browser reports unknown and keeps facts available for replay.
    #[scenario]
    fn retains_the_snapshot_when_no_evaluator_is_available(&mut self) {
        let page = self.given_a_page_with_an_outline();
        let replay = self.when_i_request_the_check_without_an_evaluator(page);
        self.then_the_report_is_unknown_and_keeps_the_outline(replay);
    }

    fn given_a_page_with_an_outline(&self) -> &'static str {
        "<!doctype html><h2>Accounts</h2><h4>Search</h4>"
    }

    fn when_i_request_the_check_without_an_evaluator(
        &mut self,
        page: &str,
    ) -> (Snapshot, CheckResult) {
        self.fixture
            .protocol_driver()
            .run_without_an_evaluator(page)
    }

    fn then_the_report_is_unknown_and_keeps_the_outline(
        &self,
        (snapshot, report): (Snapshot, CheckResult),
    ) {
        assert_eq!(report.check, "skipped-heading");
        assert_eq!(report.status, Status::Unknown);
        assert_eq!(report.findings.len(), 0);
        assert_eq!(
            report.notes,
            ["No evaluator supports this rule and snapshot version."]
        );
        assert_eq!(
            snapshot
                .headings
                .expect("Keep the outline")
                .iter()
                .map(|heading| heading.level)
                .collect::<Vec<_>>(),
            [2, 4]
        );
    }
}

evaluator_fallback_tests!(chromium, Browser);
