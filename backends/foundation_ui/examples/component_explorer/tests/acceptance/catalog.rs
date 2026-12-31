use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::browser::{
    assert_focused, capture, click, local_app, read, run_browser, wait_until_ready, POLL, TIMEOUT,
};

fn check_catalog(page: &Page<'_>, address: &str, mode: &str) {
    page.set_viewport(1280, 900).unwrap();
    page.goto(address).unwrap();
    wait_until_ready(page);
    read(page, "catalog-section-title", "Components");
    click(page, "catalog-stories");
    read(page, "catalog-section-title", "Stories");
    page.locator("#story-search").fill("z").unwrap();
    block_on_future_scoped(
        page.wait_for_observation("filtered stories", TIMEOUT, POLL, || {
            page.eval("document.getElementById('focused-command') === null")
                .map(|gone| (gone.as_bool() == Some(true)).then_some(()))
        }),
    )
    .expect("The story search hides nonmatching cases");
    click(page, "catalog-components");
    read(page, "catalog-section-title", "Components");

    check_switch_related_workflow(page);
    let search = page.locator("#component-search");
    search.fill("~").unwrap();
    read(page, "no-matching-components", "No matching components");
    assert_focused(page, "component-search");
    search.press("Backspace").unwrap();
    read(page, "gallery-title-Checkbox", "Checkbox");
    let previous_row = page.locator("#Checkbox").attribute("primal-id").unwrap();
    search.fill("checkbox").unwrap();
    block_on_future_scoped(page.wait_for_observation("filtered components", TIMEOUT, POLL, || {
        let id = page.locator("#Checkbox").attribute("primal-id")?;
        page.eval("Array.from(document.querySelectorAll('#component-results-scroll button.gallery-link'), row => row.id).join(',')")
            .map(|rows| (id.is_some() && id != previous_row && rows.as_str() == Some("Checkbox")).then_some(()))
    }))
    .expect("Search leaves just the Checkbox panel");
    assert_focused(page, "component-search");

    check_checkbox_workflow(page, mode);
    check_story_locale(page);
}

fn check_checkbox_workflow(page: &Page<'_>, mode: &str) {
    click(page, "gallery-checkbox-notes");
    block_on_future_scoped(page.wait_for_observation(
        "mixed gallery preview",
        TIMEOUT,
        POLL,
        || {
            page.eval("document.getElementById('gallery-checkbox-all')?.indeterminate === true")
                .map(|mixed| (mixed.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("The preview becomes mixed without opening the detail");
    click(page, "Checkbox");
    read(page, "panel-title", "Checkbox");
    assert_eq!(
        page.eval("document.getElementById('checkbox-all').type")
            .unwrap(),
        "checkbox"
    );
    assert_eq!(
        page.eval("document.getElementById('checkbox-disabled-on').disabled")
            .unwrap(),
        true
    );
    click(page, "checkbox-disabled-on");
    assert_eq!(
        page.eval("document.getElementById('checkbox-disabled-on').checked")
            .unwrap(),
        true
    );

    assert_eq!(
        page.eval("document.getElementById('checkbox-all').indeterminate")
            .unwrap(),
        true
    );
    assert_eq!(
        page.eval("document.getElementById('checkbox-readme').checked")
            .unwrap(),
        true
    );
    assert_eq!(
        page.eval("document.getElementById('checkbox-cargo').checked")
            .unwrap(),
        false
    );
    assert_eq!(
        page.eval("document.getElementById('related-product-updates')")
            .unwrap(),
        serde_json::Value::Null
    );
    capture(page, mode, "checkbox-mixed");
    click(page, "checkbox-all");
    block_on_future_scoped(page.wait_for_observation(
        "all project files checked",
        TIMEOUT,
        POLL,
        || {
            page.eval(
                "document.getElementById('checkbox-all')?.checked === true \
                 && document.getElementById('checkbox-all')?.indeterminate === false \
                 && document.getElementById('checkbox-cargo')?.checked === true \
                 && document.getElementById('checkbox-main')?.checked === true",
            )
            .map(|checked| (checked.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Checking All files selects every file in the group");
    assert_focused(page, "checkbox-all");
    click(page, "panel-back");
    block_on_future_scoped(page.wait_for_observation(
        "component panel closes",
        TIMEOUT,
        POLL,
        || {
            page.eval("document.getElementById('panel-detail-layout') === null && document.getElementById('component-panel') === null")
                .map(|closed| (closed.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Back closes the selected component panel");
    read(page, "gallery-title-Checkbox", "Checkbox");
    assert_eq!(
        page.eval("document.getElementById('component-search').value")
            .unwrap(),
        "checkbox"
    );
    let restored_focus = page.eval("document.activeElement.id").unwrap();
    capture(page, mode, "checkbox-return");

    assert_eq!(
        restored_focus, "Checkbox",
        "Back must restore the component row focus"
    );
}

fn check_switch_related_workflow(page: &Page<'_>) {
    click(page, "Switch");
    read(page, "panel-title", "Switch");
    page.locator("#related-product-updates").press(" ").unwrap();
    read(page, "accepted-setting-changes", "Accepted changes: 0");
    click(page, "product-updates-switch");
    read(page, "accepted-setting-changes", "Accepted changes: 1");
    click(page, "show-catalog");
    read(page, "panel-title", "Switch");
    click(page, "panel-back");
    block_on_future_scoped(page.wait_for_observation(
        "switch panel closes",
        TIMEOUT,
        POLL,
        || {
            page.eval("document.getElementById('panel-detail-layout') === null && document.getElementById('component-panel') === null")
                .map(|closed| (closed.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("Back closes the selected switch panel");
}

fn check_story_locale(page: &Page<'_>) {
    click(page, "catalog-stories");
    read(page, "catalog-section-title", "Stories");
    assert_eq!(
        page.eval("document.getElementById('story-search').value")
            .unwrap(),
        "z"
    );
    page.locator("#story-search").press("Backspace").unwrap();
    read(page, "focused-command", "Use a focused command");
    click(page, "focused-command");
    read(page, "file-command", "File");
    click(page, "language-fr");
    read(page, "file-command", "Fichier");
    click(page, "show-catalog");
    read(page, "catalog-section-title", "Scénarios");
    click(page, "catalog-components");
    block_on_future_scoped(
        page.wait_for_observation("Components visible", TIMEOUT, POLL, || {
            page.locator("#component-section")
                .is_visible()
                .map(|visible| visible.then_some(()))
        }),
    )
    .expect("Open translated Components before activating its card");
    read(page, "gallery-title-Checkbox", "Case à cocher");
    click(page, "Checkbox");
    read(page, "panel-title", "Case à cocher");
    assert_eq!(
        page.locator("#checkbox-all")
            .attribute("aria-label")
            .unwrap()
            .as_deref(),
        Some("Tous les fichiers")
    );
}

// Why: The server catalog must keep independent search and navigation across requests.
// What: A browser opens Settings from Checkbox and returns to the filtered, focused row.
#[test]
fn server_catalog_restores_the_component_after_the_related_workflow() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        check_catalog(page, address, "server");
    });
}

// Why: Local and Server modes must offer the same catalog navigation.
// What: The compiled browser application restores the filtered component and its focus.
#[test]
fn local_catalog_restores_the_component_after_the_related_workflow() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_catalog(page, address, "local");
    });
}

// Why: The visible title, description, and arrow must open the associated detail.
// What: Trusted pointer clicks hit one named footer control and Back restores focus.
#[test]
fn gallery_footer_uses_one_pointer_target_at_wide_and_phone_widths() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        for width in [1320, 390] {
            page.set_viewport(width, 900).unwrap();
            for key in ["Checkbox", "Switch", "Button", "Input", "Tabs", "Dialog"] {
                let card = format!("#gallery-card-{key}");
                assert_eq!(
                    page.eval(&format!(
                        "document.querySelectorAll('{card} .button-with-content button').length"
                    ))
                    .unwrap(),
                    1
                );
                for (part, part_class) in [
                    ("title", "gallery-card-title"),
                    ("description", "gallery-card-description"),
                    ("arrow", "gallery-link-arrow"),
                ] {
                    let selector = format!("{card} .{part_class}");
                    let target = page.locator(&selector);
                    target.scroll_into_view().unwrap();
                    assert_eq!(
                        page.eval(&format!(
                            "(() => {{ const r = document.querySelector('{selector}').getBoundingClientRect();                             return document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)?.id; }})()"
                        ))
                        .unwrap(),
                        key,
                        "{width}px {key} {part}"
                    );
                    page.locator(&format!("button#{key}")).click().unwrap();
                    read(page, "panel-title", key);
                    click(page, "panel-back");
                    block_on_future_scoped(page.wait_for_observation(
                        "The detail closes and focus returns to the original card",
                        TIMEOUT,
                        POLL,
                        || {
                            page.eval("document.activeElement.id")
                                .map(|value| (value.as_str() == Some(key)).then_some(()))
                        },
                    ))
                    .expect("Return to the matching gallery card");
                }
            }
        }
    });
}

// Why: A Stories visitor must reach the last case on wide and narrow screens.
// What: A trusted End key scrolls the final Messages case into view. Back returns to Stories.
#[test]
fn stories_can_scroll_to_the_final_message_and_return() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        for width in [1320, 390] {
            page.set_viewport(width, 900).unwrap();
            page.goto(address).unwrap();
            wait_until_ready(page);
            click(page, "catalog-stories");
            read(page, "catalog-section-title", "Stories");
            let first = page.locator("#focused-command");
            first.scroll_into_view().unwrap();
            first.press("End").unwrap();
            block_on_future_scoped(page.wait_for_observation(
                "The final Messages case scrolls into the viewport",
                TIMEOUT,
                POLL,
                || {
                    page.eval(
                        "(() => {
                            const row = document.getElementById('message-held-retry');
                            const bounds = row.getBoundingClientRect();
                            return bounds.top >= 0 && bounds.bottom <= innerHeight;
                        })()",
                    )
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
                },
            ))
            .expect("Reach the final story with keyboard scrolling");

            click(page, "message-held-retry");
            read(page, "message-attachment-status", "Attachment failed");
            click(page, "show-catalog");
            read(page, "catalog-section-title", "Stories");
            assert!(page.locator("#story-search").is_visible().unwrap());
        }
    });
}
