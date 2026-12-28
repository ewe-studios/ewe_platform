use crate::clipboard::protocol::{Rejected, Rejection};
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

pub(in crate::clipboard) struct RejectedDesktop(HeadlessDesktop);
impl RejectedDesktop {
    pub(in crate::clipboard) async fn open() -> Self {
        let ctx = foundation_core::env::host();
        ctx.store(foundation_ui_runtime::view::ViewIds::default());
        let mut actions = ActionRegistry::new();
        actions.register(rejected_copy_fixture).unwrap();
        actions.register(reject_sample_copy).unwrap();
        let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
        let view = DesktopView::from_action(&core, "host:rejected_copy_fixture".to_owned())
            .await
            .unwrap();

        Self(HeadlessDesktop::open_with_core(
            view,
            Some(core),
            size(px(320.), px(160.)),
        ))
    }
}
impl Rejection for RejectedDesktop {
    fn initial(&self) -> Option<String> {
        self.0.clipboard_text()
    }
    fn try_copy(&mut self) -> Rejected {
        let sent = self.0.enter_named("copy-rejected");
        Rejected {
            sent,
            error: self.0.surface_error().is_some(),
            text: self.0.clipboard_text(),
            writes: self.0.clipboard_write_count(),
            requests: self.0.clipboard_request_count(),
        }
    }
}
