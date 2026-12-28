//! Verify `Shell` native motion positioning, transition, spring, reduce-motion, and static-preview rules.

use std::{sync::Mutex, time::Duration};

use foundation_core::valtron::valtron_test;
use foundation_resources::BundledLaunchAssets;
use foundation_ui_native::{
    NativeCore, NativePlatform,
    desktop::{DesktopView, GeneratedTheme, HeadlessDesktop, LaunchAssets, px, size},
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{RenderPlatform, ViewIds, index_content, template_types::Html},
};
use foundation_ui_wire::{OwnedFrame, WireLimits};

#[derive(Clone, Copy)]
struct MotionFixtureState {
    active: bool,
    spring: bool,
    generation: u64,
    static_preview: bool,
}

struct MotionFixture(Mutex<MotionFixtureState>);
struct MotionIndex;
struct MotionAction;

fn render_fixture(state: MotionFixtureState) -> Html {
    let stage_class = if state.static_preview {
        "shell-motion-stage static-preview"
    } else {
        "shell-motion-stage"
    };
    let card_class = format!(
        "shell-motion-card {} {} shell-motion-gen-{}",
        if state.active {
            "shell-motion-active"
        } else {
            "shell-motion-resting"
        },
        if state.spring {
            "shell-motion-spring"
        } else {
            "shell-motion-transition"
        },
        state.generation
    );
    html! {
        <Stack id="motion-root">
            <Button id="motion-spring" value="spring" on:tap={MotionAction}>"Spring"</Button>
            <Button id="motion-transition" value="transition" on:tap={MotionAction}>"Transition"</Button>
            <Button id="motion-run" value="toggle" on:tap={MotionAction}>"Run motion"</Button>
            <Button id="motion-reload" value="reload" on:tap={MotionAction}>"Reload motion"</Button>
            <Stack id="shell-motion-stage" class={stage_class}>
                <Text id="shell-motion-open-label" class="shell-pos-20-18">"OPEN"</Text>
                <Text id="shell-motion-live-label" class="shell-pos-200-18">"LIVE TICK"</Text>
                <Stack id="shell-motion-card" class={card_class}>
                    <Text id="shell-motion-card-sym">"AAPL"</Text>
                </Stack>
                <Text id="shell-motion-stage-caption" class="shell-pos-20-144">
                    "Native frames interpolate the card."
                </Text>
            </Stack>
        </Stack>
    }
}

#[foundation_ui_runtime::view_defaults(name = "desktop_shell_motion_index")]
impl RenderPlatform for MotionIndex {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let state = *ctx
            .get::<MotionFixture>()
            .expect("Read motion fixture")
            .0
            .lock()
            .expect("Lock motion fixture");
        index_content(ctx, render_fixture(state)).await
    }
}

#[foundation_ui_runtime::view_defaults(name = "desktop_shell_motion_action")]
impl RenderPlatform for MotionAction {
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        let next = {
            let fixture = ctx.get::<MotionFixture>().expect("Read motion fixture");
            let mut state = fixture.0.lock().expect("Lock motion fixture");
            match event.input_value.as_str() {
                "spring" => state.spring = true,
                "transition" => state.spring = false,
                "toggle" => state.active = !state.active,
                "reload" => {
                    state.spring = false;
                    state.active = false;
                    state.generation += 1;
                }
                _ => {}
            }
            *state
        };
        index_content(ctx, render_fixture(next)).await
    }
}

fn open_motion_fixture(static_preview: bool) -> HeadlessDesktop {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(MotionFixture(Mutex::new(MotionFixtureState {
        active: false,
        spring: false,
        generation: 0,
        static_preview,
    })));
    let mut actions = ActionRegistry::new();
    actions
        .register(MotionIndex)
        .expect("Register motion index");
    actions
        .register(MotionAction)
        .expect("Register motion action");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = foundation_core::valtron::block_on_future_scoped(core.open_index::<MotionIndex>())
        .expect("Open motion fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify motion frame");
    let desktop_view = DesktopView::from_frame(&frame, &limits).expect("Mount motion view");
    let manifest = r#"{
        "shell-motion-stage": {
            "fill-width": ["true", "true"],
            "height": ["176", "176"],
            "min-height": ["176", "176"]
        }
    }"#;
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(manifest)
        .expect("Compile motion test theme");
    let launch = LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../../acceptance/hello/app/public/splash.png"),
            light: 0,
            dark: 0,
        },
        "Shell motion fixture",
    );
    HeadlessDesktop::open_with_launch_and_platform_text(
        desktop_view,
        Some(core),
        size(px(640.), px(480.)),
        theme,
        &launch,
        true,
    )
}

#[valtron_test]
fn shell_motion_positions_text_labels_and_interpolates_spring_and_transition() {
    let mut desktop = open_motion_fixture(false);

    let stage = desktop
        .named_bounds("shell-motion-stage")
        .expect("Measure motion stage");
    let open_label = desktop
        .named_bounds("shell-motion-open-label")
        .expect("Measure OPEN label");
    let live_label = desktop
        .named_bounds("shell-motion-live-label")
        .expect("Measure LIVE TICK label");
    let caption = desktop
        .named_bounds("shell-motion-stage-caption")
        .expect("Measure stage caption");

    assert!((f32::from(open_label.origin.x - stage.origin.x) - 20.0).abs() <= 2.0);
    assert!((f32::from(open_label.origin.y - stage.origin.y) - 18.0).abs() <= 2.0);
    assert!((f32::from(live_label.origin.x - stage.origin.x) - 200.0).abs() <= 2.0);
    assert!((f32::from(live_label.origin.y - stage.origin.y) - 18.0).abs() <= 2.0);
    assert!((f32::from(caption.origin.x - stage.origin.x) - 20.0).abs() <= 2.0);
    assert!((f32::from(caption.origin.y - stage.origin.y) - 144.0).abs() <= 2.0);

    // Switch to spring mode, wait 5 seconds idle, then trigger motion.
    assert!(desktop.invoke_named("motion-spring"));
    desktop.advance_animation(Duration::from_secs(5));
    assert!(desktop.invoke_named("motion-run"));

    // On the retarget frame, the card stays at OPEN instead of teleporting across the 5 s gap.
    let at_start = desktop
        .named_bounds("shell-motion-card")
        .expect("Measure card at retarget");
    let start_left = f32::from(at_start.origin.x - stage.origin.x);
    assert!(
        (start_left - 20.0).abs() <= 2.0,
        "Spring retarget must not teleport on frame 0; got left={start_left}"
    );

    // Step several 16 ms frames and verify intermediate motion.
    for _ in 0..4 {
        desktop.advance_animation(Duration::from_millis(16));
    }
    let mid_spring = desktop
        .named_bounds("shell-motion-card")
        .expect("Measure card mid-spring");
    let mid_left = f32::from(mid_spring.origin.x - stage.origin.x);
    assert!(
        mid_left > 30.0 && mid_left < 195.0,
        "Spring must animate through intermediate positions; got left={mid_left}"
    );

    // Settle the spring at LIVE TICK.
    for _ in 0..60 {
        desktop.advance_animation(Duration::from_millis(16));
    }
    let settled_spring = desktop
        .named_bounds("shell-motion-card")
        .expect("Measure settled spring card");
    assert!((f32::from(settled_spring.origin.x - stage.origin.x) - 200.0).abs() <= 2.0);
    assert!((f32::from(settled_spring.size.width) - 148.0).abs() <= 2.0);

    // Switch to transition mode and send the card back.
    assert!(desktop.invoke_named("motion-transition"));
    assert!(desktop.invoke_named("motion-run"));
    desktop.advance_animation(Duration::from_millis(170));
    let mid_transition = desktop
        .named_bounds("shell-motion-card")
        .expect("Measure card mid-transition");
    let trans_left = f32::from(mid_transition.origin.x - stage.origin.x);
    assert!(
        trans_left > 30.0 && trans_left < 190.0,
        "Transition must animate smoothly back; got left={trans_left}"
    );

    desktop.advance_animation(Duration::from_millis(250));
    let settled_transition = desktop
        .named_bounds("shell-motion-card")
        .expect("Measure settled transition card");
    assert!((f32::from(settled_transition.origin.x - stage.origin.x) - 20.0).abs() <= 2.0);
    assert!((f32::from(settled_transition.size.width) - 132.0).abs() <= 2.0);
}

#[valtron_test]
fn shell_motion_snaps_immediately_for_reduce_motion_and_static_preview() {
    let mut reduced = open_motion_fixture(false);
    reduced.set_reduce_motion(true);
    assert!(reduced.invoke_named("motion-run"));
    let stage = reduced
        .named_bounds("shell-motion-stage")
        .expect("Measure reduced stage");
    let card = reduced
        .named_bounds("shell-motion-card")
        .expect("Measure reduced card");
    assert!((f32::from(card.origin.x - stage.origin.x) - 200.0).abs() <= 2.0);
    assert!((f32::from(card.size.width) - 148.0).abs() <= 2.0);

    let mut preview = open_motion_fixture(true);
    assert!(preview.invoke_named("motion-run"));
    let preview_stage = preview
        .named_bounds("shell-motion-stage")
        .expect("Measure static-preview stage");
    let preview_card = preview
        .named_bounds("shell-motion-card")
        .expect("Measure static-preview card");
    assert!((f32::from(preview_card.origin.x - preview_stage.origin.x) - 200.0).abs() <= 2.0);
    assert!((f32::from(preview_card.size.width) - 148.0).abs() <= 2.0);
}
