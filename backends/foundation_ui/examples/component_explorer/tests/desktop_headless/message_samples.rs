//! Check the actual clipboard side effect from a named sample command.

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

use super::{explorer, type_into};

// WHY: Preview rendering cannot overwrite the clipboard, including on a signed server document.
// WHAT: Type into the sample field and activate the named button in Local and Server.
#[valtron_test]
async fn named_clipboard_copies_only_the_current_sample_value() {
    for server in [false, true] {
        let mut host = explorer(server).await;
        type_into(&mut host, "component-search", "clipboard");
        assert!(host.clipboard_text().is_none());
        assert!(host.enter_named("Clipboard"));
        assert!(host.clipboard_text().is_none());
        type_into(&mut host, "clipboard-input", "sample");
        let entered = host
            .named_value("clipboard-input")
            .expect("Read the edited sample field");
        assert_eq!(entered, "Project brief.pdfsample");
        assert!(host.clipboard_text().is_none());
        assert!(host.enter_named("clipboard-copy"));
        assert_eq!(
            host.clipboard_text().as_deref(),
            Some(entered.as_str()),
            "server = {server}"
        );
        assert_eq!(
            host.named_text("clipboard-confirmation").as_deref(),
            Some("Copied: Project brief.pdfsample")
        );
    }
}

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

// WHY: A rejected application command must leave the simulated clipboard alone.
// WHAT: Send a rejected named copy and inspect host feedback and the clipboard.
#[valtron_test]
async fn named_clipboard_rejection_keeps_the_clipboard_and_reports_the_error() {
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

// WHY: Retry must keep an edited reply, and streaming must update the existing answer in place.
// WHAT: Type and retry, then grow one response while reading an earlier measured row.
#[valtron_test]
async fn named_message_retry_and_streaming_preserve_the_native_draft_and_viewport() {
    for server in [false, true] {
        let mut host = explorer(server).await;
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
        host.scroll_to_offset("message-scroller-conversation", px(-64.));
        let before = host
            .named_bounds("message-scroller-earlier-6")
            .expect("Measure the reading row");
        assert!(host.enter_named("message-scroller-start"));
        assert_eq!(
            host.named_text("message-scroller-reply").as_deref(),
            Some("The sample response")
        );
        assert_eq!(
            host.named_bounds("message-scroller-earlier-6")
                .map(|row| row.top()),
            Some(before.top())
        );
        assert!(host.enter_named("message-scroller-continue"));
        assert_eq!(
            host.named_text("message-scroller-reply").as_deref(),
            Some("The sample response is ready.")
        );
        assert_eq!(
            host.named_bounds("message-scroller-earlier-6")
                .map(|row| row.top()),
            Some(before.top())
        );
    }
}
