//! Check desktop decoding for current and earlier language frames.

#![cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]

#[cfg(feature = "desktop-headless-tests")]
mod calendar_colors;
#[cfg(feature = "desktop-headless-tests")]
mod catalog_actions;
mod collection_catalog;
mod collection_input;
mod collections;
mod content;
#[cfg(feature = "desktop-headless-tests")]
mod date_picker;
mod dialog;
#[cfg(feature = "desktop-headless-tests")]
mod editor_input;
#[cfg(feature = "desktop-headless-tests")]
mod external_links;
mod fields;
#[cfg(feature = "desktop-headless-tests")]
mod forms_keyboard;
#[cfg(feature = "desktop-headless-tests")]
mod interrupt_catalog;
mod messages;
#[cfg(feature = "desktop-headless-tests")]
mod overlay_triggers;
mod overlays;
#[cfg(feature = "desktop-headless-tests")]
mod server_dialog;
#[cfg(feature = "desktop-headless-tests")]
mod virtual_list;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{
    desktop::{DesktopDirection, DesktopError, DesktopView},
    NativeCore, NativePlatform,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{
    finish_frame, ops,
    writer::{columnar_batch, write_messages, ClientCaps, FrameHeader, WriterConfig},
    CreateNodeT, FrameKindT, FrameMessageT, FrameT, NodeKind, OperationT, OwnedFrame, PlaceT,
    PlacementKind, Platform, PropId, PropValueT, SelectorKind, SetPropT, TargetSelectorT,
    TextValueT, UiOperationT, WireLimits, SCHEMA_VERSION,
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

#[test]
fn desktop_applies_scalar_and_columnar_updates_in_placement_order() {
    let limits = WireLimits::default();
    let mut view = sample_view(&limits);
    let mut append = placement(
        PlacementKind::Append,
        3,
        [create_node(3, NodeKind::TEXT), ops::set_text(3, "Initial")],
    );
    append.columnar = Some(Box::new(
        columnar_batch(&[
            ops::set_text(3, "Archive").ui,
            text_property(1, PropId::LANG, "ar").ui,
        ])
        .expect("Write mounted rows"),
    ));
    let update = desktop_frame(
        [
            text_property(1, PropId::DIR, "rtl"),
            placement(PlacementKind::Remove, 0, []),
            ops::set_text(2, "Stale"),
            append,
        ],
        &limits,
    );

    view.apply_frame(&update, &limits)
        .expect("Apply mixed rows");
    assert_eq!(view.root().id(), 1);
    assert_eq!(view.root().language(), Some("ar"));
    assert_eq!(view.root().direction(), Some(DesktopDirection::RightToLeft));
    let [row] = view.root().children() else {
        panic!("Expected one mounted row");
    };
    assert_eq!(row.id(), 3);
    assert_eq!(row.text(), Some("Archive"));
}

#[test]
fn desktop_rejects_an_invalid_mixed_update_without_partial_changes() {
    let limits = WireLimits::default();
    let mut view = sample_view(&limits);
    let invalid = desktop_frame(
        [
            ops::set_text(2, "Never committed"),
            placement(PlacementKind::Append, 3, [create_node(3, NodeKind::TEXT)]),
            text_property(1, PropId::DIR, "sideways"),
        ],
        &limits,
    );
    assert!(matches!(
        view.apply_frame(&invalid, &limits),
        Err(DesktopError::Frame { detail }) if detail == "Invalid desktop reading direction"
    ));
    let [row] = view.root().children() else {
        panic!("An invalid update changed the number of rows");
    };
    assert_eq!(row.id(), 2);
    assert_eq!(row.text(), Some("Notes"));
    assert_eq!(view.root().direction(), None);

    let no_target = desktop_frame([ops::set_text(0, "No mounted node")], &limits);
    assert!(matches!(
        view.apply_frame(&no_target, &limits),
        Err(DesktopError::Frame { .. })
    ));
    let unsupported = desktop_frame([create_node(5, NodeKind::TEXT)], &limits);
    assert!(matches!(
        view.apply_frame(&unsupported, &limits),
        Err(DesktopError::Unsupported { .. })
    ));
}

fn sample_view(limits: &WireLimits) -> DesktopView {
    let frame = desktop_frame(
        [placement(
            PlacementKind::FullView,
            1,
            [
                create_node(1, NodeKind::STACK),
                create_node(2, NodeKind::TEXT),
                ops::set_text(2, "Notes"),
                ops::append_child(1, 2),
            ],
        )],
        limits,
    );
    DesktopView::from_frame(&frame, limits).expect("Mount the sample view")
}

fn desktop_frame(
    operations: impl IntoIterator<Item = OperationT>,
    limits: &WireLimits,
) -> OwnedFrame {
    let mut body = FrameMessageT::default();
    body.messages = Some(operations.into_iter().map(ops::message).collect());
    let mut frame = FrameT::default();
    frame.schema_version = SCHEMA_VERSION;
    frame.kind = FrameKindT::FrameMessage(Box::new(body));
    OwnedFrame::new(finish_frame(&frame).expect("Encode the view frame"), limits)
        .expect("Verify the view frame")
}

fn placement(
    kind: PlacementKind,
    root: u32,
    operations: impl IntoIterator<Item = OperationT>,
) -> OperationT {
    let mut place = PlaceT::default();
    place.kind = kind;
    place.root_node = root;
    if kind != PlacementKind::FullView {
        let mut target = TargetSelectorT::default();
        if kind == PlacementKind::Remove {
            target.node_id = 2;
        } else {
            target.kind = SelectorKind::Receiving;
        }
        place.target = Some(Box::new(target));
    }
    let operations: Vec<_> = operations.into_iter().collect();
    if !operations.is_empty() {
        place.operations = Some(operations);
    }
    let mut operation = OperationT::default();
    operation.ui = UiOperationT::Place(Box::new(place));
    operation
}

fn create_node(id: u32, kind: NodeKind) -> OperationT {
    let mut node = CreateNodeT::default();
    node.node_id = id;
    node.kind = kind;
    let mut operation = OperationT::default();
    operation.ui = UiOperationT::CreateNode(Box::new(node));
    operation
}

fn text_property(id: u32, prop: PropId, text: &str) -> OperationT {
    let mut value = TextValueT::default();
    value.v = Some(text.into());
    let mut row = SetPropT::default();
    row.node_id = id;
    row.prop = prop;
    row.value = PropValueT::Text(Box::new(value));
    let mut operation = OperationT::default();
    operation.ui = UiOperationT::SetProp(Box::new(row));
    operation
}

struct DesktopSearchView;

#[foundation_ui_runtime::view_defaults(name = "desktop_search_contract")]
impl RenderPlatform for DesktopSearchView {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(
            ctx,
            html! {
                <Stack>
                    <SearchInput id="find" a11y_label="Find components" placeholder="Find"
                                 value="Checkbox" on:change={DesktopSearchView}/>
                </Stack>
            },
        )
        .await
    }
}

// WHY: The component catalog starts with a search field.
// WHAT: Keep its portable name, value, placeholder, and change action.
#[valtron_test]
async fn desktop_mounts_a_named_search_field() {
    let mut actions = ActionRegistry::new();
    actions
        .register(DesktopSearchView)
        .expect("Register the view");
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = core
        .open_index::<DesktopSearchView>()
        .await
        .expect("Open the search view");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify the search frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount the search frame");
    let [field] = view.root().children() else {
        panic!("Expected one search field");
    };
    assert_eq!(field.kind(), NodeKind::SEARCH_INPUT);
    assert_eq!(field.name(), Some("find"));
    assert_eq!(field.label(), Some("Find components"));
    assert_eq!(field.placeholder(), Some("Find"));
    assert_eq!(field.value(), Some("Checkbox"));
    assert_eq!(field.change_action(), Some("host:desktop_search_contract"));
}

// WHY: An idempotent action can succeed without changing the mounted view.
// WHAT: Apply an empty reply and still require a complete initial view.
#[test]
fn desktop_accepts_an_empty_reply_for_a_mounted_view() {
    let limits = WireLimits::default();
    let frame = desktop_frame([], &limits);
    assert!(DesktopView::from_frame(&frame, &limits).is_err());

    let mut view = sample_view(&limits);
    view.apply_frame(&frame, &limits)
        .expect("Accept the empty action reply");
    let [text] = view.root().children() else {
        panic!("Expected the mounted text");
    };
    assert_eq!(text.text(), Some("Notes"));
}

struct DesktopCancelView;

#[foundation_ui_runtime::view_defaults(name = "desktop_cancel_contract")]
impl RenderPlatform for DesktopCancelView {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(
            ctx,
            html! {
                <Stack>
                    <Modal id="confirm" a11y_label="Confirm">
                        <CancelButton id="dismiss" value="keep-editing"
                                      on:tap={DesktopCancelView}>Keep editing</CancelButton>
                    </Modal>
                </Stack>
            },
        )
        .await
    }
}

// WHY: A desktop dialog needs to bind its public cancel control.
// WHAT: Mount the cancel control and verify its named tap action.
#[valtron_test]
async fn desktop_mounts_a_cancel_button_with_a_tap_binding() {
    let mut actions = ActionRegistry::new();
    actions
        .register(DesktopCancelView)
        .expect("Register the dialog view");
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = core
        .open_index::<DesktopCancelView>()
        .await
        .expect("Open the dialog view");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify the dialog frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount the dialog frame");
    let [dialog] = view.root().children() else {
        panic!("Expected one dialog");
    };
    let [cancel] = dialog.children() else {
        panic!("Expected one cancel button");
    };
    assert_eq!(cancel.kind(), NodeKind::CANCEL_BUTTON);
    assert_eq!(cancel.name(), Some("dismiss"));
    let (reference, event) = cancel.tap_action().expect("Offer the cancel action");
    assert_eq!(reference, "host:desktop_cancel_contract");
    assert_eq!(event.event_name, "tap");
    assert_eq!(event.value, "keep-editing");
}
