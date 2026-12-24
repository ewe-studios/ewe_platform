//! Verify off-screen GPUI Metal PNG screenshot capture and side-by-side output.

#[cfg(all(feature = "desktop-headless-tests", target_os = "macos"))]
mod macos_visual {
    use std::{fs, sync::Arc};

    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::components::Button;
    use foundation_ui_native::{
        desktop::{
            px, size, DesktopView, GeneratedTheme, VisualAppearance, VisualDesktop,
            VisualDesktopOptions,
        },
        inspect::save_side_by_side_png,
        NativeCore, NativePlatform,
    };
    use foundation_ui_runtime::{
        action::{ActionRegistry, ActionResult, Context, Interaction},
        html,
        view::{index_content, RenderPlatform, ViewIds},
    };
    use foundation_ui_wire::{OwnedFrame, WireLimits};

    struct ScreenshotFixture;

    #[foundation_ui_runtime::view_defaults(name = "desktop_visual_screenshot_fixture")]
    impl RenderPlatform for ScreenshotFixture {
        async fn web(&self, ctx: &Context, interaction: Interaction<()>) -> ActionResult {
            let count: usize = if interaction.input_value.is_empty() {
                0
            } else {
                interaction.input_value.parse().unwrap_or(0)
            };
            let next = (count + 1).to_string();
            let title = format!("Screenshot count: {count}");
            let increment = Button::new("increment", "Increment", "host:desktop_visual_screenshot_fixture")
                .with_value(next)
                .render(true);
            index_content(
                ctx,
                html! {
                    <Stack id="screen-root" class="screen-root" padding="24" spacing="12">
                        <Text id="screen-title" class="screen-title">{title}</Text>
                        {increment}
                    </Stack>
                },
            )
            .await
        }
    }

    fn build_fixture() -> (Arc<NativeCore>, DesktopView, GeneratedTheme) {
        let ctx = foundation_core::env::host();
        ctx.store(ViewIds::default());
        let mut actions = ActionRegistry::new();
        actions
            .register(ScreenshotFixture)
            .expect("Register screenshot fixture");
        let core = NativeCore::builder(NativePlatform::Desktop, ctx, actions).build();
        let bytes = block_on_future_scoped(core.open_index::<ScreenshotFixture>())
            .expect("Open screenshot fixture");
        let limits = WireLimits::default();
        let frame = OwnedFrame::new(bytes, &limits).expect("Verify screenshot frame");
        let view = DesktopView::from_frame(&frame, &limits).expect("Mount desktop view");
        let theme = GeneratedTheme::from_static("", &[])
            .with_native_manifest(
                r##"{
                    "screen-root": {"background": ["#f4f4f5", "#18181b"], "fill-width": ["true", "true"], "fill-height": ["true", "true"]},
                    "screen-title": {"color": ["#18181b", "#fafafa"], "font-size": ["20", "20"]}
                }"##,
            )
            .expect("Compile visual test theme");
        (core, view, theme)
    }

    fn assert_png_valid(bytes: &[u8], expected_width: u32, expected_height: u32) -> image::RgbaImage {
        assert!(
            bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
            "Expected valid PNG magic header"
        );
        let decoded = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
            .expect("Decode PNG image")
            .to_rgba8();
        assert_eq!(decoded.width(), expected_width);
        assert_eq!(decoded.height(), expected_height);
        decoded
    }

    fn has_non_uniform_pixels(image: &image::RgbaImage) -> bool {
        let Some(first) = image.pixels().next() else {
            return false;
        };
        image.pixels().any(|pixel| pixel != first)
    }

    pub fn run() {
        let temp = tempfile::tempdir().expect("Create temporary screenshot directory");
        let light_path = temp.path().join("light.png");
        let dark_path = temp.path().join("dark.png");
        let combined_path = temp.path().join("side-by-side.png");

        let (core, view, theme) = build_fixture();
        let logical_width = 480.0_f32;
        let logical_height = 320.0_f32;
        let options = VisualDesktopOptions::from_dimensions(logical_width, logical_height)
            .with_theme(&theme)
            .with_appearance(VisualAppearance::Light);

        let mut desktop =
            VisualDesktop::open_with_options(view, Some(core), options).expect("Open visual host");
        let scale = desktop.scale_factor().expect("Read window scale factor");
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Window dimensions and scale factor are positive finite values"
        )]
        let expected_w = (logical_width * scale).round() as u32;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Window dimensions and scale factor are positive finite values"
        )]
        let expected_h = (logical_height * scale).round() as u32;

        desktop
            .save_png(&light_path)
            .expect("Render and save light PNG");
        let light_bytes = fs::read(&light_path).expect("Read saved light PNG");
        let light_img = assert_png_valid(&light_bytes, expected_w, expected_h);
        assert!(
            has_non_uniform_pixels(&light_img),
            "Rendered light PNG should contain visible drawn content"
        );
        assert_eq!(
            desktop.named_text("screen-title").as_deref(),
            Some("Screenshot count: 0")
        );

        assert!(
            desktop
                .invoke_named("increment")
                .expect("Invoke increment button"),
            "Increment button should be invocable"
        );
        assert_eq!(
            desktop.named_text("screen-title").as_deref(),
            Some("Screenshot count: 1")
        );

        desktop
            .set_appearance(VisualAppearance::Dark)
            .expect("Switch to dark appearance");
        assert!(desktop.is_dark().expect("Read dark appearance"));
        desktop
            .save_png(&dark_path)
            .expect("Render and save dark PNG");
        let dark_bytes = fs::read(&dark_path).expect("Read saved dark PNG");
        let dark_img = assert_png_valid(&dark_bytes, expected_w, expected_h);
        assert!(
            has_non_uniform_pixels(&dark_img),
            "Rendered dark PNG should contain visible drawn content"
        );
        assert_ne!(
            light_img.as_raw(),
            dark_img.as_raw(),
            "Dark and incremented render should differ from light render"
        );

        save_side_by_side_png(&light_path, &dark_path, &combined_path)
            .expect("Write side-by-side PNG");
        let combined_bytes = fs::read(&combined_path).expect("Read side-by-side PNG");
        let _combined_img = assert_png_valid(&combined_bytes, expected_w * 2 + 2, expected_h);

        let resized_w = 600.0_f32;
        let resized_h = 400.0_f32;
        desktop
            .resize(size(px(resized_w), px(resized_h)))
            .expect("Resize off-screen window");
        let resized_img = desktop.capture_image().expect("Capture resized frame");
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Resized dimensions and scale factor are positive finite values"
        )]
        let expected_resized_w = (resized_w * scale).round() as u32;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Resized dimensions and scale factor are positive finite values"
        )]
        let expected_resized_h = (resized_h * scale).round() as u32;
        assert_eq!(resized_img.width(), expected_resized_w);
        assert_eq!(resized_img.height(), expected_resized_h);

        drop(desktop);
        temp.close().expect("Clean up temporary screenshot files");
    }
}

fn main() {
    #[cfg(all(feature = "desktop-headless-tests", target_os = "macos"))]
    macos_visual::run();
}
