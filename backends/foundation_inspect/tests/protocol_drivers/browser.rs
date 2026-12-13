//! Run the public inspection modules in Chromium over CDP.
#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use std::{
    cell::Cell,
    fmt::Write as _,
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

use super::browser_contract::{
    ApplicationProfile, AuthoredBodyCopy, AuthoredOutline, BodyCopyObservation, BodyCopyProtocol,
    BrowserScript, DeferredCheck, FallbackProtocol, LiveOutlineProtocol, OutlineCaptureProtocol,
    OutlineLevels, OutlineRevision, PackageDeliveryProtocol, PackageObservation,
    RuntimeDeliveryProtocol, RuntimeStartup, SeparatorLimitExample,
};
use super::inspection::HeadingProtocol;
use super::native::Native;

pub(crate) struct Browser;

pub(crate) struct BrowserConsumer {
    scratch: tempfile::TempDir,
}

#[derive(serde::Deserialize)]
struct RawRuntimeStartup {
    application_text: String,
    inspection: bool,
    inspected_heading: Option<String>,
    partial_copy: Option<bool>,
    requests: Vec<String>,
}

fn runtime_assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../foundation_wasm_jsruntime/runtimes")
}

fn bundle_name(profile: ApplicationProfile) -> &'static str {
    match profile {
        ApplicationProfile::Production => "bundle.js",
        ApplicationProfile::Development => "bundle.tools.js",
    }
}

impl RuntimeDeliveryProtocol for Browser {
    fn application_is_packaged(&self, profile: ApplicationProfile) -> bool {
        runtime_assets().join(bundle_name(profile)).is_file()
    }

    fn open_application(&mut self, profile: ApplicationProfile) -> RuntimeStartup {
        let html = concat!(
            "<!doctype html><main id=application><h2>Accounts</h2></main>",
            "<ul><li>A — Label</li></ul>"
        );
        with_assets(html, runtime_assets(), |page, mount| {
            let script = json_path(mount, bundle_name(profile));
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
                            const snapshot = tools && new tools.BrowserFacts(document, {{body: {{listItems: 0}}}})
                                .capture({{target: 'accounts', facts: ['headings', 'body-copy']}});
                            const delivery = {{
                                application_text: mount.textContent,
                                inspection: Boolean(tools),
                                inspected_heading: snapshot?.headings[0]?.text ?? null,
                                partial_copy: snapshot
                                    ? snapshot.body_copy.separator_limits?.includes('list-items') ?? false
                                    : null,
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
            let loaded: RawRuntimeStartup =
                serde_json::from_value(data).expect("Read the runtime delivery result");
            let application = format!("{mount}/{}", bundle_name(ApplicationProfile::Production));
            let with_tools = format!("{mount}/{}", bundle_name(ApplicationProfile::Development));
            let loaded_scripts = loaded
                .requests
                .into_iter()
                .filter(|request| {
                    Path::new(request)
                        .extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("js"))
                })
                .map(|request| match request.as_str() {
                    path if path == application.as_str() => BrowserScript::Application,
                    path if path == with_tools.as_str() => BrowserScript::ApplicationWithTools,
                    _ => {
                        eprintln!("Unexpected startup request: {request}");
                        BrowserScript::Unrecognized
                    }
                })
                .collect();
            Ok(RuntimeStartup {
                application_text: loaded.application_text,
                inspection_available: loaded.inspection,
                inspected_heading: loaded.inspected_heading,
                partial_copy: loaded.partial_copy,
                loaded_scripts,
            })
        })
    }
}

impl BrowserConsumer {
    fn installed_package(&self) -> PathBuf {
        self.scratch
            .path()
            .join("node_modules/@ewe-studios/foundation-inspect")
    }
}

impl PackageDeliveryProtocol for BrowserConsumer {
    fn has_installed_inspection(&self) -> bool {
        self.installed_package().is_dir()
    }

    fn install_inspection_and_capture_headings(&mut self) -> PackageObservation {
        let scratch = self.scratch.path();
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
            .arg(scratch)
            .current_dir(source)
            .output()
            .expect("Build the npm archive");
        assert!(
            pack.status.success(),
            "{}",
            String::from_utf8_lossy(&pack.stderr)
        );
        let filename = std::str::from_utf8(&pack.stdout).expect("Read the npm archive filename");
        let archive = scratch.join(filename.trim());
        fs::write(scratch.join("package.json"), r#"{"private":true}"#)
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
            .current_dir(scratch)
            .output()
            .expect("Install the npm archive");
        assert!(
            install.status.success(),
            "{}",
            String::from_utf8_lossy(&install.stderr)
        );
        with_assets(
            "<!doctype html><h2>Accounts</h2>",
            self.installed_package(),
            |page, mount| {
                let module = json_path(mount, "index.js");
                let data = page.eval(&format!(
                "import({module}).then(module => ({{
                    application_runtime: typeof globalThis.FoundationUiBootstrap?.createApp === 'function',
                    snapshot: new module.BrowserFacts(document).capture({{target:'installed',facts:['headings']}}),
                    wasm_requests: performance.getEntriesByType('resource')
                        .filter(resource => new URL(resource.name).pathname.endsWith('.wasm')).length,
                }}))"
            ))?;
                Ok(PackageObservation {
                    application_runtime: read(&data, "application_runtime"),
                    snapshot: read(&data, "snapshot"),
                    evaluator_requests: read(&data, "wasm_requests"),
                })
            },
        )
    }
}

impl HeadingProtocol for Browser {
    fn check_the_outline(&mut self, snapshot: &Snapshot) -> CheckResult {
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

impl BodyCopyProtocol for Browser {
    fn read_body_copy(&mut self, copy: AuthoredBodyCopy) -> BodyCopyObservation {
        let mut html = format!(
            "<!doctype html><p>{}</p><table><tr><td>Feature</td><td>{}</td></tr></table><ul>",
            copy.prose, copy.table_mark
        );
        for (term, description) in copy.terms {
            write!(html, "<li>{term} — {description}</li>").expect("Render a definition");
        }
        html.push_str("</ul>");
        capture_body_copy(&html, ("{listItems: 3}", None))
    }

    fn read_body_copy_with_limit(&mut self, example: SeparatorLimitExample) -> BodyCopyObservation {
        let mut html = String::from("<!doctype html>");
        let limit = match example {
            SeparatorLimitExample::ListItems => {
                html.push_str("<p>One — two — three — four — five — six — seven — eight.</p>");
                ("{listItems: 7}", Some("{listItems: 8}"))
            }
            SeparatorLimitExample::TermElements => ("{termElements: 1}", Some("{termElements: 2}")),
            SeparatorLimitExample::TermDepth => ("{termDepth: 1}", Some("{termDepth: 2}")),
        };
        html.push_str("<ul>");
        for term in [
            "Plan", "Cost", "Limit", "Group", "Usage", "Billing", "Access", "Storage",
        ] {
            match example {
                SeparatorLimitExample::ListItems => {
                    write!(html, "<li>{term} — Basic settings</li>")
                }
                SeparatorLimitExample::TermElements => {
                    write!(
                        html,
                        "<li><strong>{term}</strong> — basic settings<span></span></li>"
                    )
                }
                SeparatorLimitExample::TermDepth => {
                    write!(
                        html,
                        "<li><span><strong>{term}</strong> — basic settings</span></li>"
                    )
                }
            }
            .expect("Render a definition");
        }
        html.push_str("</ul>");
        capture_body_copy(&html, limit)
    }
}

fn capture_body_copy(html: &str, (limits, recheck): (&str, Option<&str>)) -> BodyCopyObservation {
    with_page(html, |page| {
        let recheck = recheck.unwrap_or("null");
        let data = page.eval(&format!(
            "(() => {{
                const before = document.body.innerHTML;
                const capture = body => new inspection.BrowserFacts(document, {{body}})
                    .capture({{target:'body.html',facts:['body-copy']}});
                const snapshot = capture({limits});
                const recheck = {recheck};
                const complete = recheck && capture(recheck);
                return {{snapshot, complete, unchanged: before === document.body.innerHTML}};
            }})()",
        ))?;
        Ok(BodyCopyObservation {
            snapshot: read(&data, "snapshot"),
            content_preserved: read(&data, "unchanged"),
            complete_snapshot: read(&data, "complete"),
        })
    })
}

impl FallbackProtocol for Browser {
    fn check_an_outline_without_an_evaluator(&mut self, levels: OutlineLevels) -> DeferredCheck {
        let OutlineLevels { first, following } = levels;
        let html = format!(
            "<!doctype html><h{first}>Accounts</h{first}><h{following}>Search</h{following}>"
        );
        with_page(&html, |page| {
            let data = page.eval(
                "(() => {
                    const snapshot = inspectionFacts.capture({target:'fallback.html',facts:['headings']});
                    const runner = new inspection.CheckRunner([]);
                    return {snapshot, report: runner.run('skipped-heading', snapshot)};
                })()",
            )?;
            Ok(DeferredCheck {
                snapshot: read(&data, "snapshot"),
                report: read(&data, "report"),
            })
        })
    }
}

impl OutlineCaptureProtocol for Browser {
    fn capture_outline(&mut self, example: AuthoredOutline) -> Snapshot {
        let html = match example {
            AuthoredOutline::HeadingsAndFooter => {
                "<!doctype html><h2>Accounts</h2><h3 hidden>Hidden</h3>\
                <h4>Site search</h4><footer><h5>Contact</h5><h6>Address</h6></footer>"
            }
            AuthoredOutline::DeclaredMockup => {
                "<!doctype html><h2>Accounts</h2>\
                <p>The account record shows the customer name, service plan, start date, invoice, and payment term.</p>\
                <div aria-hidden='true' style='width:200px;height:120px'><h4>Preview</h4><p>First tile</p><p>Second tile</p></div>\
                <h3>Settings</h3>"
            }
            AuthoredOutline::ClippedAndTransparentHeadings => {
                "<!doctype html><h2>Accounts</h2>\
                <h3 style='position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)'>Navigation</h3>\
                <h4 style='opacity:0'>Settings</h4>"
            }
        };
        with_page(html, |page| {
            let value =
                page.eval("inspectionFacts.capture({target:'capture.html',facts:['headings']})")?;
            Ok(serde_json::from_value(value).expect("Read the live heading snapshot"))
        })
    }
}

impl LiveOutlineProtocol for Browser {
    fn correct_the_skipped_heading_level(
        &mut self,
        outline: OutlineLevels,
        corrected_level: u8,
    ) -> OutlineRevision {
        let OutlineLevels { first, following } = outline;
        let html = format!(
            "<!doctype html><h{first}>Accounts</h{first}><h{following} id='current'>Site search</h{following}>"
        );
        with_page(&html, |page| {
            let result = page.eval(&format!(
                "(() => {{
                    const request = {{target:'edit.html', facts:['headings']}};
                    const before = inspectionFacts.capture(request);
                    const initial = inspectionRunner.run('skipped-heading', before);
                    const original = document.querySelector('#current');
                    const updated = document.createElement('h{corrected_level}');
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

            let before = read(&result, "before");
            let reference_replay = Native.check_the_outline(&before);
            Ok(OutlineRevision {
                before,
                after: read(&result, "after"),
                initial: read(&result, "initial"),
                edited: read(&result, "edited"),
                replay: read(&result, "replay"),
                reference_replay,
                evaluator_requests: read(&result, "wasm_requests"),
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

impl Fixture for BrowserConsumer {
    type ProtocolDriver = Self;

    fn setup() -> Self {
        let evidence = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.artefacts/inspect");
        fs::create_dir_all(&evidence).expect("Create an inspection output directory");
        let scratch = tempfile::tempdir_in(evidence).expect("Create an independent npm consumer");
        Self { scratch }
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
