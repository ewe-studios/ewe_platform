//! Verify exact server image keys through a native server action reply.

use std::{path::Path, sync::Arc};

use foundation_core::valtron::valtron_test;
use foundation_resources::BundledLaunchAssets;
use foundation_ui::components::Picture;
use foundation_ui_native::{
    desktop::{px, size, DesktopView, HeadlessDesktop, LaunchAssets},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};

const ARTWORK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/acceptance/hello/app/public/splash.png"
);
const APPROVED: &str = "approved-thumbnail";

struct ServerIndex;

#[foundation_ui_runtime::view_defaults(name = "desktop_server_image_keys")]
impl RenderPlatform for ServerIndex {
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let approved = Picture::new("server-approved", "Approved thumbnail").render(APPROVED);
        let similar = Picture::new("server-similar", "Unregistered thumbnail")
            .render("approved-thumbnail?different=true");
        let absolute = Picture::new("server-file", "Unregistered local file").render(ARTWORK);
        index_content(ctx, html! { <Stack>{approved}{similar}{absolute}</Stack> }).await
    }
}

fn launch() -> LaunchAssets {
    LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../../acceptance/hello/app/public/splash.png"),
            light: 0,
            dark: 0,
        },
        "Server images",
    )
    .with_image_paths(|_| Some(Arc::from(Path::new(ARTWORK))))
}

// WHY: A server may request an explicitly shared thumbnail without reading local paths.
// WHAT: Mount its actual reply twice and verify default deny and exact-key opt-in.
#[valtron_test]
async fn server_picture_loads_only_an_explicit_exact_asset_key() {
    let server = foundation_core::env::host();
    server.store(ViewIds::default());
    let client = foundation_core::env::host();
    let mut registry = ActionRegistry::new();
    registry.register(ServerIndex).unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, client, ActionRegistry::new())
        .build_with_local_service(server, registry)
        .unwrap();
    let view = DesktopView::from_action(&core, "server:desktop_server_image_keys".into())
        .await
        .unwrap();
    let viewport = size(px(480.), px(400.));
    let default = HeadlessDesktop::open_with_server_assets(
        view.clone(),
        Some(core.clone()),
        viewport,
        &launch(),
    );
    assert_eq!(
        default.image_fallback("server-approved").as_deref(),
        Some("Approved thumbnail")
    );
    let assets =
        launch().with_server_image_paths([(APPROVED.into(), Arc::from(Path::new(ARTWORK)))]);
    let mut shared = HeadlessDesktop::open_with_server_assets(view, Some(core), viewport, &assets);
    shared.redraw();
    assert_eq!(
        shared.resolved_image_path("server-approved").as_deref(),
        Some(Path::new(ARTWORK))
    );
    assert_eq!(shared.image_fallback("server-approved"), None);
    assert_eq!(shared.resolved_image_path("server-similar"), None);
    assert_eq!(
        shared.image_fallback("server-similar").as_deref(),
        Some("Unregistered thumbnail")
    );
    assert_eq!(shared.resolved_image_path("server-file"), None);
    assert_eq!(
        shared.image_fallback("server-file").as_deref(),
        Some("Unregistered local file")
    );
}
