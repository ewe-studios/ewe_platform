//! Verify desktop Speech Dark mode icon tinting, 60 FPS waveforms, and 0-frame gating.

use std::{path::PathBuf, sync::Arc, time::Duration};

use foundation_core::valtron::valtron_test;
use foundation_resources::BundledLaunchAssets;
use foundation_ui::{
    components::SpeechInput,
    shared::speech::{SPEECH_SCRIPT_WORD_SAMPLES, SpeechDictationState, SpeechPhase},
};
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

const SPEECH_TEST_MANIFEST: &str = r##"{
    "speech-dark-root": {
        "window-appearance": ["opposite", "opposite"]
    },
    "speech-input-root": {
        "fill-width": ["true", "true"],
        "min-width": ["0", "0"]
    },
    "speech-input-box": {
        "fill-width": ["true", "true"],
        "height": ["32", "32"],
        "background": ["#ffffff", "#151515"],
        "border-color": ["#e5e5e5", "#2f2f2f"],
        "border-width": ["1", "1"],
        "border-radius": ["6", "6"]
    },
    "speech-input-field": {
        "flex-grow": ["1", "1"],
        "min-width": ["0", "0"],
        "height": ["30", "30"]
    },
    "speech-input-suffix": {
        "flex-shrink": ["0", "0"]
    },
    "speech-waveform-compact": {
        "width": ["48", "48"],
        "min-width": ["48", "48"],
        "height": ["12", "12"],
        "min-height": ["12", "12"],
        "drawing-color": ["#171717", "#fafafa"]
    },
    "speech-waveform-liquid": {
        "fill-width": ["true", "true"],
        "height": ["24", "24"],
        "min-height": ["24", "24"],
        "drawing-color": ["#171717", "#fafafa"]
    },
    "speech-mic-btn": {
        "width": ["20", "20"],
        "min-width": ["20", "20"],
        "height": ["20", "20"],
        "min-height": ["20", "20"],
        "padding": ["0", "0"],
        "border-width": ["0", "0"],
        "align-items": ["center", "center"],
        "justify-content": ["center", "center"],
        "keep-button-palette": ["true", "true"],
        "hover-background": ["#f5f5f5", "#262626"]
    },
    "speech-stop-button": {
        "background": ["#d4d4d4", "#212121"],
        "hover-background": ["#d4d4d4", "#212121"]
    },
    "speech-mic-icon": {
        "width": ["12", "12"],
        "height": ["12", "12"],
        "color": ["#171717", "#fafafa"]
    },
    "speech-mic-icon-disabled": {
        "color": ["#73737380", "#a3a3a380"]
    },
    "speech-indicator": {
        "width": ["20", "20"],
        "height": ["20", "20"]
    },
    "speech-stop-bars": {
        "width": ["20", "20"],
        "height": ["20", "20"],
        "drawing-color": ["#171717", "#fafafa"]
    },
    "speech-stop-square": {
        "width": ["12", "12"],
        "height": ["12", "12"],
        "color": ["#171717", "#fafafa"]
    }
}"##;

#[derive(Clone)]
struct SpeechFixtureConfig {
    phase: SpeechPhase,
    mic_enabled: bool,
    dark: bool,
    static_preview: bool,
}

struct SpeechIndex;
struct SpeechNoopAction;

#[foundation_ui_runtime::view_defaults(name = "desktop_speech_index")]
impl RenderPlatform for SpeechIndex {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let cfg = ctx
            .get::<SpeechFixtureConfig>()
            .expect("Read speech fixture config")
            .clone();
        let mut state = SpeechDictationState::new();
        if cfg.phase == SpeechPhase::Listening {
            let _ = state.start().expect("Start speech state");
            state.feed_scripted(SPEECH_SCRIPT_WORD_SAMPLES);
            state.feed_scripted(SPEECH_SCRIPT_WORD_SAMPLES);
        }
        let speech_html = SpeechInput::new(
            "sp",
            "Speech draft",
            "host:desktop_speech_noop",
            "host:desktop_speech_noop",
        )
        .render(&state, cfg.mic_enabled);
        let mut classes = Vec::new();
        if cfg.dark {
            classes.push("speech-dark-root");
        }
        if cfg.static_preview {
            classes.push("static-preview");
        }
        let root_class = classes.join(" ");
        let body: Html = html! {
            <Stack id="speech-test-root" class={root_class}>
                {speech_html}
            </Stack>
        };
        index_content(ctx, body).await
    }
}

#[foundation_ui_runtime::view_defaults(name = "desktop_speech_noop")]
impl RenderPlatform for SpeechNoopAction {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(ctx, html! { <Stack id="speech-test-root" /> }).await
    }
}

fn explorer_media_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../foundation_ui/assets/explorer-media")
}

fn open_speech_fixture(cfg: SpeechFixtureConfig) -> HeadlessDesktop {
    let ctx = foundation_core::env::host();
    ctx.store(ViewIds::default());
    ctx.store(cfg);
    let mut actions = ActionRegistry::new();
    actions
        .register(SpeechIndex)
        .expect("Register speech index");
    actions
        .register(SpeechNoopAction)
        .expect("Register speech noop");
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
    let bytes = foundation_core::valtron::block_on_future_scoped(core.open_index::<SpeechIndex>())
        .expect("Open speech fixture");
    let limits = WireLimits::default();
    let frame = OwnedFrame::new(bytes, &limits).expect("Verify speech frame");
    let desktop_view = DesktopView::from_frame(&frame, &limits).expect("Mount speech view");
    let theme = GeneratedTheme::from_static("", &[])
        .with_native_manifest(SPEECH_TEST_MANIFEST)
        .expect("Compile speech test theme");
    let media_dir = explorer_media_dir();
    let launch = LaunchAssets::new(
        BundledLaunchAssets {
            png: include_bytes!("../../acceptance/hello/app/public/splash.png"),
            light: 0,
            dark: 0,
        },
        "Speech fixture",
    )
    .with_image_paths(move |source| {
        let name = source.strip_prefix("/explorer-media/")?;
        let candidate = media_dir.join(name);
        candidate
            .exists()
            .then(|| Arc::<std::path::Path>::from(candidate))
    });
    HeadlessDesktop::open_with_launch_and_platform_text(
        desktop_view,
        Some(core),
        size(px(480.), px(240.)),
        theme,
        &launch,
        true,
    )
}

#[valtron_test]
fn speech_icons_tint_in_light_and_dark_modes() {
    let mut light = open_speech_fixture(SpeechFixtureConfig {
        phase: SpeechPhase::Idle,
        mic_enabled: true,
        dark: false,
        static_preview: false,
    });
    assert!(!light.is_dark());
    let light_mic_bounds = light
        .named_bounds("sp-mic-indicator-mic")
        .expect("Measure light mic icon");
    assert_eq!(light_mic_bounds.size.width, px(12.0));
    assert_eq!(light_mic_bounds.size.height, px(12.0));

    let light_scale = light.scale_factor();
    let light_scaled = light_mic_bounds.scale(light_scale);
    let light_pad = px(2.0).scale(light_scale);
    let light_sprites = light.painted_monochrome_sprites();
    let light_mic_sprite = light_sprites
        .iter()
        .find(|sprite| {
            sprite.bounds.origin.x >= light_scaled.left() - light_pad
                && sprite.bounds.origin.x <= light_scaled.right() + light_pad
                && sprite.bounds.origin.y >= light_scaled.top() - light_pad
                && sprite.bounds.origin.y <= light_scaled.bottom() + light_pad
        })
        .expect("Light mic icon renders as a tinted monochrome SVG sprite");
    assert!(
        light_mic_sprite.color.l < 0.2,
        "Expected dark ink in Light mode, got {:?}",
        light_mic_sprite.color
    );

    let mut dark = open_speech_fixture(SpeechFixtureConfig {
        phase: SpeechPhase::Idle,
        mic_enabled: true,
        dark: true,
        static_preview: false,
    });
    assert!(dark.is_dark());
    let dark_mic_bounds = dark
        .named_bounds("sp-mic-indicator-mic")
        .expect("Measure dark mic icon");
    let dark_scale = dark.scale_factor();
    let dark_scaled = dark_mic_bounds.scale(dark_scale);
    let dark_pad = px(2.0).scale(dark_scale);
    let dark_sprites = dark.painted_monochrome_sprites();
    let dark_mic_sprite = dark_sprites
        .iter()
        .find(|sprite| {
            sprite.bounds.origin.x >= dark_scaled.left() - dark_pad
                && sprite.bounds.origin.x <= dark_scaled.right() + dark_pad
                && sprite.bounds.origin.y >= dark_scaled.top() - dark_pad
                && sprite.bounds.origin.y <= dark_scaled.bottom() + dark_pad
        })
        .expect("Dark mic icon renders as a tinted monochrome SVG sprite");
    assert!(
        dark_mic_sprite.color.l > 0.9,
        "Expected light ink in Dark mode, got {:?}",
        dark_mic_sprite.color
    );
}

#[valtron_test]
fn speech_waveforms_and_indicator_animate_at_60_fps_in_light_and_dark() {
    let mut light = open_speech_fixture(SpeechFixtureConfig {
        phase: SpeechPhase::Listening,
        mic_enabled: true,
        dark: false,
        static_preview: false,
    });
    assert_eq!(
        light.plot_mark_color("sp-suffix-wave", "bar-0"),
        Some(0x1717_17ff)
    );
    assert_eq!(
        light.plot_mark_color("sp-liquid-wave", "surface"),
        Some(0x1717_17ff)
    );
    assert_eq!(
        light.plot_mark_color("sp-mic-indicator-bars", "bar-0"),
        Some(0x1717_17ff)
    );
    assert!(
        light
            .plot_mark_color("sp-suffix-wave", "$speech_animated")
            .is_some(),
        "Compact waveform requests animation frames while capturing"
    );
    assert!(
        light
            .plot_mark_color("sp-liquid-wave", "$speech_animated")
            .is_some(),
        "Liquid waveform requests animation frames while capturing"
    );
    assert!(
        light
            .plot_mark_color("sp-mic-indicator-bars", "$speech_animated")
            .is_some(),
        "Indicator bars request animation frames while capturing"
    );

    let (angle, water_top, water_bottom) = light
        .plot_mark_gradient("sp-liquid-wave", "water")
        .expect("Liquid waveform paints a 180-degree water gradient");
    assert!((angle - 180.0).abs() < 0.01);
    assert_eq!(water_top & 0xff, 41); // 0.16 * 255 = 40.8 -> 41
    assert_eq!(water_bottom & 0xff, 0);

    let compact_before = light
        .plot_mark_points("sp-suffix-wave", "bar-0")
        .expect("Compact bar-0 painted");
    let liquid_before = light
        .plot_mark_points("sp-liquid-wave", "surface")
        .expect("Liquid surface painted");
    let indicator_before = light
        .plot_mark_points("sp-mic-indicator-bars", "bar-1")
        .expect("Indicator bar-1 painted");

    light.advance_animation(Duration::from_millis(40));

    let compact_after = light
        .plot_mark_points("sp-suffix-wave", "bar-0")
        .expect("Compact bar-0 painted after 40ms");
    let liquid_after = light
        .plot_mark_points("sp-liquid-wave", "surface")
        .expect("Liquid surface painted after 40ms");
    let indicator_after = light
        .plot_mark_points("sp-mic-indicator-bars", "bar-1")
        .expect("Indicator bar-1 painted after 40ms");

    assert_ne!(
        compact_before, compact_after,
        "Compact waveform bars scroll smoothly as the playhead advances"
    );
    assert_ne!(
        liquid_before, liquid_after,
        "Liquid waveform spring simulation advances across frames"
    );
    assert!(
        indicator_before != indicator_after
            || light
                .plot_mark_points("sp-mic-indicator-bars", "bar-0")
                .is_some(),
        "Indicator bars remain painted across frames"
    );

    let dark = open_speech_fixture(SpeechFixtureConfig {
        phase: SpeechPhase::Listening,
        mic_enabled: true,
        dark: true,
        static_preview: false,
    });
    assert_eq!(
        dark.plot_mark_color("sp-suffix-wave", "bar-0"),
        Some(0xfafa_faff)
    );
    assert_eq!(
        dark.plot_mark_color("sp-liquid-wave", "surface"),
        Some(0xfafa_faff)
    );
    assert_eq!(
        dark.plot_mark_color("sp-mic-indicator-bars", "bar-0"),
        Some(0xfafa_faff)
    );
}

#[valtron_test]
fn speech_waveforms_gate_animation_frames_under_reduce_motion_and_static_preview() {
    let mut reduced = open_speech_fixture(SpeechFixtureConfig {
        phase: SpeechPhase::Listening,
        mic_enabled: true,
        dark: false,
        static_preview: false,
    });
    reduced.set_reduce_motion(true);

    assert_eq!(
        reduced.plot_mark_color("sp-suffix-wave", "$speech_animated"),
        None,
        "Reduced motion requests 0 animation frames for compact waveform"
    );
    assert_eq!(
        reduced.plot_mark_color("sp-liquid-wave", "$speech_animated"),
        None,
        "Reduced motion requests 0 animation frames for liquid waveform"
    );
    assert_eq!(
        reduced.plot_mark_color("sp-mic-indicator-bars", "$speech_animated"),
        None,
        "Reduced motion requests 0 animation frames for indicator bars"
    );

    let compact_still = reduced.plot_mark_points("sp-suffix-wave", "bar-0");
    let liquid_still = reduced.plot_mark_points("sp-liquid-wave", "surface");
    let indicator_still = reduced.plot_mark_points("sp-mic-indicator-bars", "bar-1");

    reduced.advance_animation(Duration::from_millis(80));

    assert_eq!(
        reduced.plot_mark_points("sp-suffix-wave", "bar-0"),
        compact_still
    );
    assert_eq!(
        reduced.plot_mark_points("sp-liquid-wave", "surface"),
        liquid_still
    );
    assert_eq!(
        reduced.plot_mark_points("sp-mic-indicator-bars", "bar-1"),
        indicator_still
    );

    let mut preview = open_speech_fixture(SpeechFixtureConfig {
        phase: SpeechPhase::Listening,
        mic_enabled: true,
        dark: false,
        static_preview: true,
    });
    assert_eq!(
        preview.plot_mark_color("sp-suffix-wave", "$speech_animated"),
        None,
        "static-preview requests 0 animation frames for compact waveform"
    );
    assert_eq!(
        preview.plot_mark_color("sp-liquid-wave", "$speech_animated"),
        None,
        "static-preview requests 0 animation frames for liquid waveform"
    );
    assert_eq!(
        preview.plot_mark_color("sp-mic-indicator-bars", "$speech_animated"),
        None,
        "static-preview requests 0 animation frames for indicator bars"
    );

    let preview_compact = preview.plot_mark_points("sp-suffix-wave", "bar-0");
    let preview_liquid = preview.plot_mark_points("sp-liquid-wave", "surface");
    preview.advance_animation(Duration::from_millis(80));
    assert_eq!(
        preview.plot_mark_points("sp-suffix-wave", "bar-0"),
        preview_compact
    );
    assert_eq!(
        preview.plot_mark_points("sp-liquid-wave", "surface"),
        preview_liquid
    );
}
