//! Check how a shared image frame resolves a private desktop resource.

use std::{path::Path, sync::Arc};

use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_resources::BundledLaunchAssets;
use foundation_ui_native::{
    desktop::{DesktopView, LaunchAssets},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{NodeKind, OwnedFrame, WireLimits};

fn context() -> Ctx {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the fixture effects");
    ctx.store(ViewIds::range(1, u32::MAX));
    ctx
}

struct ImageView;

#[foundation_ui_runtime::view_defaults(name = "image_index")]
impl RenderPlatform for ImageView {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(
            ctx,
            html! {
                <Stack id="image-view">
                    <Image id="private-image" source="private-key-1" a11y_label="Private picture" />
                    <Image id="unknown-image" source="file:///gallery/unknown.jpg" />
                </Stack>
            },
        )
        .await
    }
}

#[valtron_test]
async fn desktop_images_resolve_only_registered_resource_keys() {
    let mut actions = ActionRegistry::new();
    actions
        .register(ImageView)
        .expect("register the shared image view");
    let core = NativeCore::builder(NativePlatform::Desktop, context(), actions).build();
    let bytes = core
        .open_index::<ImageView>()
        .await
        .expect("open the image view");

    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("workspace root");
    let directory = workspace.join(".gallery-acceptance.local");
    std::fs::create_dir_all(&directory).expect("prepare the worktree fixture directory");
    let fixture = tempfile::tempdir_in(directory).expect("create private test storage");
    let path = fixture.path().join("image.jpg");
    let artwork = include_bytes!(
        "../../../../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design/coast.jpg"
    );
    std::fs::write(&path, artwork).expect("write the private image");
    let private_path = path.to_str().expect("fixture path is UTF-8");
    assert!(!bytes
        .windows(private_path.len())
        .any(|part| part == private_path.as_bytes()));

    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("verify the native image frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("decode the shared image nodes");
    let nodes = view.root().children();
    assert_eq!(nodes.len(), 2);
    let image = &nodes[0];
    assert_eq!(image.kind(), NodeKind::IMAGE);
    assert_eq!(image.name(), Some("private-image"));
    assert_eq!(image.label(), Some("Private picture"));
    assert_eq!(image.image_source(), Some("private-key-1"));

    let launch = LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!(
                "../../../../../.workbenches/ewe_desktop_ui/stories/03-browse-image-gallery/design/gallery.png"
            ),
            light: 0,
            dark: 0,
        },
        "Image fixture",
    );
    assert!(launch.image_path(image).is_none());
    let launch = launch.with_image_paths(move |key| {
        (key == "private-key-1").then(|| Arc::<Path>::from(path.as_path()))
    });
    let approved = launch
        .image_path(image)
        .expect("resolve the registered image");
    assert_eq!(
        std::fs::read(approved).expect("read the registered image"),
        artwork
    );
    assert!(launch.image_path(&nodes[1]).is_none());
}
