mod catalog;
mod collection;
mod experience;
mod local_overlap;
mod order;
mod panels;

#[cfg(feature = "server")]
mod server_sessions;
mod settings;
mod story_catalog;
mod workspace;

use component_explorer::language::CASES;
use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;
use serde_json::Value;

fn named(store: &RefStore, name: &str) -> Value {
    let snapshot: Value =
        serde_json::from_str(&store.snapshot_json()).expect("Read the view snapshot");
    assert_eq!(snapshot["reports"], serde_json::json!([]));
    snapshot["nodes"]
        .as_array()
        .expect("Read the native nodes")
        .iter()
        .find(|node| node["props"]["ID"] == name)
        .unwrap_or_else(|| panic!("Find {name} in the view"))
        .clone()
}

fn input_for_tap(store: &RefStore, name: &str) -> (String, EventInput) {
    let control = named(store, name);
    let action = control["actions"]["TAP"]
        .as_str()
        .expect("Read the named action");
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
    event.event_name = "tap".into();
    event.value = control["props"]["VALUE"]
        .as_str()
        .unwrap_or_default()
        .into();
    (action.into(), event)
}

async fn reply_for_tap(core: &NativeCore, store: &RefStore, name: &str) -> Vec<u8> {
    let (action, event) = input_for_tap(store, name);
    core.trigger(action, event)
        .await
        .unwrap()
        .expect("Receive a reply")
}

async fn tap(core: &NativeCore, store: &mut RefStore, name: &str) {
    let frame = reply_for_tap(core, store, name).await;
    assert!(store.receive(&frame));
}

fn command(store: &RefStore, expected: &str) {
    let control = named(store, "file-command");
    assert_eq!(control["kind"], "BUTTON");
    assert_eq!(control["text"], expected);
    assert_eq!(control["props"]["A11Y_LABEL"], expected);
    assert_eq!(control["actions"]["TAP"], "host:open_language_file");
}

#[valtron_test]
async fn named_cases_use_the_application_frames_and_keep_private_values() {
    for platform in [
        NativePlatform::Desktop,
        NativePlatform::Ios,
        NativePlatform::Android,
    ] {
        for case in CASES {
            let ctx = foundation_core::env::host();
            component_explorer::install(&ctx);
            let registry = component_explorer::registry::<false>().unwrap();
            let core = NativeCore::builder(platform, ctx, registry).build();
            let mut store = RefStore::new();
            let full = core
                .trigger(
                    "host:component_catalog".into(),
                    EventInput::receiving_view(),
                )
                .await
                .unwrap()
                .expect("Receive the catalog");
            assert!(store.receive(&full));
            tap(&core, &mut store, case.name).await;
            match case.name {
                "focused-command" => {
                    command(&store, "File");
                    tap(&core, &mut store, "language-fr").await;
                    command(&store, "Fichier");
                    assert_eq!(named(&store, "files-heading")["text"], "Fichiers");
                    assert_eq!(named(&store, "photo-counter")["text"], "Photo 2 sur 5");
                    tap(&core, &mut store, "file-command").await;
                    assert_eq!(
                        named(&store, "file-menu-count")["text"],
                        "Ouvertures du menu Fichier : 1"
                    );
                    tap(&core, &mut store, "show-catalog").await;
                    assert_eq!(
                        named(&store, "catalog-title")["text"],
                        "Explorateur de composants"
                    );
                    tap(&core, &mut store, case.name).await;
                    command(&store, "Fichier");
                    tap(&core, &mut store, "language-ar").await;
                    command(&store, "ملف");
                    let layout = named(&store, "language-case");
                    assert_eq!(layout["props"]["LANG"], "ar");
                    assert_eq!(layout["props"]["DIR"], "rtl");
                    assert_eq!(named(&store, "private-file-name")["text"], "File");
                    tap(&core, &mut store, "language-en").await;
                    command(&store, "File");
                    let layout = named(&store, "language-case");
                    assert_eq!(layout["props"]["LANG"], "en");
                    assert_eq!(layout["props"]["DIR"], "ltr");
                    assert_eq!(named(&store, "files-heading")["text"], "Files");
                }
                "missing-command" => {
                    tap(&core, &mut store, "language-fr").await;
                    command(&store, "File");
                    tap(&core, &mut store, "file-command").await;
                    assert_eq!(
                        named(&store, "file-menu-count")["text"],
                        "Ouvertures du menu Fichier : 1"
                    );
                }
                "updated-list" => {
                    command(&store, "Fichier");
                    tap(&core, &mut store, "refresh-file-list").await;
                    assert_eq!(named(&store, "next-file")["text"], "Archive");
                    command(&store, "Fichier");
                }
                "concurrent-list" => {
                    tap(&core, &mut store, "refresh-file-list").await;
                    tap(&core, &mut store, "language-fr").await;
                    assert_eq!(named(&store, "next-file")["text"], "Archive");
                    command(&store, "Fichier");
                }
                "photo-order" => {
                    tap(&core, &mut store, "language-ja").await;
                    assert_eq!(named(&store, "photo-counter")["text"], "5枚中2枚目");
                    assert_eq!(
                        named(&store, "selected-photo")["text"],
                        "選択中の写真：2枚目"
                    );
                }
                "private-name" => {
                    tap(&core, &mut store, "language-fr").await;
                    command(&store, "Fichier");
                    assert_eq!(named(&store, "private-file-name")["text"], "File {draft}");
                }
                "missing-counter" => {
                    tap(&core, &mut store, "language-fr").await;
                    command(&store, "Fichier");
                    assert_eq!(named(&store, "photo-counter")["text"], "Photo 2 of 5");
                }
                name => panic!("Add frame checks for {name}"),
            }
            if case.name != "private-name" {
                assert_eq!(named(&store, "private-file-name")["text"], "File");
            }
        }
    }
}
