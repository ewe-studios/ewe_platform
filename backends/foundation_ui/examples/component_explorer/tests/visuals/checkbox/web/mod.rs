//! Web visual acceptance tests for the `Checkbox` component.
//!
//! Each `Checkbox` section and interactive state stores its cropped Portable
//! Network Graphics (PNG) reference in `tests/visuals/checkbox/web/references/`.

use foundation_ui_native::inspect::visual::{
    assert_still_matches, StillVisualSpec, VisualCaptureConfig, VisualPlatform, VisualRenderMode,
};

use crate::harness::{
    visuals_root,
    web::{with_web_session, WebVisualPage},
};

fn server_spec(name: impl Into<String>) -> StillVisualSpec {
    StillVisualSpec::new(visuals_root(), "checkbox", name, VisualPlatform::Web)
        .with_render_mode(VisualRenderMode::ServerRendered)
}

fn click_and_wait_frame(page: &WebVisualPage<'_>, element_id: &str) {
    let before = page
        .eval("window.__primalFrames?.seq ?? 0")
        .as_u64()
        .unwrap_or(0);
    page.click_id(element_id);
    page.wait_for_condition(
        &format!("server frame after clicking #{element_id}"),
        &format!("(window.__primalFrames?.seq ?? 0) > {before}"),
    );
    page.settle_reactive();
}

fn assert_section_light_and_dark(
    page: &WebVisualPage<'_>,
    config: VisualCaptureConfig,
    selector: &str,
    section_slug: &str,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("checkbox-web-{section_slug}-light"));
    let light_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {selector}: {error}"));
    let light_spec = server_spec(format!("{section_slug}-light"));
    let light_report = assert_still_matches(&light_spec, &light_png);
    assert!(
        light_report.compared_width < config.viewport_width
            || light_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("checkbox-web-{section_slug}-dark"));
    let dark_png = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {selector}: {error}"));
    let dark_spec = server_spec(format!("{section_slug}-dark"));
    let dark_report = assert_still_matches(&dark_spec, &dark_png);
    assert!(
        dark_report.compared_width < config.viewport_width
            || dark_report.compared_height < config.viewport_height,
        "Focused capture for {selector} must be smaller than the full viewport"
    );

    assert_ne!(
        light_png, dark_png,
        "Checkbox {section_slug} Light and Dark captures must differ"
    );
}

fn capture_size_variant(
    page: &WebVisualPage<'_>,
    choice_id: &str,
    expected_label: &str,
    artifact_slug: &str,
) -> Vec<u8> {
    page.click_id("checkbox-size");
    page.wait_for_condition(
        "checkbox size menu opened",
        "Boolean(document.getElementById('checkbox-size-menu-entries'))",
    );
    page.click_id(choice_id);
    page.wait_for_text("checkbox-size", expected_label);
    page.settle_reactive();
    page.assert_no_errors(&format!("checkbox-web-{artifact_slug}"));

    let png = page
        .capture_element("#checkbox-default-frame")
        .unwrap_or_else(|error| panic!("Capture Checkbox {artifact_slug}: {error}"));
    let spec = server_spec(artifact_slug);
    assert_still_matches(&spec, &png);
    png
}

#[test]
fn checkbox_web_default_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Checkbox");
        assert_section_light_and_dark(page, config, "#checkbox-default-frame", "default");
    });
}

#[test]
fn checkbox_web_unlabelled_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Checkbox");
        assert_section_light_and_dark(page, config, "#checkbox-unlabelled-frame", "unlabelled");
    });
}

#[test]
fn checkbox_web_indeterminate_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Checkbox");
        assert_section_light_and_dark(
            page,
            config,
            "#checkbox-indeterminate-frame",
            "indeterminate",
        );
    });
}

#[test]
fn checkbox_web_disabled_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Checkbox");
        assert_section_light_and_dark(page, config, "#checkbox-disabled-frame", "disabled");
    });
}

#[test]
fn checkbox_web_labels_section() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Checkbox");
        assert_section_light_and_dark(page, config, "#checkbox-labels-frame", "labels");
    });
}

#[test]
fn checkbox_web_toggle_checked_and_unchecked_interaction() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Checkbox");
        page.set_theme("light");
        page.wait_for_condition(
            "initial default states",
            "document.getElementById('checkbox-updates')?.checked === false \
             && document.getElementById('checkbox-remember')?.checked === true",
        );
        page.assert_no_errors("checkbox-web-default-before-toggle");

        let before_png = page
            .capture_element("#checkbox-default-frame")
            .expect("Capture Checkbox Default section before toggle");

        click_and_wait_frame(page, "checkbox-updates");
        page.wait_for_condition(
            "Product updates checked",
            "document.getElementById('checkbox-updates')?.checked === true",
        );
        click_and_wait_frame(page, "checkbox-remember");
        page.wait_for_condition(
            "Remember this device unchecked",
            "document.getElementById('checkbox-remember')?.checked === false",
        );
        page.settle_reactive();
        page.assert_no_errors("checkbox-web-default-toggled-light");

        let toggled_light = page
            .capture_element("#checkbox-default-frame")
            .expect("Capture Checkbox Default section after toggle in Light mode");
        assert_ne!(
            before_png, toggled_light,
            "Toggling checked and unchecked options must change the Default section"
        );
        assert_still_matches(&server_spec("default-toggled-light"), &toggled_light);

        page.set_theme("dark");
        page.assert_no_errors("checkbox-web-default-toggled-dark");
        let toggled_dark = page
            .capture_element("#checkbox-default-frame")
            .expect("Capture Checkbox Default section after toggle in Dark mode");
        assert_still_matches(&server_spec("default-toggled-dark"), &toggled_dark);
        assert_ne!(
            toggled_light, toggled_dark,
            "Toggled Checkbox Default Light and Dark captures must differ"
        );
    });
}

#[test]
fn checkbox_web_indeterminate_group_interaction() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Checkbox");
        page.set_theme("light");
        page.wait_for_condition(
            "All files starts indeterminate",
            "document.getElementById('checkbox-all')?.indeterminate === true",
        );
        page.assert_no_errors("checkbox-web-group-initial");

        let mixed_png = page
            .capture_element("#checkbox-indeterminate-frame")
            .expect("Capture Indeterminate section in initial mixed state");

        click_and_wait_frame(page, "checkbox-all");
        page.wait_for_condition(
            "All files and children checked",
            "document.getElementById('checkbox-all')?.checked === true \
             && document.getElementById('checkbox-all')?.indeterminate === false \
             && document.getElementById('checkbox-cargo')?.checked === true \
             && document.getElementById('checkbox-main')?.checked === true",
        );
        page.settle_reactive();
        page.assert_no_errors("checkbox-web-group-all-checked-light");

        let all_checked_light = page
            .capture_element("#checkbox-indeterminate-frame")
            .expect("Capture Indeterminate section with all items checked in Light mode");
        assert_ne!(
            mixed_png, all_checked_light,
            "Checking the group checkbox must replace the mixed visual state"
        );
        assert_still_matches(
            &server_spec("indeterminate-all-checked-light"),
            &all_checked_light,
        );

        page.set_theme("dark");
        page.assert_no_errors("checkbox-web-group-all-checked-dark");
        let all_checked_dark = page
            .capture_element("#checkbox-indeterminate-frame")
            .expect("Capture Indeterminate section with all items checked in Dark mode");
        assert_still_matches(
            &server_spec("indeterminate-all-checked-dark"),
            &all_checked_dark,
        );
        assert_ne!(
            all_checked_light, all_checked_dark,
            "All-checked group Light and Dark captures must differ"
        );

        page.set_theme("light");
        click_and_wait_frame(page, "checkbox-all");
        page.wait_for_condition(
            "All files and children unchecked",
            "document.getElementById('checkbox-all')?.checked === false \
             && document.getElementById('checkbox-all')?.indeterminate === false \
             && document.getElementById('checkbox-readme')?.checked === false",
        );
        page.settle_reactive();
        page.assert_no_errors("checkbox-web-group-all-unchecked-light");

        let all_unchecked_light = page
            .capture_element("#checkbox-indeterminate-frame")
            .expect("Capture Indeterminate section with all items unchecked in Light mode");
        assert_ne!(
            all_checked_light, all_unchecked_light,
            "Unchecking the group checkbox must clear all checked visuals"
        );
        assert_still_matches(
            &server_spec("indeterminate-all-unchecked-light"),
            &all_unchecked_light,
        );
    });
}

#[test]
fn checkbox_web_size_menu_and_sizes() {
    let config = VisualCaptureConfig::default();
    with_web_session(config, |page| {
        page.open_panel("Checkbox");
        page.set_theme("light");
        page.wait_for_text("checkbox-size", "Size: Medium");

        page.click_id("checkbox-size");
        page.wait_for_condition(
            "checkbox size menu opened",
            "Boolean(document.getElementById('checkbox-size-menu-entries'))",
        );
        page.settle_reactive();
        page.assert_no_errors("checkbox-web-size-menu-light");

        let menu_light = page
            .capture_element("#checkbox-size-menu-entries")
            .expect("Capture Checkbox size menu in Light mode");
        assert_still_matches(&server_spec("size-menu-light"), &menu_light);

        page.set_theme("dark");
        page.assert_no_errors("checkbox-web-size-menu-dark");
        let menu_dark = page
            .capture_element("#checkbox-size-menu-entries")
            .expect("Capture Checkbox size menu in Dark mode");
        assert_still_matches(&server_spec("size-menu-dark"), &menu_dark);
        assert_ne!(
            menu_light, menu_dark,
            "Checkbox size menu Light and Dark captures must differ"
        );

        page.set_theme("light");
        page.click_id("checkbox-size-xsmall");
        page.wait_for_text("checkbox-size", "Size: XSmall");
        page.settle_reactive();
        page.assert_no_errors("checkbox-web-size-xsmall-light");
        let xsmall_png = page
            .capture_element("#checkbox-default-frame")
            .expect("Capture Checkbox Default section at XSmall size");
        assert_still_matches(&server_spec("size-xsmall-light"), &xsmall_png);

        let small_png = capture_size_variant(
            page,
            "checkbox-size-small",
            "Size: Small",
            "size-small-light",
        );
        let large_png = capture_size_variant(
            page,
            "checkbox-size-large",
            "Size: Large",
            "size-large-light",
        );

        assert_ne!(xsmall_png, small_png, "XSmall and Small sizes must differ");
        assert_ne!(small_png, large_png, "Small and Large sizes must differ");
        assert_ne!(xsmall_png, large_png, "XSmall and Large sizes must differ");
    });
}
