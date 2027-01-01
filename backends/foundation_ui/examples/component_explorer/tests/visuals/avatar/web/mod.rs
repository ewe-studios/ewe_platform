//! Web visual acceptance tests for the `Avatar` component.
//!
//! Opens the direct `/components/avatar` route, compares Light theme section
//! captures against the audited Desktop GPUI golden crops, and verifies Dark
//! theme rendering, fallback parity, group ordering, and size changes.

use foundation_ui_native::inspect::visual::{VisualCaptureConfig, VisualCrop, VisualThresholds};

use crate::harness::web::{assert_web_matches_desktop_golden, with_web_session, WebVisualPage};

/// Cross-platform Web-vs-Desktop GPUI thresholds (accounts for offline local
/// portrait assets vs Desktop GPUI showcase portraits and Chromium font metrics).
fn cross_platform_thresholds() -> VisualThresholds {
    VisualThresholds::default()
        .with_min_ssim(0.75)
        .with_max_diff_pct(22.0)
        .with_max_height_mismatch_ratio(0.25)
}

fn verify_section_light_and_dark(
    page: &WebVisualPage<'_>,
    selector: &str,
    label: &str,
    desktop_crop: VisualCrop,
) {
    page.set_theme("light");
    page.assert_no_errors(&format!("avatar-web-{label}-light"));
    let light = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Light {label}: {error}"));
    assert_web_matches_desktop_golden(
        "avatar",
        &format!("{label}-light"),
        &light,
        Some(desktop_crop),
        cross_platform_thresholds(),
    );

    page.set_theme("dark");
    page.assert_no_errors(&format!("avatar-web-{label}-dark"));
    let dark = page
        .capture_element(selector)
        .unwrap_or_else(|error| panic!("Capture Dark {label}: {error}"));
    assert_ne!(light, dark, "{label} Light and Dark crops must differ");
}

#[test]
fn avatar_web_sections_render_light_and_dark() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("avatar", "Avatar");
        verify_section_light_and_dark(
            page,
            "#avatar-image-frame",
            "image-frame",
            VisualCrop::new(268, 236, 858, 92),
        );
        verify_section_light_and_dark(
            page,
            "#avatar-fallback-frame",
            "fallback-frame",
            VisualCrop::new(268, 404, 858, 92),
        );
        verify_section_light_and_dark(
            page,
            "#avatar-group-frame",
            "group-frame",
            VisualCrop::new(268, 574, 858, 160),
        );
        verify_section_light_and_dark(
            page,
            "#avatar-shape-frame",
            "shape-frame",
            VisualCrop::new(268, 814, 858, 140),
        );
        verify_section_light_and_dark(
            page,
            "#avatar-style-frame",
            "style-frame",
            VisualCrop::new(268, 1034, 858, 140),
        );
    });
}

#[test]
fn avatar_web_fallback_sizing_group_order_and_size_switch() {
    let config = VisualCaptureConfig::default().with_viewport(1141, 900);
    with_web_session(config, |page| {
        page.open_component_route("avatar", "Avatar");
        page.set_theme("light");

        // Verify fallback initials and icon placeholders share the same portrait diameter.
        let fallback_metrics = page.eval(
            "(() => { \
                const ids = ['avatar-initials', 'avatar-user', 'avatar-building']; \
                const rects = ids.map(id => { \
                    const el = document.getElementById(id); \
                    const r = el ? el.getBoundingClientRect() : null; \
                    return { id, w: r ? r.width : 0, h: r ? r.height : 0 }; \
                }); \
                const ok = rects.every(r => r.w > 0 && Math.abs(r.w - r.h) <= 2) \
                    && Math.abs(rects[0].w - rects[1].w) <= 2 \
                    && Math.abs(rects[0].w - rects[2].w) <= 2; \
                return { ok, rects }; \
            })()",
        );
        assert!(
            fallback_metrics
                .get("ok")
                .and_then(serde_json::Value::as_bool)
                == Some(true),
            "Fallback initials and icon avatars must share matching diameters on Web: {fallback_metrics}"
        );

        // Verify limited group displays member 1 on the left and ellipsis on the right.
        let group_order = page.eval(
            "(() => { \
                const ids = ['avatar-limited-1', 'avatar-limited-2', 'avatar-limited-3', 'avatar-limited-4', 'avatar-limited-5', 'avatar-ellipsis']; \
                const xs = ids.map(id => ({ \
                    id, \
                    left: document.getElementById(id)?.getBoundingClientRect().left ?? null \
                })); \
                const ok = xs.every(item => typeof item.left === 'number') \
                    && xs[0].left < xs[1].left \
                    && xs[1].left < xs[2].left \
                    && xs[2].left < xs[3].left \
                    && xs[3].left < xs[4].left \
                    && xs[4].left < xs[5].left; \
                return { ok, xs }; \
            })()",
        );
        assert!(
            group_order.get("ok").and_then(serde_json::Value::as_bool) == Some(true),
            "Limited avatar group must order portraits left-to-right ending with ellipsis on Web: {group_order}"
        );

        let medium_frame = page
            .capture_element("#avatar-image-frame")
            .expect("Capture Medium image frame");

        page.click_id("avatar-current-size");
        page.wait_for_condition(
            "size menu opened",
            "Boolean(document.getElementById('avatar-size-large'))",
        );
        page.click_id("avatar-size-large");
        page.wait_for_condition(
            "size updated to Large",
            "(document.getElementById('avatar-current-size')?.textContent ?? '').trim() === 'Size: Large'",
        );
        page.settle_reactive();

        let large_frame = page
            .capture_element("#avatar-image-frame")
            .expect("Capture Large image frame");
        assert_ne!(
            medium_frame, large_frame,
            "Large Avatar image frame must differ visually from Medium"
        );
    });
}
