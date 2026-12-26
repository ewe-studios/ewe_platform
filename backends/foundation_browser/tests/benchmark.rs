//! Compare the direct evaluator and compiled core on the same live evidence.
#![cfg(unix)]

use std::{fs, path::PathBuf, time::Instant};

use foundation_browser::test::{Harness, TestConfig};

// WHY: The direct evaluator must earn its place in the tools bundle.
// WHAT: Record collection, cold start, replay, transfer, and compressed size.
#[test]
#[ignore = "Set FOUNDATION_INSPECT_WASM to the compiled inspection core"]
fn compares_direct_and_compiled_heading_checks() {
    let core = std::env::var_os("FOUNDATION_INSPECT_WASM")
        .map(PathBuf::from)
        .expect("Set FOUNDATION_INSPECT_WASM to the compiled inspection core");
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let evidence = crate_dir.join("../../.artefacts/inspect");
    fs::create_dir_all(&evidence).expect("Create an inspection output directory");
    let assets = tempfile::tempdir_in(&evidence).expect("Create the benchmark fixture");
    let modules = assets.path().join("assets");
    fs::create_dir(&modules).expect("Create the browser asset mount");
    for file in fs::read_dir(crate_dir.join("../foundation_inspect/js"))
        .expect("List the inspection package modules")
    {
        let path = file.expect("Read module directory entry").path();
        if path.extension().is_some_and(|ext| ext == "js") {
            fs::copy(
                &path,
                modules.join(path.file_name().expect("Get module file name")),
            )
            .expect("Stage the package module");
        }
    }
    fs::copy(core, modules.join("inspect.wasm")).expect("Stage the compiled rule core");
    fs::copy(
        crate_dir.join("../foundation_wasm/runtime/foundation-wasm.js"),
        modules.join("foundation-wasm.js"),
    )
    .expect("Stage the Foundation Wasm host");
    let harness = Harness::setup(TestConfig {
        static_dir: Some(assets.path().into()),
        ..TestConfig::default()
    })
    .expect("Open Chromium for the benchmark");
    harness.run("foundation_inspect_benchmark", |_server, page| {
        let mut report = page.eval(include_str!(
            "../../foundation_inspect/tests/acceptance/fixtures/heading-benchmark.js"
        ))?;
        let fixtures = report["fixtures"]
            .as_array_mut()
            .expect("Read the fixture reports");
        assert_eq!(fixtures.len(), 2);
        for (index, fixture) in fixtures.iter_mut().enumerate() {
            let expression = format!("headingBenchmarkSnapshots[{index}]");
            let start = Instant::now();
            let snapshot = page.eval(&expression)?;
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let headings = snapshot["headings"].as_array().expect("Read the headings");
            assert_eq!(fixture["headings"].as_u64(), Some(headings.len() as u64));
            fixture["cdp_snapshot_round_trip_ms"] = serde_json::json!(elapsed_ms);
        }
        let value =
            serde_json::to_string_pretty(&report).expect("Encode the benchmark measurements");
        fs::write(evidence.join("heading-benchmark.json"), &value)
            .expect("Save the benchmark measurements");
        println!("{value}");
        Ok(())
    });
}
