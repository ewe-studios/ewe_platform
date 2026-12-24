#![allow(
    clippy::assert_is_empty,
    clippy::needless_pass_by_value,
    clippy::unused_self,
    reason = "Test DSL keeps receiver and fixture shapes uniform"
)]

use std::{cell::Cell, fs::File, path::Path};

use ewe_specs::{scenario, specification, Fixture};
use foundation_browser::test::{Harness, TestConfig};
use foundation_inspect::window::{Bounds, Capture, CaptureScope};
use serde::Deserialize;

struct CopyEdit {
    original: &'static str,
    updated: &'static str,
}

#[derive(Deserialize)]
struct NamedElement {
    identity: u64,
    text: String,
    bounds: Bounds,
}

#[derive(Deserialize)]
struct PageObservation {
    document: String,
    elements: Vec<Option<NamedElement>>,
}

struct Revision {
    before: PageObservation,
    after: PageObservation,
    capture: Capture,
}

trait BrowserWindow {
    fn edit_open_view(&mut self, edit: &CopyEdit) -> Revision;
}

struct NamedElements<'a, F> {
    fixture: &'a mut F,
}

#[specification(tests = named_elements_tests, fixture)]
impl<'a, F> NamedElements<'a, F>
where
    F: Fixture,
    F::ProtocolDriver: BrowserWindow,
{
    fn new(fixture: &'a mut F) -> Self {
        Self { fixture }
    }

    #[scenario]
    fn observes_named_text_bounds_and_capture_after_a_live_edit(&mut self) {
        let copy = self.given_a_view_with_text_to_change();
        let observation = self.when_i_update_the_open_view(&copy);
        self.then_the_same_view_reports_the_new_text_and_bounds(&copy, observation);
    }

    fn given_a_view_with_text_to_change(&self) -> CopyEdit {
        CopyEdit {
            original: "Account connected",
            updated: "Account refreshed",
        }
    }

    fn when_i_update_the_open_view(&mut self, copy: &CopyEdit) -> Revision {
        self.fixture.protocol_driver().edit_open_view(copy)
    }

    fn then_the_same_view_reports_the_new_text_and_bounds(
        &self,
        copy: &CopyEdit,
        result: Revision,
    ) {
        let before = result.before.elements[0]
            .as_ref()
            .expect("Read original text");
        let after = result.after.elements[0].as_ref().expect("Read edited text");
        assert_eq!(result.before.document, result.after.document);
        assert_eq!(before.identity, after.identity);
        assert_eq!(before.text, copy.original);
        assert_eq!(after.text, copy.updated);
        assert_eq!(after.bounds, before.bounds);
        assert!((after.bounds.width - 240.0).abs() < f64::EPSILON);
        assert!((after.bounds.height - 48.0).abs() < f64::EPSILON);
        assert!(result.after.elements[1].is_none());
        assert_eq!(result.capture.scope, CaptureScope::BrowserViewport);
        assert!(result.capture.width >= 240 && result.capture.height >= 48);
    }
}

struct Chromium;

impl Fixture for Chromium {
    type ProtocolDriver = Self;

    fn setup() -> Self {
        Self
    }

    fn protocol_driver(&mut self) -> &mut Self {
        self
    }

    fn shutdown(self) {}
}

impl BrowserWindow for Chromium {
    fn edit_open_view(&mut self, edit: &CopyEdit) -> Revision {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let output = root.join("../../.artefacts/inspect");
        std::fs::create_dir_all(&output).expect("Create the capture directory");
        let screenshot = output.join("chromium-named-elements.png");
        let harness = Harness::setup(TestConfig {
            html: format!(
                "<!doctype html><main><p id=status style='width:240px;height:48px'>{}</p></main>",
                edit.original
            ),
            static_dir: Some(root.join("../foundation_wasm_jsruntime")),
            static_mount: "/runtimes".into(),
            ..TestConfig::default()
        })
        .expect("Open the browser fixture");
        let revision = Cell::new(None);
        harness.run("inspection_named_elements", |_server, page| {
            page.eval(
                "Object.defineProperty(globalThis, 'WebAssembly', {value: undefined});
                 import('/runtimes/foundation-ui-stats.js').then(module => { globalThis.inspect = module; return true; })",
            )?;
            let read = "globalThis.inspect.observeElements(['#status', '#unreported'])";
            let before = serde_json::from_value(page.eval(read)?).expect("Read original facts");
            let update = serde_json::to_string(edit.updated).expect("Encode the new text");
            page.eval(&format!("document.getElementById('status').textContent = {update}"))?;
            let after = serde_json::from_value(page.eval(read)?).expect("Read edited facts");
            page.screenshot(&screenshot)?;
            let capture = Capture::read_png_header(
                File::open(&screenshot).expect("Open the live browser capture"),
                CaptureScope::BrowserViewport,
            )
            .expect("Read the browser capture dimensions");
            revision.set(Some(Revision { before, after, capture }));
            Ok(())
        });
        revision.into_inner().expect("Return the live observation")
    }
}

named_elements_tests!(chromium, Chromium);
