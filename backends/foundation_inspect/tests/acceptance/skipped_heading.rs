//! Verify the same skipped-heading findings on each evaluator.

use ewe_specs::{scenario, specification, Fixture};
#[cfg(not(target_family = "wasm"))]
use foundation_inspect::shared::{evaluate, RuleSettings};
use foundation_inspect::shared::{CheckResult, Snapshot};
use serde::Deserialize;

#[derive(Deserialize)]
struct Example {
    snapshot: Snapshot,
    expected: CheckResult,
}

pub(super) trait HeadingProtocol {
    fn run(&mut self, snapshot: &Snapshot) -> CheckResult;
}

#[cfg(not(target_family = "wasm"))]
struct Native;

#[cfg(not(target_family = "wasm"))]
impl HeadingProtocol for Native {
    fn run(&mut self, snapshot: &Snapshot) -> CheckResult {
        evaluate("skipped-heading", snapshot, &RuleSettings::default())
    }
}

#[cfg(not(target_family = "wasm"))]
impl Fixture for Native {
    type ProtocolDriver = Self;

    fn setup() -> Self {
        Self
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        self
    }

    fn shutdown(self) {}
}

struct SkippedHeading<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = skipped_heading_tests, fixture)]
impl<'a, F> SkippedHeading<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: HeadingProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: Readers use the numbered headings to follow the document order.
    // WHAT: A jump from level two to level four identifies the missing level.
    #[scenario]
    fn reports_a_missing_heading_level(&mut self) {
        let mut dsl = HeadingDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_outline(include_str!("fixtures/heading-gap.json"));
        dsl.when_i_check_for_skipped_levels();
        dsl.then_i_see_the_expected_outline_findings();
    }

    // WHY: A skipped level requires complete observations of the document order.
    // WHAT: An unavailable outline returns an unknown result and explains the missing evidence.
    #[scenario]
    fn reports_an_unavailable_heading_sequence(&mut self) {
        let mut dsl = HeadingDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_outline(include_str!("fixtures/heading-missing.json"));
        dsl.when_i_check_for_skipped_levels();
        dsl.then_i_see_the_expected_outline_findings();
    }

    // WHY: A footer can start an outline section that uses another heading level.
    // WHAT: The footer exemption follows its entrance and the preceding transition.
    #[scenario]
    fn applies_the_footer_transition_exemption(&mut self) {
        let mut dsl = HeadingDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_outline(include_str!("fixtures/heading-footer.json"));
        dsl.when_i_check_for_skipped_levels();
        dsl.then_i_see_the_expected_outline_findings();
    }

    // WHY: Native and browser reports need the same text excerpt.
    // WHAT: A Unicode character split at the excerpt limit uses the replacement character.
    #[scenario]
    fn uses_equivalent_utf16_excerpt_boundaries(&mut self) {
        let mut dsl = HeadingDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_outline(include_str!("fixtures/heading-utf16.json"));
        dsl.when_i_check_for_skipped_levels();
        dsl.then_i_see_the_expected_outline_findings();
    }
}

struct HeadingDsl<'a, D> {
    driver: &'a mut D,
    example: Option<Example>,
    report: Option<CheckResult>,
}

impl<'a, D: HeadingProtocol> HeadingDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            example: None,
            report: None,
        }
    }

    fn given_a_recorded_outline(&mut self, record: &str) {
        self.example = Some(serde_json::from_str(record).expect("Read the agreed example"));
    }

    fn when_i_check_for_skipped_levels(&mut self) {
        let example = self.example.as_ref().expect("Provide the recorded facts");
        self.report = Some(self.driver.run(&example.snapshot));
    }

    fn then_i_see_the_expected_outline_findings(&self) {
        let example = self.example.as_ref().expect("Provide the recorded facts");
        let report = self
            .report
            .as_ref()
            .expect("Run the rule on the recorded facts");
        assert_eq!(report, &example.expected);
    }
}

#[cfg(not(target_family = "wasm"))]
skipped_heading_tests!(native, Native);

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
skipped_heading_tests!(chromium, crate::browser::Browser);

#[cfg(target_family = "wasm")]
pub(super) fn run_in_guest<F>(fixture: &mut F)
where
    F: Fixture,
    F::ProtocolDriver: HeadingProtocol,
{
    SkippedHeading::new(fixture).run();
}
