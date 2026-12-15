//! Check clipboard error handling and the measured conversation row on the simulated desktop.

use foundation_core::valtron::valtron_test;
use foundation_ui::components::messages::Clipboard;
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action,
    action::{ActionError, ActionRegistry, ActionResult, Context, Interaction},
    view::full_view,
};

use crate::{
    simulated_message_samples::{open, read_earlier_notes},
    type_into,
};

#[action(host)]
async fn rejected_copy_fixture(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    let content = Clipboard::new("copy-rejected", "Copy text", "host:reject_sample_copy")
        .render("Rejected sample");
    full_view(ctx, ctx.receiver(), &content, None::<&()>)
}

#[action(host)]
async fn reject_sample_copy(_ctx: &Context, _event: Interaction<()>) -> ActionResult {
    Err(foundation_errstacks::ErrorTrace::new(ActionError::new(
        foundation_ui_wire::ErrorCode::InvalidInput,
        "The sample copy was rejected",
    )))
}

#[valtron_test]
async fn rejected_clipboard_command_leaves_the_clipboard_empty_and_reports_the_error() {
    let ctx = foundation_core::env::host();
    ctx.store(foundation_ui_runtime::view::ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions.register(rejected_copy_fixture).unwrap();
    actions.register(reject_sample_copy).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let view = DesktopView::from_action(&core, "host:rejected_copy_fixture".to_owned())
        .await
        .unwrap();
    let mut host = HeadlessDesktop::open_with_core(view, Some(core), size(px(320.), px(160.)));

    assert!(host.clipboard_text().is_none());
    assert!(host.enter_named("copy-rejected"));
    assert!(host.clipboard_text().is_none());
    assert!(host.surface_error().is_some());
}

#[valtron_test]
async fn streaming_keeps_the_top_of_earlier_note_six_after_returning_from_message() {
    const EARLIER_NOTE: &str = "message-scroller-earlier-6";

    for server in [false, true] {
        let mut host = open(server).await;
        assert!(host.enter_named("Message"));
        type_into(&mut host, "message-sample-draft", "sample");
        let draft = host
            .draft_value("message-sample-draft")
            .expect("Read the edited reply draft");
        assert!(draft.ends_with("sample"));
        assert!(host.enter_named("message-retry-file"));
        assert_eq!(
            host.draft_value("message-sample-draft").as_deref(),
            Some(draft.as_str())
        );

        assert!(host.enter_named("panel-back"));
        assert!(host.enter_named("MessageScroller"));
        read_earlier_notes(&mut host);

        let before = host
            .named_bounds(EARLIER_NOTE)
            .expect("Measure the reading row");

        assert!(host.enter_named("message-scroller-start"));
        assert_eq!(
            host.named_text("message-scroller-reply").as_deref(),
            Some("The sample response")
        );
        assert_eq!(
            host.named_bounds(EARLIER_NOTE).map(|row| row.top()),
            Some(before.top()),
            "Opening chunk, server = {server}"
        );

        assert!(host.enter_named("message-scroller-continue"));
        assert_eq!(
            host.named_text("message-scroller-reply").as_deref(),
            Some("The sample response is ready.")
        );
        assert_eq!(
            host.named_bounds(EARLIER_NOTE).map(|row| row.top()),
            Some(before.top()),
            "Next chunk, server = {server}"
        );
    }
}
