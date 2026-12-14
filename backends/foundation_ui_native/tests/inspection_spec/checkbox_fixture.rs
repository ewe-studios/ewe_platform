//! Keep a named mixed checkbox open for native accessibility inspection.

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::Mutex;

    use foundation_ui::shared::ui_base::CheckState;
    use foundation_ui_native::{
        desktop::{run_action, GeneratedTheme, LaunchAssets, TitlebarOptions, WindowOptions},
        NativeCore, NativePlatform,
    };
    use foundation_ui_runtime::{
        action::{ActionRegistry, ActionResult, Context, Interaction, Origin},
        html,
        view::{index_content, place, template_types::Html, RenderPlatform, Target, ViewIds},
    };
    use foundation_ui_wire::PlacementKind;

    const ID: &str = "all-files";

    struct CheckboxView;

    fn checkbox(state: CheckState) -> Html {
        let checked = state == CheckState::Checked;
        let mixed = state == CheckState::Indeterminate;
        html! {
            <Stack width="100%" height="100%">
                <Checkbox id="all-files" a11y_label="All files" checked={checked}
                          indeterminate={mixed} on:change={CheckboxView} />
            </Stack>
        }
    }

    #[foundation_ui_runtime::view_defaults(name = "checkbox_observer_fixture")]
    impl RenderPlatform for CheckboxView {
        fn origin() -> Option<Origin> {
            Some(Origin::Host)
        }

        async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
            let state = ctx
                .get::<Mutex<CheckState>>()
                .expect("Install the checkbox state");
            if event.event_name.is_empty() {
                let current = *state.lock().expect("Read the checkbox state");
                return index_content(ctx, checkbox(current)).await;
            }
            assert_eq!(event.event_name, "change");
            let checked = event
                .input_value
                .parse::<bool>()
                .expect("Receive the next checked value");
            let mut state = state.lock().expect("Update the checkbox state");
            *state = if checked {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            };
            place(
                ctx,
                ctx.receiver(),
                PlacementKind::Swap,
                Target::Named(format!("#{ID}")),
                None,
                Some(checkbox(*state)),
                None::<&()>,
            )
        }
    }

    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(Mutex::new(CheckState::Indeterminate));
    let mut actions = ActionRegistry::new();
    actions.register(CheckboxView)?;
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let launch = LaunchAssets::new(
        foundation_resources::bundled_desktop_launch!(),
        "Checkbox observer fixture",
    );
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("Checkbox observer fixture".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    run_action(
        core,
        "host:checkbox_observer_fixture".into(),
        options,
        GeneratedTheme::from_static("", &[]),
        launch,
    )?;
    Ok(())
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn main() {}
