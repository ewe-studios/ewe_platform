//! Opt-in measurements of browser WebAssembly compilation and worker transport.
//!
//! Set `FOUNDATION_WASM_DIAGNOSTICS_DIR` to an existing directory in the worktree.
//! Set `FOUNDATION_WASM_DIAGNOSTICS_BINARIES` to binary filenames in that directory.
//! Set `FOUNDATION_WASM_DIAGNOSTICS_PAYLOADS` to payload sizes in bytes.
//! Separate filenames and payload sizes with commas.
//! `FOUNDATION_WASM_DIAGNOSTICS_SAMPLES` defaults to 20 samples per case.
//!
//! Each binary sample uses a new browser process. A sample reads all binary bytes before compilation.
//! The worker checks the two endpoints of each payload. Its interval includes message scheduling.
//! The worker interval excludes browser startup, worker initialization, allocation and initial fill.

#![cfg(all(unix, feature = "browser-tests"))]

#[path = "wasm_diagnostics/browser.rs"]
mod browser;

use std::{
    env, fs,
    path::{Path, PathBuf},
};

use foundation_browser::{
    test::{Encoding, PageSource, StaticMount, TestServer},
    BrowserDriver, LaunchConfig, TestBrowserProfile,
};
use foundation_context::Ctx;

use browser::{compile_binary, BufferTransport, BufferWorker};

fn evidence() -> PathBuf {
    env::var_os("FOUNDATION_WASM_DIAGNOSTICS_DIR")
        .map(PathBuf::from)
        .expect("set the existing diagnostics directory in the assigned worktree")
}

fn launch() -> BrowserDriver<'static> {
    let ctx = Ctx::host();
    let profile = TestBrowserProfile::create(evidence(), &ctx).expect("create the test profile");
    BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(true)
            .test_profile(profile)
            .ctx(ctx),
    )
    .expect("launch headless Chromium")
}

fn server(statics: &[StaticMount]) -> TestServer {
    TestServer::start(
        "127.0.0.1:0",
        PageSource::Html("<!doctype html><title>WebAssembly diagnostics</title>".into()),
        statics,
        vec![
            ("Cross-Origin-Opener-Policy".into(), "same-origin".into()),
            ("Cross-Origin-Embedder-Policy".into(), "require-corp".into()),
        ],
        Encoding::Frame,
        false,
    )
    .expect("start the local binary fixture")
}

struct BinaryFixture(PathBuf);

impl BinaryFixture {
    fn new() -> Self {
        let root = evidence().join(format!("wasm-diagnostics-fixture-{}", std::process::id()));
        fs::create_dir(&root).expect("create a private static root");
        let fixture = Self(root);
        fs::create_dir(fixture.0.join("binary")).expect("create the public binary directory");
        fixture
    }

    fn add(&self, binary: &str) {
        assert!(
            Path::new(binary)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("wasm"))
                && binary
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
        );
        let source = evidence().join(binary);
        assert!(source.symlink_metadata().unwrap().file_type().is_file());
        fs::copy(source, self.0.join("binary").join(binary)).expect("stage binary fixture");
    }
}

impl Drop for BinaryFixture {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("Remove the fixture directory {}: {error}", self.0.display());
        }
    }
}

fn count() -> usize {
    let count = env::var("FOUNDATION_WASM_DIAGNOSTICS_SAMPLES")
        .map_or(20, |value| value.parse().expect("parse the sample count"));
    assert!(count > 0, "sample count must be positive");
    count
}

fn report(label: &str, values: &mut [f64]) {
    println!("{label} durations_ms={values:?}");
    values.sort_by(f64::total_cmp);
    let middle = f64::midpoint(values[(values.len() - 1) / 2], values[values.len() / 2]);
    let p95 = values[(values.len() * 95).div_ceil(100) - 1];
    println!(
        "{label} samples={} median_ms={middle:.3} p95_ms={p95:.3}",
        values.len()
    );
}

#[test]
#[ignore = "requires explicit local WebAssembly binary fixtures"]
fn cold_binary_compilation() {
    let fixture = BinaryFixture::new();
    let binaries = env::var("FOUNDATION_WASM_DIAGNOSTICS_BINARIES")
        .expect("set comma-separated filenames in the fixture directory");
    for name in binaries.split(',') {
        fixture.add(name);
    }
    let service = server(&[StaticMount {
        mount: "/binary".into(),
        dir: fixture.0.clone(),
    }]);
    let samples = count();
    for binary in binaries.split(',') {
        let uri = format!("/binary/{binary}");
        let mut fetch = Vec::with_capacity(samples);
        let mut compile = Vec::with_capacity(samples);
        for _ in 0..samples {
            let browser = launch();
            let page = browser.new_page().unwrap();
            page.goto(&service.url()).unwrap();
            let sample = compile_binary(&page, &uri).unwrap();
            assert!(sample.bytes > 0);
            println!(
                "binary={binary} bytes={} imports={:?}",
                sample.bytes, sample.import_groups
            );
            fetch.push(sample.fetch_ms);
            compile.push(sample.compile_ms);
            drop(page);
            browser.close().unwrap();
        }
        report(&format!("binary={binary} phase=fetch"), &mut fetch);
        report(&format!("binary={binary} phase=compile"), &mut compile);
    }
}

#[test]
#[ignore = "requires explicit byte sizes for the worker payloads"]
fn worker_buffer_transport() {
    let payloads = env::var("FOUNDATION_WASM_DIAGNOSTICS_PAYLOADS")
        .expect("set comma-separated payload sizes in bytes");
    let service = server(&[]);
    let browser = launch();
    let page = browser.new_page().unwrap();
    page.goto(&service.url()).unwrap();
    let worker = BufferWorker::start(&page).unwrap();
    let count = count();
    for bytes in payloads
        .split(',')
        .map(|size| size.parse::<usize>().unwrap())
    {
        assert!(bytes > 0, "payload must have at least one byte");
        for mode in [
            BufferTransport::Clone,
            BufferTransport::Transfer,
            BufferTransport::Shared,
        ] {
            let mut samples = Vec::with_capacity(count);
            // Discard one sample to let the worker finish startup.
            for index in 0..=count {
                let sample = worker.sample(bytes, mode).unwrap();
                assert_eq!(sample.receipt, 122);
                assert_eq!(
                    sample.sender_bytes,
                    if matches!(mode, BufferTransport::Transfer) {
                        0
                    } else {
                        bytes
                    }
                );
                if index != 0 {
                    samples.push(sample.elapsed_ms);
                }
            }
            report(&format!("worker={mode:?} bytes={bytes}"), &mut samples);
        }
    }
    worker.stop().unwrap();
    drop(page);
    browser.close().unwrap();
}
