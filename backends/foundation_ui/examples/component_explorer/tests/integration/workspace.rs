use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::{named, tap};

const COUNT: &str = "workspace-selections";

#[valtron_test]
async fn tab_and_overflow_choices_share_one_selected_workspace() {
    for platform in [
        NativePlatform::Desktop,
        NativePlatform::Ios,
        NativePlatform::Android,
    ] {
        let ctx = foundation_core::env::host();
        component_explorer::install(&ctx);
        let core = NativeCore::builder(
            platform,
            ctx,
            component_explorer::registry::<false>().unwrap(),
        )
        .build();
        let initial = core
            .trigger(
                "host:component_catalog".into(),
                EventInput::receiving_view(),
            )
            .await
            .unwrap()
            .unwrap();
        let mut view = RefStore::new();
        assert!(view.receive(&initial));
        tap(&core, &mut view, "workspace-return").await;
        let notes = named(&view, "workspace-notes-draft");
        assert_eq!(
            named(&view, "workspace-tab-notes")["props"]["CHECKED"],
            "true"
        );
        tap(&core, &mut view, "workspace-tab-photos").await;
        assert_eq!(
            named(&view, "workspace-notes-panel")["props"]["HIDDEN"],
            "true"
        );
        assert_eq!(
            named(&view, "workspace-tab-photos")["props"]["CHECKED"],
            "true"
        );
        tap(&core, &mut view, "workspace-tab-notes").await;
        assert_eq!(
            named(&view, "workspace-notes-panel")["props"]["HIDDEN"],
            "false"
        );
        assert_eq!(named(&view, "workspace-notes-draft"), notes);
        assert_eq!(named(&view, COUNT)["text"], "Tab changes: 2");
        tap(&core, &mut view, "show-catalog").await;
        tap(&core, &mut view, "workspace-overflow").await;
        assert_eq!(
            named(&view, "workspace-overflow-notes")["props"]["CHECKED"],
            "true"
        );
        tap(&core, &mut view, "workspace-tab-photos").await;
        tap(&core, &mut view, "workspace-more").await;
        tap(&core, &mut view, "workspace-overflow-notes").await;
        assert_eq!(
            named(&view, "workspace-overflow-notes")["props"]["CHECKED"],
            "true"
        );
        assert_eq!(
            named(&view, "workspace-tab-photos")["props"]["CHECKED"],
            "false"
        );
        assert_eq!(named(&view, "workspace-menu")["props"]["HIDDEN"], "true");
        assert_eq!(named(&view, COUNT)["text"], "Tab changes: 2");
    }
}

#[cfg(feature = "desktop")]
#[valtron_test]
async fn desktop_decodes_the_tab_strip_and_its_named_selection_update() {
    use foundation_ui_native::desktop::DesktopView;
    use foundation_ui_wire::{OwnedFrame, WireLimits};

    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let core = NativeCore::builder(
        NativePlatform::Desktop,
        ctx,
        component_explorer::registry::<false>().unwrap(),
    )
    .build();
    let initial = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    let mut reference = RefStore::new();
    assert!(reference.receive(&initial));
    let (open, input) = super::input_for_tap(&reference, "workspace-return");
    let initial = core.trigger(open, input).await.unwrap().unwrap();
    assert!(reference.receive(&initial));
    let limits = WireLimits::default();
    let initial = OwnedFrame::new(initial, &limits).unwrap();
    let mut desktop = DesktopView::from_frame(&initial, &limits).unwrap();
    let (action, input) = super::input_for_tap(&reference, "workspace-tab-photos");
    let update = core.trigger(action, input).await.unwrap().unwrap();
    let update = OwnedFrame::new(update, &limits).unwrap();
    desktop.apply_frame(&update, &limits).unwrap();
}
