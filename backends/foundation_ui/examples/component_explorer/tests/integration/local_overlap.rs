//! Check both delivery orders for a local action reply and a native push.

use std::sync::{Arc, Mutex};

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, FrameListener, NativeCore, NativePlatform};
use foundation_ui_wire::{read_frame, reference::RefStore, ErrorCode, OperationT, WireLimits};
use serde_json::Value;

use super::{command, input_for_tap, named, reply_for_tap, tap};

const PLATFORMS: [NativePlatform; 3] = [
    NativePlatform::Desktop,
    NativePlatform::Ios,
    NativePlatform::Android,
];

#[derive(Default)]
struct PushedFrame(Mutex<Option<Vec<u8>>>);

impl FrameListener for PushedFrame {
    fn on_frame(&self, frame: Vec<u8>) {
        let mut slot = self.0.lock().unwrap();
        assert!(slot.replace(frame).is_none(), "Publish one file update");
    }
}

fn operations(reply: &[u8]) -> Vec<OperationT> {
    let frame = read_frame(reply, &WireLimits::default()).unwrap();
    frame
        .kind_as_frame_message()
        .unwrap()
        .unpack()
        .messages
        .unwrap()
        .into_iter()
        .map(|message| *message.operation.expect("Receive a view update"))
        .collect()
}

async fn native_case(platform: NativePlatform) -> (Arc<NativeCore>, RefStore) {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let actions = component_explorer::registry::<false>().unwrap();
    let core = NativeCore::builder(platform, ctx, actions).build();
    let mut view = RefStore::new();
    let catalog = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    assert!(view.receive(&catalog));
    tap(&core, &mut view, "concurrent-list").await;
    (core, view)
}

async fn verify_order(platform: NativePlatform, files_first: bool, locale: &str, label: &str) {
    let (core, mut view) = native_case(platform).await;
    let pushed = Arc::new(PushedFrame::default());
    core.set_frame_listener(pushed.clone());
    command(&view, "File");
    assert_eq!(named(&view, "next-file")["text"], "Notes");

    // Hold the rendered language reply while the application refreshes its files.
    let language = reply_for_tap(&core, &view, &format!("language-{locale}")).await;
    let files = reply_for_tap(&core, &view, "refresh-file-list").await;
    if !files_first {
        assert!(view.receive(&language));
        command(&view, label);
        assert_eq!(named(&view, "next-file")["text"], "Notes");
    }
    assert_eq!(core.push_ops(operations(&files)).unwrap(), 1);
    let files = pushed.0.lock().unwrap().take().unwrap();
    assert!(view.receive(&files));
    assert_eq!(named(&view, "next-file")["text"], "Archive");
    if files_first {
        command(&view, "File");
        assert!(view.receive(&language));
    }
    command(&view, label);
    let root = named(&view, "language-case");
    assert_eq!(root["props"]["LANG"], locale);
    assert_eq!(
        root["props"]["DIR"],
        if locale == "ar" { "rtl" } else { "ltr" }
    );
    assert_eq!(named(&view, "next-file")["text"], "Archive", "{platform:?}");
    assert_eq!(named(&view, "private-file-name")["text"], "File");
}

#[valtron_test]
async fn local_file_push_arrives_after_the_language_reply() {
    for platform in PLATFORMS {
        for (locale, label) in [("fr", "Fichier"), ("ar", "ملف")] {
            verify_order(platform, false, locale, label).await;
        }
    }
}

#[valtron_test]
async fn local_language_reply_arrives_after_the_file_push() {
    for platform in PLATFORMS {
        for (locale, label) in [("fr", "Fichier"), ("ar", "ملف")] {
            verify_order(platform, true, locale, label).await;
        }
    }
}

#[valtron_test]
async fn disposed_local_controls_do_not_update_the_reopened_view() {
    for platform in PLATFORMS {
        let (core, mut view) = native_case(platform).await;
        let (action, event) = input_for_tap(&view, "language-fr");
        let delayed = core
            .trigger(action.clone(), event.clone())
            .await
            .unwrap()
            .unwrap();
        tap(&core, &mut view, "show-catalog").await;
        let disposed = core
            .trigger(action.clone(), event.clone())
            .await
            .unwrap()
            .unwrap();
        let frame = read_frame(&disposed, &WireLimits::default()).unwrap();
        let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
        assert_eq!(
            messages.get(0).control().unwrap().error().unwrap().code(),
            ErrorCode::InvalidInput
        );
        tap(&core, &mut view, "concurrent-list").await;
        tap(&core, &mut view, "language-en").await;
        let stale = core.trigger(action, event).await.unwrap().unwrap();
        let frame = read_frame(&stale, &WireLimits::default()).unwrap();
        let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
        assert_eq!(
            messages.get(0).control().unwrap().error().unwrap().code(),
            ErrorCode::InvalidInput
        );

        assert!(view.receive(&delayed));
        let snapshot: Value = serde_json::from_str(&view.snapshot_json()).unwrap();
        let reopened = snapshot["nodes"].as_array().unwrap();
        let command = reopened
            .iter()
            .find(|node| node["props"]["ID"] == "file-command")
            .unwrap();
        assert_eq!(command["text"], "File");
        assert_eq!(command["props"]["A11Y_LABEL"], "File");
    }
}
