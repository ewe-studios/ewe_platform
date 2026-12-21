//! Check Checkbox renderer geometry and desktop link dispatch.

use foundation_ui::components::Button;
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
async fn link_fixture(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    render_link_fixture(ctx)
}

fn render_link_fixture(ctx: &Context) -> ActionResult {
    let link = |name: &'static str, key: &'static str, enabled| {
        Button::new(name, "Terms", "host:link_response")
            .as_link(key)
            .render(enabled)
    };
    let unknown = link("unknown", "https://example.org", true);
    let other = link("other", "terms", true);
    let disabled = link("disabled", "terms", false);
    let rejected = link("rejected", "declined", true);
    let content = foundation_ui_runtime::html! {
        <Stack align="start">{unknown}{other}{disabled}{rejected}</Stack>
    };
    full_view(ctx, ctx.receiver(), &content, None::<&()>)
}

#[action(host)]
async fn link_response(ctx: &Context, event: Interaction<()>) -> ActionResult {
    if event.input_value == "declined" {
        return Err(foundation_errstacks::ErrorTrace::new(ActionError::new(
            foundation_ui_wire::ErrorCode::InvalidInput,
            "The application rejects the link",
        )));
    }
    render_link_fixture(ctx)
}

pub(super) struct LinkDriver(HeadlessDesktop);
pub(super) struct Reply {
    pub accepted: bool,
    pub destinations: Vec<String>,
    pub failed: bool,
}
impl LinkDriver {
    pub(super) async fn open() -> Self {
        let ctx = foundation_core::env::host();
        ctx.store(foundation_ui_runtime::view::ViewIds::default());
        let mut actions = ActionRegistry::new();
        actions.register(link_fixture).unwrap();
        actions.register(link_response).unwrap();
        let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
        let view = DesktopView::from_action(&core, "host:link_fixture".into())
            .await
            .unwrap();
        let mut launch = component_explorer::desktop_assets::launch_assets();
        for name in ["unknown", "disabled"] {
            launch = launch.with_external_link(name, "terms", "https://github.com");
        }
        launch = launch.with_external_link("rejected", "declined", "https://github.com");
        let host = HeadlessDesktop::open_with_launch(
            view,
            Some(core),
            size(px(480.), px(480.)),
            component_explorer::desktop_assets::native_theme().unwrap(),
            &launch,
            true,
        );

        Self(host)
    }
    pub(super) fn visible_terms_links(&self) -> [bool; 4] {
        ["disabled", "unknown", "other", "rejected"].map(|name| self.0.named_bounds(name).is_some())
    }
    pub(super) fn try_unavailable_links(&mut self) -> [Reply; 4] {
        let host = &mut self.0;
        let point = host.named_bounds("disabled").unwrap().center();
        host.pointer_press(point);
        host.pointer_release(point);
        ["disabled", "unknown", "other", "rejected"].map(|name| {
            let accepted = host.enter_named(name);
            host.redraw();
            Reply {
                accepted,
                destinations: host.take_link_requests(),
                failed: host.surface_error().is_some(),
            }
        })
    }
}
