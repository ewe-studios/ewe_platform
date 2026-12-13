//! Verify the published em-dash rule from recorded body copy.
#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use ewe_specs::{scenario, specification, Fixture};
use foundation_inspect::shared::{CheckResult, Snapshot};

use serde::Deserialize;

#[derive(Deserialize)]
struct Example {
    snapshot: Snapshot,
    expected: CheckResult,
}

use crate::protocol_drivers::inspection::EmDashProtocol;

enum CopyFixture {
    Dense,
    Separators,
    Partial,
    Sparse,
    Unavailable,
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
        dsl.given_a_recorded_snapshot(CopyFixture::Dense);
        dsl.when_i_check_the_copy_for_em_dash_overuse();
        dsl.then_i_see_the_expected_punctuation_result();
    }

    // WHY: Dashes that label list terms do not separate prose.
    // WHAT: A separator that brings the adjusted count below eight clears the advisory.
    #[scenario]
    fn excludes_list_separator_marks(&mut self) {
        let mut dsl = BodyCopyDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_snapshot(CopyFixture::Separators);
        dsl.when_i_check_the_copy_for_em_dash_overuse();
        dsl.then_i_see_the_expected_punctuation_result();
    }

    // WHY: Long passages can use a few em dashes without overuse.
    // WHAT: Density below one dash per 500 UTF-16 code units passes the check.
    #[scenario]
    fn accepts_low_density_body_copy(&mut self) {
        let mut dsl = BodyCopyDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_snapshot(CopyFixture::Sparse);
        dsl.when_i_check_the_copy_for_em_dash_overuse();
        dsl.then_i_see_the_expected_punctuation_result();
    }

    // WHY: A partial count cannot classify every list separator.
    // WHAT: Replaying the snapshot preserves the unknown result and limit reasons.
    #[scenario]
    fn reports_unknown_for_partial_separator_evidence(&mut self) {
        let mut dsl = BodyCopyDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_snapshot(CopyFixture::Partial);
        dsl.when_i_check_the_copy_for_em_dash_overuse();
        dsl.then_i_see_the_expected_punctuation_result();
    }

    // WHY: A missing observation cannot establish the density of punctuation.
    // WHAT: The result is unknown when no body copy is available.
    #[scenario]
    fn reports_unknown_without_body_copy(&mut self) {
        let mut dsl = BodyCopyDsl::new(self.fixture.protocol_driver());
        dsl.given_a_recorded_snapshot(CopyFixture::Unavailable);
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

    fn given_a_recorded_snapshot(&mut self, fixture: CopyFixture) {
        let record = match fixture {
            CopyFixture::Dense => include_str!("fixtures/em-dash-dense.json"),
            CopyFixture::Separators => include_str!("fixtures/em-dash-separators.json"),
            CopyFixture::Partial => include_str!("fixtures/em-dash-partial.json"),
            CopyFixture::Sparse => include_str!("fixtures/em-dash-sparse.json"),
            CopyFixture::Unavailable => include_str!("fixtures/em-dash-missing.json"),
        };
        let example: Example = serde_json::from_str(record).expect("Read the agreed example");
        assert_eq!(
            example.snapshot.body_copy.is_some(),
            !matches!(fixture, CopyFixture::Unavailable)
        );
        self.example = Some(example);
    }

    fn when_i_check_the_copy_for_em_dash_overuse(&mut self) {
        let example = self.example.as_ref().expect("Provide the recorded facts");
        self.report = Some(self.driver.check_the_body_copy(&example.snapshot));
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
em_dash_tests!(native, crate::protocol_drivers::native::Native);

#[cfg(target_family = "wasm")]
pub(super) fn run_in_guest<F>(fixture: &mut F)
where
    F: Fixture,
    F::ProtocolDriver: EmDashProtocol,
{
    EmDashOveruse::new(fixture).run();
}
