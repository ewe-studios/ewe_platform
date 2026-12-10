//! Verify the published em-dash rule from recorded body copy.

use ewe_specs::{scenario, specification, Fixture};
use foundation_inspect::shared::{CheckResult, Snapshot};

#[cfg(not(target_family = "wasm"))]
use foundation_inspect::shared::{evaluate, RuleSettings};
use serde::Deserialize;

#[derive(Deserialize)]
struct Example {
    snapshot: Snapshot,
    expected: CheckResult,
}

pub(super) trait EmDashProtocol {
    fn run(&mut self, snapshot: &Snapshot) -> CheckResult;
}

#[cfg(not(target_family = "wasm"))]
struct Native;

#[cfg(not(target_family = "wasm"))]
impl EmDashProtocol for Native {
    fn run(&mut self, snapshot: &Snapshot) -> CheckResult {
        evaluate("em-dash-overuse", snapshot, &RuleSettings::default())
    }
}

#[cfg(not(target_family = "wasm"))]
impl Fixture for Native {
    type ProtocolDriver = Self;

    fn setup() -> Self {
        Self
    }

    fn protocol_driver(&mut self) -> &mut Self {
        self
    }

    fn shutdown(self) {}
}

struct EmDashOveruse<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = em_dash_tests, fixture)]
impl<'a, F> EmDashOveruse<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: EmDashProtocol,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    // WHY: Repeated dashes in short copy can obscure the sentence structure.
    // WHAT: Eight counted marks at or above the density floor give one advisory.
    #[scenario]
    fn advises_on_body_copy_with_dense_em_dashes(&mut self) {
        let mut dsl = BodyCopyDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_snapshot(include_str!("fixtures/em-dash-dense.json"));
        dsl.when_i_check_the_copy_for_em_dash_overuse();
        dsl.then_i_see_the_expected_punctuation_result();
    }

    // WHY: Dashes that label list terms do not separate prose.
    // WHAT: A separator that brings the adjusted count below eight clears the advisory.
    #[scenario]
    fn excludes_list_separator_marks(&mut self) {
        let mut dsl = BodyCopyDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_snapshot(include_str!("fixtures/em-dash-separators.json"));
        dsl.when_i_check_the_copy_for_em_dash_overuse();
        dsl.then_i_see_the_expected_punctuation_result();
    }

    // WHY: Long passages can use a few em dashes without overuse.
    // WHAT: Density below one dash per 500 UTF-16 code units passes the check.
    #[scenario]
    fn accepts_low_density_body_copy(&mut self) {
        let mut dsl = BodyCopyDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_snapshot(include_str!("fixtures/em-dash-sparse.json"));
        dsl.when_i_check_the_copy_for_em_dash_overuse();
        dsl.then_i_see_the_expected_punctuation_result();
    }

    // WHY: A missing observation cannot establish the density of punctuation.
    // WHAT: The result is unknown when no body copy is available.
    #[scenario]
    fn reports_unknown_without_body_copy(&mut self) {
        let mut dsl = BodyCopyDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_snapshot(include_str!("fixtures/em-dash-missing.json"));
        dsl.when_i_check_the_copy_for_em_dash_overuse();
        dsl.then_i_see_the_expected_punctuation_result();
    }
}

struct BodyCopyDsl<'a, D> {
    driver: &'a mut D,
    example: Option<Example>,
    report: Option<CheckResult>,
}

impl<'a, D: EmDashProtocol> BodyCopyDsl<'a, D> {
    fn new(driver: &'a mut D) -> Self {
        Self {
            driver,
            example: None,
            report: None,
        }
    }

    fn given_a_recorded_snapshot(&mut self, record: &str) {
        self.example = Some(serde_json::from_str(record).expect("Read the agreed example"));
    }

    fn when_i_check_the_copy_for_em_dash_overuse(&mut self) {
        let example = self.example.as_ref().expect("Provide the recorded facts");
        self.report = Some(self.driver.run(&example.snapshot));
    }

    fn then_i_see_the_expected_punctuation_result(&self) {
        let example = self.example.as_ref().expect("Provide the recorded facts");
        let report = self
            .report
            .as_ref()
            .expect("Run the rule on the recorded facts");
        assert_eq!(report, &example.expected);
    }
}

#[cfg(not(target_family = "wasm"))]
em_dash_tests!(native, Native);

#[cfg(target_family = "wasm")]
pub(super) fn run_in_guest<F>(fixture: &mut F)
where
    F: Fixture,
    F::ProtocolDriver: EmDashProtocol,
{
    EmDashOveruse::new(fixture).run();
}
