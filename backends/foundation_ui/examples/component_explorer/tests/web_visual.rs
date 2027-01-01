//! Verify generated web theme Cascading Style Sheets (CSS) and headless browser captures.

use std::collections::BTreeMap;

use component_explorer::NATIVE_THEME_JSON;
use foundation_ui::theme::css as theme_css;

const SHELL_CSS: &str = include_str!("../web/shell.css");
const EXPLORER_CSS: &str = include_str!("../web/explorer.css");

#[test]
fn theme_manifest_parser_matches_serde_json() {
    let custom = theme_css::parse_theme_manifest(NATIVE_THEME_JSON)
        .expect("Parse NATIVE_THEME_JSON with theme_css");
    let reference: BTreeMap<String, BTreeMap<String, [String; 2]>> =
        serde_json::from_str(NATIVE_THEME_JSON).expect("Parse NATIVE_THEME_JSON with serde_json");
    assert_eq!(custom, reference);
}

#[test]
fn explorer_css_matches_native_theme_generator() {
    let generated = theme_css::generate_explorer_css(NATIVE_THEME_JSON, SHELL_CSS)
        .expect("Generate explorer.css from NATIVE_THEME_JSON, components.css, and shell.css");
    assert_eq!(
        EXPLORER_CSS, generated,
        "web/explorer.css drifted from NATIVE_THEME_JSON + web/shell.css + components.css"
    );
}

#[test]
fn generated_css_includes_kit_classes_and_theme_modes() {
    let manifest =
        theme_css::parse_theme_manifest(NATIVE_THEME_JSON).expect("Parse NATIVE_THEME_JSON");
    let generated = theme_css::generate_explorer_css(NATIVE_THEME_JSON, SHELL_CSS)
        .expect("Generate explorer.css");

    let kit_classes: Vec<&String> = manifest
        .keys()
        .filter(|name| name.starts_with("kit-"))
        .collect();
    assert!(
        !kit_classes.is_empty(),
        "NATIVE_THEME_JSON must define kit-* classes"
    );
    assert!(
        generated.contains("@media (prefers-color-scheme: dark)"),
        "Generated CSS must include media-query dark mode rules"
    );
    assert!(
        generated.contains(
            ":where(:root:not([data-theme=\"light\"])) body:where(:not(:has(.gallery-opposite)))"
        ),
        "OS dark mode rules must yield when .gallery-opposite toggles Light mode"
    );
    assert!(
        generated.contains(":where(:root[data-theme=\"dark\"])"),
        "Generated CSS must include explicit data-theme dark mode rules"
    );
    for class_name in kit_classes.iter().take(50) {
        let props = &manifest[class_name.as_str()];
        let has_css_prop = props.keys().any(|key| {
            matches!(
                key.as_str(),
                "color"
                    | "background"
                    | "border-color"
                    | "border-width"
                    | "border-radius"
                    | "width"
                    | "height"
                    | "min-width"
                    | "min-height"
                    | "padding"
                    | "padding-horizontal"
                    | "padding-vertical"
                    | "gap"
                    | "font-size"
                    | "line-height"
                    | "font-weight"
                    | "fill-width"
                    | "fill-height"
                    | "flex-grow"
                    | "flex-shrink"
                    | "align-items"
                    | "justify-content"
            )
        });
        if has_css_prop {
            let selector = format!(".{class_name}{{");
            assert!(
                generated.contains(&selector),
                "Generated CSS is missing selector {selector}"
            );
        }
    }
}

#[cfg(feature = "server")]
mod browser_visual {
    use std::{
        fs,
        net::{SocketAddr, TcpListener},
        path::{Path, PathBuf},
        sync::Arc,
        thread,
        time::Duration,
    };

    use foundation_browser::{
        supervisor::TestBrowserProfile, web, BrowserDriver, LaunchConfig, Page,
    };
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui_http::http::{shared::app::HttpApp, Serve, ShutdownSignal};
    #[cfg(feature = "desktop-headless-acceptance")]
    use foundation_ui_native::inspect::compare_png_with_reference;

    const TIMEOUT: Duration = Duration::from_secs(12);
    const POLL: Duration = Duration::from_millis(25);
    const VIEWPORT_WIDTH: u32 = 1280;
    const VIEWPORT_HEIGHT: u32 = 900;

    /// Cross-category Explorer matrix rendered in Light and Dark modes.
    const EXPLORER_STORIES: &[(&str, Option<&str>)] = &[
        ("catalog", None),
        ("attachment", Some("Attachment")),
        ("avatar", Some("Avatar")),
        ("badge", Some("Badge")),
        ("breadcrumb", Some("Breadcrumb")),
        ("bubble", Some("Bubble")),
        ("button", Some("Button")),
        ("calendar", Some("Calendar")),
        ("carousel", Some("Carousel")),
        ("chart", Some("Chart")),
        ("checkbox", Some("Checkbox")),
        ("clipboard", Some("Clipboard")),
        ("collapsible", Some("Collapsible")),
        ("input", Some("Input")),
        ("select", Some("Select")),
        ("combobox", Some("Combobox")),
        ("command", Some("Command")),
        ("data-table", Some("DataTable")),
        ("date-picker", Some("DatePicker")),
        ("tabs", Some("Tabs")),
        ("dialog", Some("Dialog")),
        ("table", Some("Table")),
        ("tree", Some("Tree")),
        ("slider", Some("Slider")),
        ("stepper", Some("Stepper")),
        ("settings", Some("Settings")),
        ("shell", Some("Shell")),
        ("picker", Some("Picker")),
        ("sidebar", Some("Sidebar")),
        ("shimmer", Some("Shimmer")),
        ("speech", Some("Speech")),
        ("color-picker", Some("ColorPicker")),
        ("hover-card", Some("HoverCard")),
        ("native-menu", Some("NativeMenu")),
    ];

    struct LoopbackServer {
        stop: Arc<ShutdownSignal>,
        worker: Option<thread::JoinHandle<()>>,
    }

    impl Drop for LoopbackServer {
        fn drop(&mut self) {
            self.stop.turn_on();
            if let Some(worker) = self.worker.take() {
                let _ = worker.join();
            }
        }
    }

    fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (LoopbackServer, SocketAddr) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("Bind loopback port");
        let address = listener.local_addr().expect("Read bound loopback address");
        let stop = Arc::new(ShutdownSignal::new());
        let signal = Arc::clone(&stop);
        let worker = thread::spawn(move || {
            app.server(&address.to_string())
                .serve_with_listener(&listener, &signal);
        });
        (
            LoopbackServer {
                stop,
                worker: Some(worker),
            },
            address,
        )
    }

    fn captures_dir() -> PathBuf {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let workspace_root = manifest_dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::parent)
            .expect("Resolve workspace root from CARGO_MANIFEST_DIR");
        workspace_root
            .join(".workbenches")
            .join("foundation_ui_platforms")
            .join("captures")
            .join("web")
    }

    fn wait_until_ready(page: &Page<'_>) {
        block_on_future_scoped(page.wait_for_observation(
            "explorer application ready",
            TIMEOUT,
            POLL,
            || {
                page.eval("document.getElementById('application')?.dataset.ready === 'true'")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Wait for explorer application ready");
    }

    fn wait_for_text(page: &Page<'_>, element_id: &str, expected: &str) {
        let selector = format!("#{element_id}");
        let locator = page.locator(&selector);
        block_on_future_scoped(page.wait_for_observation(expected, TIMEOUT, POLL, || {
            locator
                .text()
                .map(|actual| (actual == expected).then_some(()))
        }))
        .unwrap_or_else(|error| {
            panic!(
                "Wait for {selector} == {expected:?}: {error}. Observed: {:?}",
                locator.text()
            )
        });
    }

    fn wait_for_checked(page: &Page<'_>, element_id: &str, expected: bool) {
        let script = format!("document.getElementById('{element_id}')?.checked === {expected}");
        let label = format!("#{element_id}.checked == {expected}");
        block_on_future_scoped(page.wait_for_observation(&label, TIMEOUT, POLL, || {
            page.eval(&script)
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
        }))
        .unwrap_or_else(|error| {
            let observed = page.eval(&format!("document.getElementById('{element_id}')?.checked"));
            panic!("Wait for {label}: {error}. Observed: {observed:?}");
        });
    }

    fn set_theme_mode(page: &Page<'_>, mode: &str) {
        page.eval(&format!(
            "document.documentElement.dataset.theme = '{mode}'; getComputedStyle(document.body).backgroundColor"
        ))
        .expect("Apply data-theme mode");
        page.wait_for_reactive(50, 2000)
            .expect("Wait for reactive frame after theme switch");
    }

    fn open_panel(page: &Page<'_>, panel_key: &str) {
        let selector = format!("#{panel_key}");
        let control = page.locator(&selector);
        control
            .scroll_into_view()
            .expect("Scroll panel card into view");
        control.click().expect("Click panel card");
        wait_for_text(page, "panel-title", panel_key);
        page.wait_for_reactive(50, 2000)
            .expect("Wait for reactive frame after panel open");
    }

    fn close_panel(page: &Page<'_>) {
        let back = page.locator("#panel-back");
        back.scroll_into_view()
            .expect("Scroll back button into view");
        back.click().expect("Click back button");
        block_on_future_scoped(page.wait_for_observation(
            "component panel closes",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    "document.getElementById('panel-detail-main') === null && document.getElementById('component-panel') === null",
                )
                .map(|closed| (closed.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Close component panel");
    }

    fn assert_no_console_or_page_errors(page: &Page<'_>, context: &str) {
        let script_errors = page.script_errors().expect("Read browser script errors");
        assert!(
            script_errors.is_empty(),
            "Unexpected page script errors during {context}: {script_errors:?}"
        );
        let console_errors = page
            .eval("window.__eweConsoleErrors || []")
            .expect("Read captured console errors");
        let entries = console_errors
            .as_array()
            .expect("Captured console errors must be a JSON array");
        assert!(
            entries.is_empty(),
            "Unexpected console.error calls during {context}: {entries:?}"
        );
    }

    #[cfg(feature = "desktop-headless-acceptance")]
    fn verify_light_and_dark_pngs(slug: &str, light_path: &Path, dark_path: &Path) {
        let light_check =
            compare_png_with_reference(light_path, light_path).expect("Decode Light mode PNG");
        assert!(
            light_check.non_blank,
            "Light mode screenshot for {slug} must not be blank"
        );
        assert!(
            light_check.actual_width > 0 && light_check.actual_height > 0,
            "Light mode screenshot for {slug} must have positive dimensions"
        );

        let light_vs_dark = compare_png_with_reference(light_path, dark_path)
            .expect("Compare Light and Dark mode PNGs");
        assert!(
            light_vs_dark.non_blank,
            "Dark mode screenshot for {slug} must not be blank"
        );
        assert!(
            light_vs_dark.differing_pixel_percent > 1.0,
            "Light and Dark screenshots for {slug} must visually differ (diff={:.2}%)",
            light_vs_dark.differing_pixel_percent
        );
    }

    #[cfg(not(feature = "desktop-headless-acceptance"))]
    fn verify_light_and_dark_pngs(slug: &str, light_path: &Path, dark_path: &Path) {
        const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
        let light_bytes = fs::read(light_path).expect("Read Light mode PNG");
        let dark_bytes = fs::read(dark_path).expect("Read Dark mode PNG");
        assert!(
            light_bytes.len() > 24 && &light_bytes[..8] == PNG_SIGNATURE,
            "Light mode screenshot for {slug} must be a valid PNG"
        );
        assert!(
            dark_bytes.len() > 24 && &dark_bytes[..8] == PNG_SIGNATURE,
            "Dark mode screenshot for {slug} must be a valid PNG"
        );
        let light_width = u32::from_be_bytes([
            light_bytes[16],
            light_bytes[17],
            light_bytes[18],
            light_bytes[19],
        ]);
        let light_height = u32::from_be_bytes([
            light_bytes[20],
            light_bytes[21],
            light_bytes[22],
            light_bytes[23],
        ]);
        assert!(
            light_width > 0 && light_height > 0,
            "Light mode screenshot for {slug} must have positive dimensions"
        );
        assert_ne!(
            light_bytes, dark_bytes,
            "Light and Dark screenshots for {slug} must visually differ"
        );
    }

    #[test]
    fn web_visual_smoke_captures_light_and_dark() {
        let out_dir = captures_dir();
        fs::create_dir_all(&out_dir).expect("Create web captures directory");

        let ctx = foundation_core::env::host();
        let app = component_explorer::server::app(ctx.clone()).expect("Build explorer HTTP app");
        let (_server, address) = serve_loopback(app);
        let url = format!("http://{address}");

        let profile = TestBrowserProfile::create(env!("CARGO_MANIFEST_DIR"), &ctx)
            .expect("Create isolated browser profile");
        let config = LaunchConfig::default()
            .ctx(ctx)
            .headless(!web::is_headful())
            .test_profile(profile);
        let browser = BrowserDriver::launch(config).expect("Launch headless Chromium");
        let page = browser.new_page().expect("Open browser page");
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
            .expect("Set browser viewport");
        page.add_init_script(
            r"
            window.__eweConsoleErrors = [];
            const originalError = console.error.bind(console);
            console.error = (...args) => {
                window.__eweConsoleErrors.push(args.map((item) => {
                    if (item && typeof item === 'object') {
                        try { return JSON.stringify(item); } catch (_) { return String(item); }
                    }
                    return String(item);
                }).join(' '));
                originalError(...args);
            };
            ",
        )
        .expect("Install console error hook");

        page.goto(&url)
            .expect("Navigate to explorer loopback server");
        wait_until_ready(&page);

        let stylesheets = page
            .probe_linked_stylesheets()
            .expect("Probe linked stylesheets");
        assert!(
            stylesheets.css_text.contains(".kit-"),
            "Loaded browser stylesheets must include generated kit-* classes"
        );
        assert_eq!(
            stylesheets.skipped_cross_origin, 0,
            "Explorer stylesheets must load from the same origin"
        );

        for &(slug, panel_key) in EXPLORER_STORIES {
            if let Some(key) = panel_key {
                open_panel(&page, key);
            } else {
                wait_for_text(&page, "catalog-section-title", "Components");
            }

            let light_path = out_dir.join(format!("{slug}-light.png"));
            set_theme_mode(&page, "light");
            page.screenshot(&light_path)
                .expect("Capture Light mode screenshot");
            assert_no_console_or_page_errors(&page, &format!("{slug}-light"));

            let dark_path = out_dir.join(format!("{slug}-dark.png"));
            set_theme_mode(&page, "dark");
            page.screenshot(&dark_path)
                .expect("Capture Dark mode screenshot");
            assert_no_console_or_page_errors(&page, &format!("{slug}-dark"));

            verify_light_and_dark_pngs(slug, &light_path, &dark_path);

            if panel_key.is_some() {
                close_panel(&page);
            }
        }

        drop(page);
        browser.close().expect("Close isolated Chromium instance");
    }

    fn click_id(page: &Page<'_>, element_id: &str) {
        let selector = format!("#{element_id}");
        let control = page.locator(&selector);
        control
            .scroll_into_view()
            .unwrap_or_else(|error| panic!("Scroll {selector} into view: {error}"));
        control
            .click()
            .unwrap_or_else(|error| panic!("Click {selector}: {error}"));
    }

    fn capture_light_and_dark(page: &Page<'_>, out_dir: &Path, slug: &str) {
        let light_path = out_dir.join(format!("{slug}-light.png"));
        set_theme_mode(page, "light");
        page.screenshot(&light_path)
            .expect("Capture Light mode screenshot");
        assert_no_console_or_page_errors(page, &format!("{slug}-light"));

        let dark_path = out_dir.join(format!("{slug}-dark.png"));
        set_theme_mode(page, "dark");
        page.screenshot(&dark_path)
            .expect("Capture Dark mode screenshot");
        assert_no_console_or_page_errors(page, &format!("{slug}-dark"));

        verify_light_and_dark_pngs(slug, &light_path, &dark_path);
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn web_interactive_navigation_controls_and_dialog() {
        let out_dir = captures_dir();
        fs::create_dir_all(&out_dir).expect("Create web captures directory");

        let ctx = foundation_core::env::host();
        let app = component_explorer::server::app(ctx.clone()).expect("Build explorer HTTP app");
        let (_server, address) = serve_loopback(app);
        let url = format!("http://{address}");

        let profile = TestBrowserProfile::create(env!("CARGO_MANIFEST_DIR"), &ctx)
            .expect("Create isolated browser profile");
        let config = LaunchConfig::default()
            .ctx(ctx)
            .headless(!web::is_headful())
            .test_profile(profile);
        let browser = BrowserDriver::launch(config).expect("Launch headless Chromium");
        let page = browser.new_page().expect("Open browser page");
        page.set_viewport(VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
            .expect("Set browser viewport");
        page.add_init_script(
            r"
            window.__eweConsoleErrors = [];
            const originalError = console.error.bind(console);
            console.error = (...args) => {
                window.__eweConsoleErrors.push(args.map((item) => {
                    if (item && typeof item === 'object') {
                        try { return JSON.stringify(item); } catch (_) { return String(item); }
                    }
                    return String(item);
                }).join(' '));
                originalError(...args);
            };
            ",
        )
        .expect("Install console error hook");

        page.goto(&url)
            .expect("Navigate to explorer loopback server");
        wait_until_ready(&page);

        // Verify navigation to Stories and opening an interactive Dialog story.
        verify_stories_dialog_interaction(&page, &out_dir);

        // Return to Components and verify interactive control toggle and theme switch.
        verify_checkbox_and_dialog_panels(&page, &url, &out_dir);

        verify_theme_toggle_light_from_dark(&page, &out_dir);

        drop(page);
        browser.close().expect("Close isolated Chromium instance");
    }

    fn verify_stories_dialog_interaction(page: &Page<'_>, out_dir: &Path) {
        wait_for_text(page, "catalog-section-title", "Components");
        click_id(page, "catalog-stories");
        wait_for_text(page, "catalog-section-title", "Stories");
        capture_light_and_dark(page, out_dir, "interactive-stories-nav");

        click_id(page, "interrupt-draft");
        wait_for_text(page, "interrupt-status", "Task in progress");
        click_id(page, "interrupt-open");
        let dialog = page.locator("#interrupt-dialog");
        block_on_future_scoped(page.wait_for_observation(
            "interrupt dialog opens",
            TIMEOUT,
            POLL,
            || dialog.is_visible().map(|visible| visible.then_some(())),
        ))
        .expect("Open interrupt dialog");
        capture_light_and_dark(page, out_dir, "interactive-dialog-open");
        click_id(page, "interrupt-dismiss");
        block_on_future_scoped(page.wait_for_observation(
            "interrupt dialog closes",
            TIMEOUT,
            POLL,
            || dialog.is_visible().map(|visible| (!visible).then_some(())),
        ))
        .expect("Close interrupt dialog");
        assert_no_console_or_page_errors(page, "interactive-dialog-closed");
    }

    fn verify_checkbox_and_dialog_panels(page: &Page<'_>, url: &str, out_dir: &Path) {
        page.goto(url).expect("Return to explorer catalog");
        wait_until_ready(page);
        wait_for_text(page, "catalog-section-title", "Components");
        open_panel(page, "Checkbox");
        wait_for_text(page, "checkbox-indeterminate-title", "Indeterminate");
        wait_for_checked(page, "checkbox-cargo", false);
        click_id(page, "checkbox-all");
        wait_for_checked(page, "checkbox-all", true);
        wait_for_checked(page, "checkbox-cargo", true);
        wait_for_checked(page, "checkbox-main", true);
        capture_light_and_dark(page, out_dir, "interactive-checkbox-toggled");
        close_panel(page);
        assert_no_console_or_page_errors(page, "interactive-checkbox-closed");

        // Verify the Dialog component panel opens and closes via browser click in Server mode.
        open_panel(page, "Dialog");
        click_id(page, "dialog-open");
        let panel_dialog = page.locator("#dialog-modal");
        block_on_future_scoped(page.wait_for_observation(
            "component dialog opens",
            TIMEOUT,
            POLL,
            || {
                panel_dialog
                    .is_visible()
                    .map(|visible| visible.then_some(()))
            },
        ))
        .expect("Open Dialog component panel modal");
        click_id(page, "dialog-close");
        block_on_future_scoped(page.wait_for_observation(
            "component dialog closes",
            TIMEOUT,
            POLL,
            || {
                panel_dialog
                    .is_visible()
                    .map(|visible| (!visible).then_some(()))
            },
        ))
        .expect("Close Dialog component panel modal");
        close_panel(page);
        assert_no_console_or_page_errors(page, "interactive-dialog-panel-closed");
    }

    fn verify_theme_toggle_light_from_dark(page: &Page<'_>, out_dir: &Path) {
        set_theme_mode(page, "dark");
        let dark_shell_bg = page
            .eval("getComputedStyle(document.getElementById('component-catalog')).backgroundColor")
            .expect("Read dark shell background");
        assert_eq!(
            dark_shell_bg.as_str(),
            Some("rgb(9, 9, 11)"),
            "Dark mode must render dark shell background before toggle"
        );
        click_id(page, "catalog-theme");
        block_on_future_scoped(page.wait_for_observation(
            "theme toggle switches dark host to light mode",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    "document.getElementById('component-catalog')?.classList.contains('gallery-opposite') \
                     && getComputedStyle(document.getElementById('component-catalog')).backgroundColor === 'rgb(228, 229, 234)' \
                     && getComputedStyle(document.body).backgroundColor === 'rgb(228, 229, 234)'",
                )
                .map(|switched| (switched.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Clicking #catalog-theme in dark mode must render Light mode");
        let light_toggle_path = out_dir.join("theme-toggle-light-from-dark.png");
        page.screenshot(&light_toggle_path)
            .expect("Capture Light mode toggled from Dark mode");
        click_id(page, "catalog-theme");
        block_on_future_scoped(page.wait_for_observation(
            "second theme toggle returns to dark mode",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    "!document.getElementById('component-catalog')?.classList.contains('gallery-opposite') \
                     && getComputedStyle(document.getElementById('component-catalog')).backgroundColor === 'rgb(9, 9, 11)'",
                )
                .map(|returned| (returned.as_bool() == Some(true)).then_some(()))
            },
        ))
        .expect("Second click on #catalog-theme must return to Dark mode");
        let dark_toggle_path = out_dir.join("theme-toggle-dark-return.png");
        page.screenshot(&dark_toggle_path)
            .expect("Capture Dark mode after second toggle");
        verify_light_and_dark_pngs("theme-toggle", &light_toggle_path, &dark_toggle_path);
        assert_no_console_or_page_errors(page, "interactive-theme-toggle");
    }
}
