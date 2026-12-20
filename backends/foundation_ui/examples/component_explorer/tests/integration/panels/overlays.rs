use foundation_core::valtron::valtron_test;
use serde_json::Value;

use super::{
    super::{named, tap},
    open,
};

fn has_node(store: &foundation_ui_wire::reference::RefStore, name: &str) -> bool {
    let snapshot: Value = serde_json::from_str(&store.snapshot_json()).unwrap();
    snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["props"]["ID"] == name)
}

// WHY: Dismissal must preserve the app state and suppress duplicate feedback.
// WHAT: Open the real controls and exercise alert, modal, sheet, and notice actions.
#[valtron_test]
async fn interrupt_details_preserve_work_across_dismissal() {
    let (core, mut alert) = open("Alert").await;
    assert!(has_node(&alert, "alert-reporting"));
    tap(&core, &mut alert, "alert-reporting-dismiss").await;
    assert!(!has_node(&alert, "alert-reporting"));

    let (core, mut confirm) = open("AlertDialog").await;
    tap(&core, &mut confirm, "alert-dialog-draft").await;
    tap(&core, &mut confirm, "alert-dialog-cancel").await;
    assert!(!has_node(&confirm, "alert-dialog-modal"));
    assert_eq!(
        named(&confirm, "alert-dialog-result")["text"],
        "Continuing to edit"
    );
    tap(&core, &mut confirm, "alert-dialog-sync").await;
    tap(&core, &mut confirm, "alert-dialog-confirm").await;
    assert!(has_node(&confirm, "alert-dialog-modal"));
    assert_eq!(
        named(&confirm, "alert-dialog-result")["text"],
        "Cannot close: Process still running"
    );

    let (core, mut notices) = open("Notification").await;
    tap(&core, &mut notices, "notification-first").await;
    let first = named(&notices, "notification-task-one")["id"].clone();
    tap(&core, &mut notices, "notification-first").await;
    assert_eq!(named(&notices, "notification-task-one")["id"], first);
    tap(&core, &mut notices, "notification-second").await;
    assert_eq!(
        named(&notices, "notification-task-two")["text"],
        "Second task cancelled"
    );

    let (core, mut popover) = open("Popover").await;
    tap(&core, &mut popover, "popover-open").await;
    assert!(has_node(&popover, "popover-form"));
    tap(&core, &mut popover, "popover-close").await;
    assert!(!has_node(&popover, "popover-form"));

    let (core, mut sheet) = open("Sheet").await;
    tap(&core, &mut sheet, "sheet-open-end").await;
    assert!(has_node(&sheet, "sheet-end-panel"));
    tap(&core, &mut sheet, "sheet-close").await;
    assert!(!has_node(&sheet, "sheet-end-panel"));
}
