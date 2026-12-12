//! Prove the shared rule scenario through the compiled Foundation Wasm boundary.

use ewe_specs::Fixture;
use foundation_inspect::{
    shared::{CheckResult, RuleSettings, Snapshot},
    wasm::{foundation_inspect_evaluate, EvaluationRequest},
};
use foundation_macros::wasm_test;
use foundation_wasm::internal_api::with_global_allocations;

#[path = "../../acceptance/em_dash_overuse.rs"]
mod em_dash_overuse;

#[path = "../../acceptance/skipped_heading.rs"]
mod skipped_heading;

#[path = "../../protocol_drivers/mod.rs"]
mod protocol_drivers;

use protocol_drivers::inspection::{EmDashProtocol, HeadingProtocol};

struct Guest;

impl Guest {
    fn evaluate(rule: &str, snapshot: &Snapshot) -> CheckResult {
        let request = serde_json::to_vec(&EvaluationRequest {
            rule: rule.into(),
            snapshot: snapshot.clone(),
            settings: RuleSettings::default(),
        })
        .expect("Encode the recorded facts");
        let (input, output) = with_global_allocations(|arena| {
            let input = arena.allocate(0).expect("Allocate the request");
            let output = arena.allocate(0).expect("Allocate the response");
            arena
                .get(input)
                .expect("Get the request slot")
                .apply(|bytes| *bytes = request);
            (input, output)
        });
        let status = foundation_inspect_evaluate(input.as_u64(), output.as_u64());
        let response = with_global_allocations(|arena| {
            let response = arena
                .get(output)
                .expect("Get the response slot")
                .clone_memory()
                .expect("Read the response");
            arena.deallocate(output).expect("Release the response slot");
            arena.deallocate(input).expect("Release the request slot");
            response
        });
        assert_eq!(status, 0, "Evaluate the request in WebAssembly");
        serde_json::from_slice(&response).expect("Decode the outcome")
    }
}

impl HeadingProtocol for Guest {
    fn check_the_outline(&mut self, snapshot: &Snapshot) -> CheckResult {
        Self::evaluate("skipped-heading", snapshot)
    }
}

impl EmDashProtocol for Guest {
    fn check_the_body_copy(&mut self, snapshot: &Snapshot) -> CheckResult {
        Self::evaluate("em-dash-overuse", snapshot)
    }
}

impl Fixture for Guest {
    type ProtocolDriver = Self;

    fn setup() -> Self {
        Self
    }

    fn protocol_driver(&mut self) -> &mut Self {
        self
    }

    fn shutdown(self) {}
}

#[wasm_test]
fn evaluates_the_shared_skipped_heading_scenarios() {
    let mut fixture = Guest::setup();
    skipped_heading::run_in_guest(&mut fixture);
    fixture.shutdown();
}

#[wasm_test]
fn evaluates_the_shared_em_dash_scenarios() {
    let mut fixture = Guest::setup();
    em_dash_overuse::run_in_guest(&mut fixture);
    fixture.shutdown();
}
