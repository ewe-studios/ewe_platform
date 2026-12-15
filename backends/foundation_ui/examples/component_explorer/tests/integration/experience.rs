use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::{named, tap};

const PLATFORMS: [NativePlatform; 3] = [
    NativePlatform::Desktop,
    NativePlatform::Ios,
    NativePlatform::Android,
];

async fn catalog(platform: NativePlatform) -> (std::sync::Arc<NativeCore>, RefStore) {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let core = NativeCore::builder(
        platform,
        ctx,
        component_explorer::registry::<false>().unwrap(),
    )
    .build();
    let frame = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    let mut view = RefStore::new();
    assert!(view.receive(&frame));
    (core, view)
}

#[valtron_test]
async fn a_missing_image_keeps_its_description_and_does_not_block_navigation() {
    for platform in PLATFORMS {
        let (core, mut view) = catalog(platform).await;
        for (case, source) in [
            ("visual-next-image", "/explorer-media/trend.png"),
            ("visual-description", "/explorer-media/unavailable.png"),
            ("visual-recovery", "/explorer-media/unavailable.png"),
        ] {
            tap(&core, &mut view, case).await;
            let initial = named(&view, "visual-image");
            tap(&core, &mut view, "visual-next").await;
            assert_eq!(named(&view, "visual-image")["props"]["SOURCE"], source);
            assert_eq!(
                named(&view, "visual-description")["text"],
                "A line chart that trends upward across five days."
            );
            tap(&core, &mut view, "visual-next").await;
            assert_eq!(named(&view, "visual-position")["text"], "Image 3 of 3");
            assert_eq!(named(&view, "visual-image")["id"], initial["id"]);
            tap(&core, &mut view, "visual-previous").await;
            tap(&core, &mut view, "visual-previous").await;
            assert_eq!(named(&view, "visual-image"), initial);
            if case == "visual-next-image" {
                tap(&core, &mut view, "visual-change").await;
                assert_eq!(
                    named(&view, "visual-image")["props"]["SOURCE"],
                    "/explorer-media/visits-updated.png"
                );
                assert_eq!(
                    named(&view, "visual-description")["text"],
                    "Visits by day. Monday 4, Tuesday 9, Wednesday 5."
                );
            }
            tap(&core, &mut view, "show-catalog").await;
        }
    }
}

#[valtron_test]
async fn task_dialog_actions_keep_the_draft_and_report_one_terminal_result() {
    for platform in PLATFORMS {
        let (core, mut view) = catalog(platform).await;
        for (case, action, expected, reports) in [
            (
                "interrupt-draft",
                "interrupt-dismiss",
                "Task in progress",
                0,
            ),
            (
                "interrupt-cancel-task",
                "interrupt-cancel-task",
                "Task cancelled",
                1,
            ),
            (
                "interrupt-announcement",
                "interrupt-finish",
                "Task completed",
                1,
            ),
        ] {
            tap(&core, &mut view, case).await;
            let draft = named(&view, "interrupt-draft-input");
            tap(&core, &mut view, "interrupt-open").await;
            let dialog = named(&view, "interrupt-dialog");
            tap(&core, &mut view, action).await;
            assert_eq!(named(&view, "interrupt-status")["text"], expected);
            assert_eq!(
                named(&view, "interrupt-announcements")["text"],
                format!("Task reports: {reports}")
            );
            if case == "interrupt-announcement" {
                assert_eq!(named(&view, "interrupt-dialog")["id"], dialog["id"]);
                tap(&core, &mut view, "interrupt-dismiss").await;
            }
            assert_eq!(named(&view, "interrupt-draft-input"), draft);
            tap(&core, &mut view, "show-catalog").await;
        }
    }
}

#[valtron_test]
async fn retry_and_remove_leave_no_reattachment_after_a_late_result() {
    for platform in PLATFORMS {
        let (core, mut view) = catalog(platform).await;
        for case in ["message-retry", "message-remove", "message-held-retry"] {
            tap(&core, &mut view, case).await;
            let draft = named(&view, "message-draft");
            let status = "message-attachment-status";
            match case {
                "message-retry" => {
                    tap(&core, &mut view, "message-retry-attachment").await;
                    assert_eq!(named(&view, status)["text"], "One file attached");
                    assert_eq!(
                        named(&view, "message-retries")["text"],
                        "Retries accepted: 1"
                    );
                    assert_eq!(
                        named(&view, "message-successes")["text"],
                        "Attachments completed: 1"
                    );
                }
                "message-remove" => {
                    tap(&core, &mut view, "message-remove-attachment").await;
                    assert_eq!(named(&view, status)["text"], "No attachment");
                }
                _ => {
                    tap(&core, &mut view, "message-retry-attachment").await;
                    assert_eq!(named(&view, status)["text"], "Retry in progress");
                    tap(&core, &mut view, "message-remove-attachment").await;
                    tap(&core, &mut view, "message-complete-held").await;
                    assert_eq!(named(&view, status)["text"], "No attachment");
                    assert_eq!(
                        named(&view, "message-successes")["text"],
                        "Attachments completed: 0"
                    );
                }
            }
            assert_eq!(named(&view, "message-draft"), draft);
            tap(&core, &mut view, "show-catalog").await;
        }
    }
}

#[valtron_test]
async fn a_full_message_view_keeps_the_submitted_draft_and_removed_attachment() {
    for platform in PLATFORMS {
        let (core, mut view) = catalog(platform).await;
        tap(&core, &mut view, "message-held-retry").await;
        tap(&core, &mut view, "message-retry-attachment").await;
        tap(&core, &mut view, "message-remove-attachment").await;
        let original = named(&view, "message-draft");
        let mut refresh = EventInput::receiving_view();
        refresh.node_id = u32::try_from(original["id"].as_u64().unwrap()).unwrap();
        refresh.event_name = "submit".into();
        refresh.value = "A private {draft}".into();
        let frame = core
            .trigger("host:refresh_message".into(), refresh)
            .await
            .unwrap()
            .unwrap();
        assert!(view.receive(&frame));
        let recovered = named(&view, "message-draft");
        assert_ne!(recovered["id"], original["id"]);
        assert_eq!(recovered["props"]["VALUE"], "A private {draft}");
        assert_eq!(
            named(&view, "message-attachment-status")["text"],
            "No attachment"
        );

        tap(&core, &mut view, "message-complete-held").await;
        assert_eq!(
            named(&view, "message-attachment-status")["text"],
            "No attachment"
        );
        assert_eq!(
            named(&view, "message-successes")["text"],
            "Attachments completed: 0"
        );
        assert_eq!(named(&view, "message-draft"), recovered);
    }
}
