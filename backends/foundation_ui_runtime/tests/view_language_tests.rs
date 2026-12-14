use std::{
    borrow::Cow,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

#[cfg(not(target_family = "wasm"))]
use std::{
    sync::mpsc::{Receiver, Sender, channel},
    thread,
    time::Duration,
};

use foundation_context::Ctx;
use foundation_i18n::{Message, MessageKey, RenderLanguage, Resolver, text};
use foundation_ui_runtime::{
    action::{Context, prepare_messages},
    html, html_swap,
    view::full_view,
};
use foundation_ui_wire::{
    MountSurface, PlacementKind, PropId, PropValueT, SelectorKind, UiOperationT, WebOperationT,
};

use super::support::{WALL, test_ctx};

#[derive(Default)]
struct FileCatalog {
    lookups: AtomicUsize,
}

impl Resolver for FileCatalog {
    fn pattern(&self, language: &str, message: MessageKey) -> Option<Cow<'_, str>> {
        assert_eq!(message.source(), "File");
        self.lookups.fetch_add(1, Ordering::Relaxed);
        (language == "fr").then_some(Cow::Borrowed("Fichier"))
    }
}

// WHY: A file name can match a command label.
// WHAT: The full frame translates the command and its accessible name. It preserves the file and action.
#[test]
fn full_view_resolves_only_the_authored_command() {
    let (base, _) = test_ctx(WALL);
    let catalog = Arc::new(FileCatalog::default());
    base.store(RenderLanguage::new("fr", 1, catalog.clone()));
    let render = Context::for_render_on(base.clone(), MountSurface::Native);
    let exact_filename = String::from("File");
    let file = base.alias("uploaded-file");
    let tree = html! {
        <Stack>
            <Button id="File" a11y_label="File" class="File" on:tap="host:File">File</Button>
            <Text id="uploaded-file">{exact_filename.as_str()}</Text>
            <Text id="other-file">{file.value()}</Text>
        </Stack>
    };
    full_view(&render, render.receiver(), &tree, None::<&()>).unwrap();

    let messages = prepare_messages(&base, render.into_receiver().drain()).unwrap();
    let UiOperationT::Place(frame) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected the full view placement");
    };
    assert_eq!(frame.kind, PlacementKind::FullView);
    let mut texts = Vec::new();
    let mut properties = Vec::new();
    let mut actions = Vec::new();
    for operation in frame.operations.as_ref().unwrap() {
        match &operation.ui {
            UiOperationT::SetText(text) => texts.push(text.text.as_deref().unwrap()),
            UiOperationT::SetProp(prop) => {
                if let PropValueT::Text(value) = &prop.value {
                    properties.push((prop.prop, value.v.as_deref().unwrap()));
                }
            }
            UiOperationT::BindAction(action) => actions.push(action.action.as_deref().unwrap()),
            _ => {}
        }
    }
    assert_eq!(texts, ["Fichier", "File", file.value()]);
    assert!(properties.contains(&(PropId::A11Y_LABEL, "Fichier")));
    assert!(properties.contains(&(PropId::ID, "File")));
    assert!(properties.contains(&(PropId::UTILITY_CLASSES, "File")));
    assert_eq!(actions, ["host:File"]);
    assert_eq!(catalog.lookups.load(Ordering::Relaxed), 2);
}

// WHY: Adjacent labels can be separate messages. Emphasis can be part of one sentence.
// WHAT: Explicit independent labels resolve. The mixed sentence never looks up a fragment.
#[test]
fn resolves_independent_spans_and_preserves_mixed_inline_text() {
    let (base, _) = test_ctx(WALL);
    let catalog = Arc::new(FileCatalog::default());
    base.store(RenderLanguage::new("fr", 1, catalog.clone()));
    let render = Context::for_render_on(base.clone(), MountSurface::Web);
    let tree = html! {
        <div>
            <div>
                <span id="first" translate="yes">File</span>
                <span id="second" translate="yes">File</span>
            </div>
            <p>Open <em>File</em> now</p>
        </div>
    };
    full_view(&render, render.receiver(), &tree, None::<&()>).unwrap();

    let messages = prepare_messages(&base, render.into_receiver().drain()).unwrap();
    let UiOperationT::Place(frame) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected the full view placement");
    };
    let texts: Vec<_> = frame
        .operations
        .as_ref()
        .unwrap()
        .iter()
        .filter_map(|operation| match &operation.web {
            WebOperationT::WebText(text) => text.content.as_deref(),
            _ => None,
        })
        .collect();

    assert_eq!(texts, ["Fichier", "Fichier", "Open", "File", "now"]);
    assert_eq!(catalog.lookups.load(Ordering::Relaxed), 2);
}

// WHY: A caller can replace a label with data that has the same spelling.
// WHAT: Replacing the value also replaces its author metadata.
#[test]
fn same_spelling_private_overwrite_stays_literal() {
    let (base, _) = test_ctx(WALL);
    let catalog = Arc::new(FileCatalog::default());
    base.store(RenderLanguage::new("fr", 1, catalog.clone()));
    let render = Context::for_render_on(base.clone(), MountSurface::Native);
    let mut tree = html! { <Button id="file-command" a11y_label="File">File</Button> };
    let private_name = String::from("File");
    let (_, label) = tree
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("a11y_label"))
        .unwrap();
    *label = private_name.clone().into();
    tree.children[0].text = Some(private_name.into());

    full_view(&render, render.receiver(), &tree, None::<&()>).unwrap();
    let messages = prepare_messages(&base, render.into_receiver().drain()).unwrap();
    let UiOperationT::Place(frame) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected the full view placement");
    };
    let operations = frame.operations.as_ref().unwrap();
    assert!(operations.iter().any(|op| matches!(
        &op.ui,
        UiOperationT::SetText(text) if text.text.as_deref() == Some("File")
    )));
    assert!(operations.iter().any(|op| matches!(
        &op.ui,
        UiOperationT::SetProp(prop) if prop.prop == PropId::A11Y_LABEL
          && matches!(&prop.value, PropValueT::Text(text) if text.v.as_deref() == Some("File"))
    )));
    assert_eq!(catalog.lookups.load(Ordering::Relaxed), 0);
}

struct ReplacingCatalog(Mutex<Option<Ctx>>);

impl Resolver for ReplacingCatalog {
    fn pattern(&self, language: &str, message: MessageKey) -> Option<Cow<'_, str>> {
        assert_eq!(language, "fr");
        assert_eq!(message.source(), "File");
        if let Some(ctx) = self.0.lock().unwrap().take() {
            ctx.store(RenderLanguage::new(
                "en",
                2,
                Arc::new(FileCatalog::default()),
            ));
        }
        Some("Fichier".into())
    }
}

// WHY: A change between properties must not split a frame across catalog revisions.
// WHAT: The first named swap finishes in French. The next swap uses English and keeps the action.
#[test]
fn named_swaps_use_one_language_snapshot_each() {
    let (base, _) = test_ctx(WALL);
    base.store(RenderLanguage::new(
        "fr",
        1,
        Arc::new(ReplacingCatalog(Mutex::new(Some(base.clone())))),
    ));
    for expected in ["Fichier", "File"] {
        verify_named_command(&base, expected);
    }
}

#[cfg(not(target_family = "wasm"))]
struct RenderGate {
    entered: Sender<()>,
    release: Receiver<()>,
}

#[cfg(not(target_family = "wasm"))]
struct PausedCatalog(Mutex<Option<RenderGate>>);

#[cfg(not(target_family = "wasm"))]
impl Resolver for PausedCatalog {
    fn pattern(&self, language: &str, message: MessageKey) -> Option<Cow<'_, str>> {
        assert_eq!(message.source(), "File");
        let gate = self.0.lock().unwrap().take();
        if let Some(gate) = gate {
            gate.entered
                .send(())
                .expect("Signal that rendering started");
            gate.release
                .recv_timeout(RENDER_GATE_TIMEOUT)
                .expect("Release the render gate");
        }
        (language == "fr").then_some(Cow::Borrowed("Fichier"))
    }
}

#[cfg(not(target_family = "wasm"))]
const RENDER_GATE_TIMEOUT: Duration = Duration::from_secs(3);

fn verify_named_command(base: &Ctx, expected: &str) {
    let render = Context::for_render_on(base.clone(), MountSurface::Native);
    html_swap! {
        "#file-command", &render, render.receiver(),
        <Button id="file-command" a11y_label="File" on:tap="host:File">File</Button>
    }
    .unwrap();
    let messages = prepare_messages(base, render.into_receiver().drain()).unwrap();
    let UiOperationT::Place(frame) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected the named swap");
    };
    assert_eq!(frame.kind, PlacementKind::Swap);
    let target = frame.target.as_ref().unwrap();
    assert_eq!(target.kind, SelectorKind::Id);
    assert_eq!(target.text.as_deref(), Some("file-command"));
    let operations = frame.operations.as_ref().unwrap();
    assert!(operations.iter().any(|op| matches!(
        &op.ui,
        UiOperationT::SetText(text) if text.text.as_deref() == Some(expected)
    )));
    assert!(operations.iter().any(|op| matches!(
        &op.ui,
        UiOperationT::SetProp(prop) if prop.prop == PropId::A11Y_LABEL
          && matches!(&prop.value, PropValueT::Text(text) if text.v.as_deref() == Some(expected))
    )));
    assert!(operations.iter().any(|op| matches!(
        &op.ui,
        UiOperationT::BindAction(action) if action.action.as_deref() == Some("host:File")
    )));
}

// WHY: The language can change during a render.
// WHAT: The paused swap uses its original snapshot. The next swap uses the new language.
#[cfg(not(target_family = "wasm"))]
#[test]
fn overlapping_named_swaps_use_one_language_snapshot_each() {
    for ((before, initial), (after, updated)) in [
        (("fr", "Fichier"), ("en", "File")),
        (("en", "File"), ("fr", "Fichier")),
    ] {
        let (base, _) = test_ctx(WALL);
        let (entered, rendering) = channel();
        let (resume, release) = channel();
        let catalog = Arc::new(PausedCatalog(Mutex::new(Some(RenderGate {
            entered,
            release,
        }))));
        base.store(RenderLanguage::new(before, 1, catalog));
        thread::scope(|threads| {
            let frame = threads.spawn(|| verify_named_command(&base, initial));
            rendering
                .recv_timeout(RENDER_GATE_TIMEOUT)
                .expect("Wait for the first text lookup");
            base.store(RenderLanguage::new(
                after,
                2,
                Arc::new(FileCatalog::default()),
            ));
            resume.send(()).expect("Resume the original render");
            frame.join().expect("Verify the original render");
        });
        verify_named_command(&base, updated);
    }
}

// WHY: A view can use explicit messages or construct a message for the writer.
// WHAT: Each form reaches the resolver once and produces the same text.
#[test]
fn explicit_and_deferred_message_slots_resolve_once() {
    let (base, _) = test_ctx(WALL);
    let catalog = Arc::new(FileCatalog::default());
    base.store(RenderLanguage::new("fr", 1, catalog.clone()));
    let render = Context::for_render_on(base.clone(), MountSurface::Native);
    let explicit = text!(render.inner(), "File");
    let deferred = Message::from_key(MessageKey::from_source("foundation_ui_runtime", "File"));
    let tree = html! { <Stack><Text>{explicit}</Text><Text>{deferred}</Text></Stack> };

    full_view(&render, render.receiver(), &tree, None::<&()>).unwrap();
    let messages = prepare_messages(&base, render.into_receiver().drain()).unwrap();
    let UiOperationT::Place(frame) = &messages[0].operation.as_ref().unwrap().ui else {
        panic!("expected the full view placement");
    };
    let texts: Vec<_> = frame
        .operations
        .as_ref()
        .unwrap()
        .iter()
        .filter_map(|op| match &op.ui {
            UiOperationT::SetText(text) => text.text.as_deref(),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["Fichier", "Fichier"]);
    assert_eq!(catalog.lookups.load(Ordering::Relaxed), 2);
}
