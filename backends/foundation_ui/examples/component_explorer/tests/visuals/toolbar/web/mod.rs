//! Web visual acceptance tests for the `Toolbar` component.
//!
//! Compares Light theme gallery sections against the audited Desktop Graphical
//! Processing Unit Interface (GPUI) golden at
//! `tests/visuals/toolbar/desktop_gpui/references/light.png`, captures open
//! toolbar popup menus in Light and Dark themes, writes audit screenshots to
//! `.artefacts/toolbar-critic/`, and verifies theme contrast on
//! `/components/toolbar`.

use std::{
    fs,
    path::{Path, PathBuf},
};

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

const DESKTOP_GOLDEN_VIEWPORT: (u32, u32) = (1141, 1000);

const GOLDEN_SECTIONS: [(&str, &str, VisualCrop, f64, f64); 2] = [
    (
        "#toolbar-default-frame",
        "default-frame",
        VisualCrop::new(271, 251, 854, 84),
        0.68,
        13.0,
    ),
    (
        "#toolbar-mixed-frame",
        "mixed-frame",
        VisualCrop::new(271, 434, 854, 84),
        0.61,
        15.5,
    ),
];

const OPEN_MENUS: [(&str, &str, &str); 4] = [
    (
        "toolbar-font-trigger",
        "toolbar-font-menu",
        "open-font-menu",
    ),
    ("toolbar-size", "toolbar-size-menu", "open-size-menu"),
    (
        "toolbar-market-trigger",
        "toolbar-market-menu",
        "open-market-menu",
    ),
    (
        "toolbar-order-status-trigger",
        "toolbar-order-status-menu",
        "open-order-status-menu",
    ),
];

fn critic_artefacts_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("component_explorer sits 4 levels below workspace root")
        .join(".artefacts")
        .join("toolbar-critic");
    fs::create_dir_all(&dir).expect("Create .artefacts/toolbar-critic directory");
    dir
}

fn save_critic_png(name: &str, bytes: &[u8]) {
    let path = critic_artefacts_dir().join(format!("{name}.png"));
    fs::write(&path, bytes)
        .unwrap_or_else(|error| panic!("Write critic audit PNG {}: {error}", path.display()));
}

fn capture_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    golden_crop: VisualCrop,
    thresholds: VisualThresholds,
) -> (Vec<u8>, Vec<u8>) {
    page.set_theme("light");
    page.assert_no_errors(&format!("toolbar-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    save_critic_png(&format!("{label}-light"), &light);
    let comparison = assert_web_matches_desktop_golden(
        "toolbar",
        &format!("{label}-light"),
        &light,
        Some(golden_crop),
        thresholds,
    );
    eprintln!(
        "[toolbar/web/{label}-light] ssim={:.6} diff_pct={:.3}%",
        comparison.ssim, comparison.differing_pixel_percent
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("toolbar-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    save_critic_png(&format!("{label}-dark"), &dark);
    assert!(!dark.is_empty(), "{label} dark capture must not be empty");

    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
    (light, dark)
}

/// Cross-platform Web-vs-Desktop GPUI thresholds at the matching 1141px viewport.
fn section_thresholds(min_ssim: f64, max_diff_pct: f64) -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(min_ssim)
        .with_max_diff_pct(max_diff_pct)
        .with_max_height_mismatch_ratio(0.20)
}

#[test]
fn toolbar_web_all_section_frames_light_and_dark() {
    let config = VisualCaptureConfig::default()
        .with_viewport(DESKTOP_GOLDEN_VIEWPORT.0, DESKTOP_GOLDEN_VIEWPORT.1);
    with_web_session(config, |page| {
        page.open_component_route("toolbar", "Toolbar");
        page.set_theme("light");
        let page_light = page.capture_png_bytes();
        save_critic_png("page-light", &page_light);
        page.set_theme("dark");
        let page_dark = page.capture_png_bytes();
        save_critic_png("page-dark", &page_dark);
        assert_ne!(
            page_light, page_dark,
            "Full page Light and Dark must differ"
        );

        for (selector, label, golden_crop, min_ssim, max_diff_pct) in GOLDEN_SECTIONS {
            let thresholds = section_thresholds(min_ssim, max_diff_pct);
            capture_light_and_dark(page, selector, label, golden_crop, thresholds);
        }
    });
}

fn assert_popup_placement(page: &WebVisualPage<'_>, trigger_id: &str, menu_id: &str) {
    let report = page.eval(&format!(
        "(() => {{ \
            const trigger = document.getElementById('{trigger_id}'); \
            const menu = document.getElementById('{menu_id}'); \
            if (!trigger || !menu) return {{ ok: false, reason: 'missing trigger or menu' }}; \
            const t = trigger.getBoundingClientRect(); \
            const m = menu.getBoundingClientRect(); \
            if (m.width <= 0 || m.height <= 0) {{ \
                return {{ ok: false, reason: 'zero menu bounds' }}; \
            }} \
            if (m.top < t.bottom - 1) {{ \
                return {{ ok: false, reason: 'menu overlaps or sits above trigger: menu.top=' + m.top + ' trigger.bottom=' + t.bottom }}; \
            }} \
            const alignedLeft = Math.abs(m.left - t.left) <= 8; \
            const alignedRight = Math.abs(m.right - t.right) <= 8; \
            if (!alignedLeft && !alignedRight) {{ \
                return {{ ok: false, reason: 'menu horizontally detached from trigger: menu=[' + m.left + ',' + m.right + '] trigger=[' + t.left + ',' + t.right + ']' }}; \
            }} \
            if (m.left < 0 || m.right > window.innerWidth || m.bottom > window.innerHeight) {{ \
                return {{ ok: false, reason: 'menu outside viewport: ' + JSON.stringify({{ left: m.left, right: m.right, bottom: m.bottom, vw: window.innerWidth, vh: window.innerHeight }}) }}; \
            }} \
            return {{ ok: true }}; \
        }})()"
    ));
    assert_eq!(
        report.get("ok").and_then(serde_json::Value::as_bool),
        Some(true),
        "Popup placement failed for #{menu_id} anchored to #{trigger_id}: {report}"
    );
}

#[test]
fn toolbar_web_open_menus_light_and_dark() {
    let config = VisualCaptureConfig::default()
        .with_viewport(DESKTOP_GOLDEN_VIEWPORT.0, DESKTOP_GOLDEN_VIEWPORT.1);
    with_web_session(config, |page| {
        page.open_component_route("toolbar", "Toolbar");
        for (trigger_id, menu_id, slug) in OPEN_MENUS {
            page.set_theme("light");
            page.click_id(trigger_id);
            let menu_visible_js = format!(
                "(() => {{ \
                    const el = document.getElementById('{menu_id}'); \
                    if (!el) return false; \
                    const r = el.getBoundingClientRect(); \
                    return r.width > 0 && r.height > 0; \
                }})()"
            );
            page.wait_for_condition(&format!("{menu_id} visible"), &menu_visible_js);
            assert_popup_placement(page, trigger_id, menu_id);
            page.assert_no_errors(&format!("toolbar-web-{slug}-light"));
            let light_page = page.capture_png_bytes();
            save_critic_png(&format!("{slug}-light"), &light_page);
            let light_menu = page
                .capture_element(&format!("#{menu_id}"))
                .unwrap_or_else(|error| panic!("Capture Light {slug}: {error}"));
            assert!(
                !light_menu.is_empty(),
                "Light {slug} capture must not be empty"
            );

            page.set_theme("dark");
            page.wait_for_condition(&format!("{menu_id} visible in dark"), &menu_visible_js);
            assert_popup_placement(page, trigger_id, menu_id);
            page.assert_no_errors(&format!("toolbar-web-{slug}-dark"));
            let dark_page = page.capture_png_bytes();
            save_critic_png(&format!("{slug}-dark"), &dark_page);
            let dark_menu = page
                .capture_element(&format!("#{menu_id}"))
                .unwrap_or_else(|error| panic!("Capture Dark {slug}: {error}"));
            assert!(
                !dark_menu.is_empty(),
                "Dark {slug} capture must not be empty"
            );
            assert_ne!(
                light_menu, dark_menu,
                "{slug} Light and Dark captures must differ"
            );

            // Close the popup and wait for the DOM to settle before opening the next trigger.
            page.click_id(trigger_id);
            page.wait_for_condition(
                &format!("{menu_id} closed"),
                &format!("document.getElementById('{menu_id}') === null"),
            );
            page.settle_reactive();
        }
    });
}

#[test]
fn toolbar_web_default_and_mixed_theme_contrast() {
    let config = VisualCaptureConfig::default()
        .with_viewport(DESKTOP_GOLDEN_VIEWPORT.0, DESKTOP_GOLDEN_VIEWPORT.1);
    with_web_session(config, |page| {
        page.open_component_route("toolbar", "Toolbar");
        page.set_theme("light");

        let light_default_bg = page
            .eval("getComputedStyle(document.getElementById('toolbar-default')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_mixed_bg = page
            .eval("getComputedStyle(document.getElementById('toolbar-mixed')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let light_bold_bg = page
            .eval("getComputedStyle(document.getElementById('toolbar-bold')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        page.set_theme("dark");
        let dark_default_bg = page
            .eval("getComputedStyle(document.getElementById('toolbar-default')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_mixed_bg = page
            .eval("getComputedStyle(document.getElementById('toolbar-mixed')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let dark_bold_bg = page
            .eval("getComputedStyle(document.getElementById('toolbar-bold')).backgroundColor")
            .as_str()
            .unwrap_or_default()
            .to_owned();

        assert_ne!(
            light_default_bg, dark_default_bg,
            "Default Toolbar background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_mixed_bg, dark_mixed_bg,
            "Mixed Toolbar background must switch between Light and Dark themes"
        );
        assert_ne!(
            light_bold_bg, dark_bold_bg,
            "Pressed Bold toggle background must switch between Light and Dark themes"
        );
    });
}
