//! Check desktop decoding for current and earlier language frames.

#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{
    desktop::{DesktopDirection, DesktopView},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{
    writer::{write_messages, ClientCaps, FrameHeader, WriterConfig},
    NodeKind, OwnedFrame, Platform, WireLimits,
};

struct LanguageView;

#[foundation_ui_runtime::view_defaults(name = "desktop_language_contract")]
impl RenderPlatform for LanguageView {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(
            ctx,
            html! {
                <Stack id="language-case" lang="ar" dir="rtl">
                    <NavigationTitle>اللغة</NavigationTitle>
                    <Scroll padding="20">
                        <Stack>
                            <SheetTitle>الملفات</SheetTitle>
                            <Text id="private-name" lang="en" dir="ltr">File</Text>
                        </Stack>
                    </Scroll>
                </Stack>
            },
        )
        .await
    }
}

#[valtron_test]
async fn desktop_accepts_a_language_view_from_vocabulary_thirteen_and_current() {
    let mut actions = ActionRegistry::new();
    actions.register(LanguageView).expect("Register the view");
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let limits = WireLimits::default();
    let bytes = core
        .open_index::<LanguageView>()
        .await
        .expect("Open the language view");
    let original = OwnedFrame::new(bytes, &limits).expect("Verify the current frame");
    let current = DesktopView::from_frame(&original, &limits).expect("Decode the current frame");
    assert_eq!(current.root().language(), Some("ar"));
    assert_eq!(
        current.root().direction(),
        Some(DesktopDirection::RightToLeft)
    );

    let frame = original.view();
    let messages = frame
        .kind_as_frame_message()
        .expect("Read the view message")
        .unpack()
        .messages
        .expect("Read the placements");
    let (bytes, _) = write_messages(
        messages,
        &ClientCaps {
            vocabulary_version: 13,
            ..ClientCaps::native_current(Platform::Desktop)
        },
        FrameHeader {
            stream_id: 1,
            sequence_id: 1,
            ack: 0,
        },
        &WriterConfig::default(),
    )
    .expect("Write the view for an earlier peer");
    let older = OwnedFrame::new(bytes, &limits).expect("Verify the older frame");
    let older = DesktopView::from_frame(&older, &limits).expect("Decode the older frame");
    assert_eq!(older.root().language(), None);
    assert_eq!(older.root().direction(), None);

    for root in [current.root(), older.root()] {
        let [heading, scroll] = root.children() else {
            panic!("Expected a native heading and scroll area");
        };
        assert_eq!(heading.kind(), NodeKind::NAVIGATION_TITLE);
        assert_eq!(heading.text(), Some("اللغة"));
        assert_eq!(scroll.kind(), NodeKind::SCROLL);
        assert_eq!(scroll.padding().map(|value| value.value), Some(20.0));
        let [heading, name] = scroll.children()[0].children() else {
            panic!("Expected a sheet title and a private filename");
        };
        assert_eq!(heading.kind(), NodeKind::SHEET_TITLE);
        assert_eq!(name.text(), Some("File"));
    }
}
