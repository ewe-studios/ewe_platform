use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::browser::{
    capture, click, local_app, open_story, read, run_browser, wait_until_ready, POLL, TIMEOUT,
};

fn image(page: &Page<'_>, source: &str, decoded: bool) {
    block_on_future_scoped(page.wait_for_observation(source, TIMEOUT, POLL, || {
        page.eval(&format!(
            "(() => {{ const image = document.getElementById('visual-image'); return image?.getAttribute('src')?.endsWith('{source}') && image.complete && (image.naturalWidth > 0) === {decoded}; }})()"
        ))
        .map(|value| (value.as_bool() == Some(true)).then_some(()))
    }))
    .unwrap();
}

fn check_images(page: &Page<'_>, mode: &str, open: impl Fn(&Page<'_>, &str)) {
    for case in ["visual-next-image", "visual-description", "visual-recovery"] {
        open(page, case);
        read(page, "visual-position", "Image 1 of 3");
        image(page, "visits.png", true);
        if case == "visual-next-image" {
            click(page, "visual-change");
            read(
                page,
                "visual-description",
                "Visits by day. Monday 4, Tuesday 9, Wednesday 5.",
            );
            image(page, "visits-updated.png", true);
        }
        click(page, "visual-next");
        read(page, "visual-position", "Image 2 of 3");
        let expected = "A line chart that trends upward across five days.";
        read(page, "visual-description", expected);
        assert_eq!(
            page.locator("#visual-image")
                .attribute("aria-label")
                .unwrap()
                .as_deref(),
            Some(expected)
        );
        if case == "visual-next-image" {
            image(page, "trend.png", true);
        } else {
            image(page, "unavailable.png", false);
            assert_eq!(
                page.eval(
                    "(() => {
                        const caption = document.getElementById('visual-description');
                        const bounds = caption.getBoundingClientRect();
                        return bounds.top >= 0 && bounds.bottom <= innerHeight;
                    })()",
                )
                .unwrap(),
                true,
            );
        }
        capture(page, mode, case);
        click(page, "visual-next");
        read(page, "visual-position", "Image 3 of 3");
        image(page, "shares.png", true);
        click(page, "visual-previous");
        read(page, "visual-position", "Image 2 of 3");
        click(page, "visual-previous");
        read(page, "visual-position", "Image 1 of 3");
        image(
            page,
            if case == "visual-next-image" {
                "visits-updated.png"
            } else {
                "visits.png"
            },
            true,
        );
    }
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn visual_cases_use_the_server_document_and_actions() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        check_images(page, "server", |page, case| {
            page.goto(&format!("{address}/visuals/{case}")).unwrap();
            wait_until_ready(page);
        });
    });
}

#[test]
#[ignore = "Requires Chromium and the Component Explorer web build"]
fn visual_cases_use_the_installed_web_application() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_images(page, "local", |page, case| {
            page.goto(address).unwrap();
            wait_until_ready(page);
            open_story(page, case);
        });
    });
}
