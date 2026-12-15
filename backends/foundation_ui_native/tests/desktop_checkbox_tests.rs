use foundation_core::valtron::valtron_test;
use foundation_ui::shared::ui_base::CheckState;
use foundation_ui_native::{desktop::DesktopView, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, RenderPlatform, ViewIds},
};
use foundation_ui_wire::{NodeKind, OwnedFrame, WireLimits};

struct Checkboxes;

#[foundation_ui_runtime::view_defaults(name = "desktop_checkbox_contract")]
impl RenderPlatform for Checkboxes {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(
            ctx,
            html! {
                <Stack id="selection">
                    <Checkbox id="all-files" a11y_label="All files"
                              checked={false} indeterminate={true} on:change={Checkboxes} />
                    <Checkbox id="locked-files" a11y_label="Locked files"
                              checked={true} indeterminate={false} enabled={false}
                              on:change={Checkboxes} />
                </Stack>
            },
        )
        .await
    }
}

// WHY: The desktop host must keep a mixed checkbox and its named action.
// WHAT: Mount mixed and locked checkboxes from the portable frame.
#[valtron_test]
async fn desktop_mounts_named_checkboxes() {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    let mut actions = ActionRegistry::new();
    actions
        .register(Checkboxes)
        .expect("Register the checkbox view");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = core
        .open_index::<Checkboxes>()
        .await
        .expect("Open the checkbox view");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify the checkbox frame");
    let view = DesktopView::from_frame(&frame, &limits).expect("Mount the checkbox frame");
    let [mixed, locked] = view.root().children() else {
        panic!("Expected two checkboxes");
    };
    assert_eq!(mixed.kind(), NodeKind::CHECKBOX);
    assert_eq!(mixed.name(), Some("all-files"));
    assert_eq!(mixed.label(), Some("All files"));
    assert_eq!(mixed.checkbox_state(), Some(CheckState::Indeterminate));
    let (action, input) = mixed.checkbox_action().expect("Offer the checkbox change");
    assert_eq!(action, "host:desktop_checkbox_contract");
    assert_eq!(input.event_name, "change");
    assert_eq!(input.value, "true");
    assert!(input.checked);
    assert_eq!(locked.kind(), NodeKind::CHECKBOX);
    assert_eq!(locked.name(), Some("locked-files"));
    assert_eq!(locked.checkbox_state(), Some(CheckState::Checked));
    assert_eq!(locked.checkbox_action(), None);
}
