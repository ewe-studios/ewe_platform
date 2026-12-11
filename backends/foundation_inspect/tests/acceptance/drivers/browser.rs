//! Run the public inspection modules in Chromium over CDP.

use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use ewe_specs::Fixture;
use foundation_browser::{
    test::{Harness, TestConfig},
    Page,
};
use foundation_inspect::shared::{CheckResult, Snapshot};

pub struct Browser;

pub struct LiveRead {
    pub before: Snapshot,
    pub after: Snapshot,
    pub initial: CheckResult,
    pub edited: CheckResult,
    pub replay: CheckResult,
    pub wasm_requests: usize,
}

pub trait LiveProtocol {
    fn capture(&mut self, html: &str) -> Snapshot;
    fn edit_heading(&mut self, html: &str, selector: &str) -> LiveRead;
}

#[derive(serde::Deserialize)]
pub struct RuntimeDelivery {
    pub application_runtime: bool,
    pub inspection: bool,
    pub requests: Vec<String>,
}

#[derive(serde::Deserialize)]
pub struct PackageDelivery {
    pub application_runtime: bool,
    pub snapshot: Snapshot,
    pub wasm_requests: usize,
}

pub trait DeliveryProtocol {
    type Consumer;
    fn empty_consumer(&mut self) -> Self::Consumer;
    fn load_runtime(&mut self, bundle: &str) -> RuntimeDelivery;
    fn load_package(&mut self, consumer: Self::Consumer) -> PackageDelivery;
}

impl DeliveryProtocol for Browser {
    type Consumer = tempfile::TempDir;

    fn empty_consumer(&mut self) -> Self::Consumer {
        let evidence = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.artefacts/inspect");
        fs::create_dir_all(&evidence).expect("Create an inspection output directory");
        tempfile::tempdir_in(evidence).expect("Create an independent npm consumer")
    }

    fn load_runtime(&mut self, bundle: &str) -> RuntimeDelivery {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../foundation_wasm_ui/runtimes");
        let html = "<!doctype html><main id=application><h2>Accounts</h2></main>";
        with_assets(html, assets, |page, mount| {
            let script = json_path(mount, bundle);
            let data = page.eval(&format!(
                "new Promise((resolve, reject) => {{
                    const script = document.createElement('script');
                    script.src = {script};
                    script.onload = async () => {{
                        try {{
                            const mount = document.getElementById('application');
                            const app = globalThis.FoundationUiBootstrap.createApp({{
                                mount, view: 'accounts', transport: false,
                            }});
                            await app.boot();
                            const tools = globalThis.FoundationUiInspection;
                            const snapshot = tools && new tools.BrowserFacts(document)
                                .capture({{target: 'accounts', facts: ['headings']}});
                            const delivery = {{
                                application_runtime: mount.textContent === 'Accounts',
                                inspection: snapshot?.headings[0]?.text === 'Accounts',
                                requests: performance.getEntriesByType('resource').map(resource => new URL(resource.name).pathname),
                            }};
                            await app.close();
                            resolve(delivery);
                        }} catch (error) {{
                            reject(error);
                        }}
                    }};
                    script.onerror = reject;
                    document.head.append(script);
                }})"
            ))?;
            Ok(serde_json::from_value(data).expect("Read the runtime delivery result"))
        })
    }

    fn load_package(&mut self, scratch: Self::Consumer) -> PackageDelivery {
        let crate_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let source = crate_path.join("js");
        let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
        let pack = Command::new(npm)
            .args([
                "pack",
                "--ignore-scripts",
                "--offline",
                "--pack-destination",
            ])
            .arg(scratch.path())
            .current_dir(source)
            .output()
            .expect("Build the npm archive");
        assert!(
            pack.status.success(),
            "{}",
            String::from_utf8_lossy(&pack.stderr)
        );
        let filename = std::str::from_utf8(&pack.stdout).expect("Read the npm archive filename");
        let archive = scratch.path().join(filename.trim());
        fs::write(scratch.path().join("package.json"), r#"{"private":true}"#)
            .expect("Create a fresh npm manifest");
        let install = Command::new(npm)
            .args([
                "install",
                "--ignore-scripts",
                "--offline",
                "--no-audit",
                "--no-fund",
            ])
            .arg(&archive)
            .current_dir(scratch.path())
            .output()
            .expect("Install the npm archive");
        assert!(
            install.status.success(),
            "{}",
            String::from_utf8_lossy(&install.stderr)
        );
        let assets = scratch
            .path()
            .join("node_modules/@ewe-studios/foundation-inspect");

        with_assets("<!doctype html><h2>Accounts</h2>", assets, |page, mount| {
            let module = json_path(mount, "index.js");
            let data = page.eval(&format!(
                "import({module}).then(module => ({{
                    application_runtime: typeof globalThis.FoundationUiBootstrap?.createApp === 'function',
                    snapshot: new module.BrowserFacts(document).capture({{target:'installed',facts:['headings']}}),
                    wasm_requests: performance.getEntriesByType('resource')
                        .filter(resource => new URL(resource.name).pathname.endsWith('.wasm')).length,
                }}))"
            ))?;
            Ok(serde_json::from_value(data).expect("Read measurements from the installed package"))
        })
    }
}

impl super::skipped_heading::HeadingProtocol for Browser {
    fn run(&mut self, snapshot: &Snapshot) -> CheckResult {
        with_page("<!doctype html><title>Replay</title>", |page| {
            let snapshot =
                serde_json::to_string(snapshot).expect("Serialize the recorded snapshot");
            let result = page.eval(&format!(
                "inspectionRunner.run('skipped-heading', {snapshot})"
            ))?;
            Ok(serde_json::from_value(result).expect("Read the direct rule result"))
        })
    }
}

impl super::browser_body_copy::BodyCopyProtocol for Browser {
    fn capture_body(&mut self, html: &str) -> (Snapshot, bool) {
        with_page(html, |page| {
            let data = page.eval(
                "(() => {
                    const before = document.body.innerHTML;
                    const snapshot = inspectionFacts.capture({target:'body.html',facts:['body-copy']});
                    return {snapshot, unchanged: before === document.body.innerHTML};
                })()",
            )?;
            Ok((read(&data, "snapshot"), read(&data, "unchanged")))
        })
    }
}

impl super::browser_evaluator_fallback::FallbackProtocol for Browser {
    fn run_without_an_evaluator(&mut self, html: &str) -> (Snapshot, CheckResult) {
        with_page(html, |page| {
            let data = page.eval(
                "(() => {
                    const snapshot = inspectionFacts.capture({target:'fallback.html',facts:['headings']});
                    const runner = new inspection.CheckRunner([]);
                    return {snapshot, report: runner.run('skipped-heading', snapshot)};
                })()",
            )?;
            Ok((read(&data, "snapshot"), read(&data, "report")))
        })
    }
}

impl LiveProtocol for Browser {
    fn capture(&mut self, html: &str) -> Snapshot {
        with_page(html, |page| {
            let value =
                page.eval("inspectionFacts.capture({target:'capture.html',facts:['headings']})")?;
            Ok(serde_json::from_value(value).expect("Read the live heading snapshot"))
        })
    }

    fn edit_heading(&mut self, html: &str, selector: &str) -> LiveRead {
        with_page(html, |page| {
            let selector = serde_json::to_string(selector).expect("Serialize the fixture selector");
            let result = page.eval(&format!(
                "(() => {{
                    const request = {{target:'edit.html', facts:['headings']}};
                    const before = inspectionFacts.capture(request);
                    const initial = inspectionRunner.run('skipped-heading', before);
                    const original = document.querySelector({selector});
                    const updated = document.createElement('h3');
                    updated.textContent = original.textContent;
                    original.replaceWith(updated);
                    const after = inspectionFacts.capture(request);
                    const edited = inspectionRunner.run('skipped-heading', after);
                    const replay = inspectionRunner.run('skipped-heading', before);
                    const wasm_requests = performance.getEntriesByType('resource')
                        .filter(resource => new URL(resource.name).pathname.endsWith('.wasm')).length;
                    return {{before, after, initial, edited, replay, wasm_requests}};
                }})()"
            ))?;

            Ok(LiveRead {
                before: read(&result, "before"),
                after: read(&result, "after"),
                initial: read(&result, "initial"),
                edited: read(&result, "edited"),
                replay: read(&result, "replay"),
                wasm_requests: read(&result, "wasm_requests"),
            })
        })
    }
}

fn read<T: serde::de::DeserializeOwned>(result: &serde_json::Value, key: &str) -> T {
    serde_json::from_value(result[key].clone()).expect("Read the recorded browser response")
}

impl Fixture for Browser {
    type ProtocolDriver = Self;

    fn setup() -> Self {
        Self
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        self
    }

    fn shutdown(self) {}
}

fn with_page<T>(html: &str, run: impl FnOnce(&Page<'_>) -> foundation_browser::Result<T>) -> T {
    let modules = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("js");
    with_assets(html, modules, |page, mount| {
        let module = json_path(mount, "index.js");
        page.eval(&format!(
            "import({module}).then(module => {{
                globalThis.inspection = module;
                globalThis.inspectionFacts = new module.BrowserFacts(document);
                globalThis.inspectionRunner = new module.CheckRunner([new module.SkippedHeadingCheck()]);
                return true;
            }})"
        ))?;
        run(page)
    })
}

fn json_path(mount: &str, name: &str) -> String {
    serde_json::to_string(&format!("{mount}/{name}")).expect("Encode an asset path")
}

fn with_assets<T>(
    html: &str,
    modules: PathBuf,
    run: impl FnOnce(&Page<'_>, &str) -> foundation_browser::Result<T>,
) -> T {
    let root = modules.parent().expect("Locate the asset server root");
    let directory = modules.file_name().expect("Read the asset directory name");
    let mount = format!(
        "/{}",
        directory.to_str().expect("Read the UTF-8 asset name")
    );
    let harness = Harness::setup(TestConfig {
        html: html.into(),
        static_dir: Some(root.to_owned()),
        static_mount: mount.clone(),
        headers: vec![(
            "Content-Security-Policy".into(),
            "script-src 'self'; object-src 'none'".into(),
        )],
        ..TestConfig::default()
    })
    .expect("Open the browser fixture");
    let result = Cell::new(None);
    harness.run("foundation_inspect", |_server, page| {
        page.eval(
            "Object.defineProperty(globalThis, 'WebAssembly', {value: undefined, configurable: false}); true;",
        )?;
        result.set(Some(run(page, &mount)?));
        Ok(())
    });
    result
        .into_inner()
        .expect("The browser fixture returns observations")
}
